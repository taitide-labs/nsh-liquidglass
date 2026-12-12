//! Unit, property-based, and snapshot tests for the optical engine, physics, and tokens.

use nsh_core::shader::MAX_UNIFORM_BYTES;
use proptest::prelude::*;

use crate::cn::{cn, unknown_classes};
use crate::icon::GlassIcon;
use crate::layer::GlassSurfaceConfig;
use crate::physics::{SpringConfig, SpringState, compute_pull, lerp, smoothstep, springs};
use crate::shader::{compile_gather_shader, compile_lens_shader, compile_sweep_shader};
use crate::tokens::{DARK_PALETTE, GlassOptics, GlassTempo, LIGHT_PALETTE};

#[test]
fn all_three_wgsl_shaders_compile_and_stay_idle_at_rest() {
    let lens = compile_lens_shader().expect("LENS_WGSL must compile via naga");
    assert!(
        !lens.animated(),
        "LENS_WGSL must not read nsh.time so resting glass has zero GPU polling"
    );
    assert!(
        lens.uniform_size() <= MAX_UNIFORM_BYTES,
        "LENS_WGSL uniform buffer ({}) exceeds NSH limit ({MAX_UNIFORM_BYTES})",
        lens.uniform_size()
    );
    assert_eq!(lens.uniform_size(), 288);

    let gather = compile_gather_shader().expect("GATHER_WGSL must compile via naga");
    assert!(!gather.animated());
    assert!(gather.uniform_size() <= MAX_UNIFORM_BYTES);

    let sweep = compile_sweep_shader().expect("SWEEP_WGSL must compile via naga");
    assert!(!sweep.animated());
    assert!(sweep.uniform_size() <= MAX_UNIFORM_BYTES);
}

#[test]
fn all_icons_produce_valid_svg_markup() {
    let all = [
        GlassIcon::Play,
        GlassIcon::Pause,
        GlassIcon::ArrowRight,
        GlassIcon::ArrowLeft,
        GlassIcon::ArrowUp,
        GlassIcon::ChevronRight,
        GlassIcon::ChevronDown,
        GlassIcon::ChevronLeft,
        GlassIcon::Check,
        GlassIcon::Close,
        GlassIcon::Search,
        GlassIcon::Sun,
        GlassIcon::Moon,
        GlassIcon::Plus,
        GlassIcon::Minus,
        GlassIcon::Sparkles,
        GlassIcon::Bell,
        GlassIcon::Sliders,
        GlassIcon::Calendar,
        GlassIcon::Cloud,
        GlassIcon::Copy,
        GlassIcon::ExternalLink,
        GlassIcon::Menu,
        GlassIcon::VolumeHigh,
        GlassIcon::VolumeMute,
        GlassIcon::Info,
        GlassIcon::Warning,
        GlassIcon::Layers,
        GlassIcon::Heart,
        GlassIcon::Share,
        GlassIcon::Trash,
        GlassIcon::Edit,
        GlassIcon::Folder,
        GlassIcon::File,
        GlassIcon::Settings,
        GlassIcon::Home,
        GlassIcon::User,
        GlassIcon::Star,
    ];
    for icon in all {
        let svg = icon.to_svg("#18181b");
        assert!(svg.starts_with("<svg "));
        assert!(svg.ends_with("</svg>"));
        assert!(svg.contains("#18181b"));
    }
}

#[test]
fn cn_joins_and_validates_known_classes() {
    let joined = cn(["  flex ", "", "items-center", "  rounded-full  "]);
    assert_eq!(joined, "flex items-center rounded-full");
    assert!(unknown_classes(&joined).is_empty());
}

#[test]
fn optical_presets_snapshot() {
    let summary = format!(
        "clear={:?}\ntinted={:?}\ncard={:?}\nbezel={:?}\nlight={:?}\ndark={:?}",
        GlassSurfaceConfig::clear_pill(),
        GlassSurfaceConfig::tinted_pill(0.6),
        GlassSurfaceConfig::frosted_card(20.0, 3.0, 0.85),
        GlassSurfaceConfig::bezel_knob(1.0),
        LIGHT_PALETTE,
        DARK_PALETTE,
    );
    assert!(summary.contains("refract: 14.0"));
    assert!(summary.contains("bezel_shine: 0.55"));
    assert_eq!(GlassOptics::Edge.mode_id(), 0.0);
    assert_eq!(GlassOptics::Bezel.mode_id(), 1.0);
    assert_eq!(GlassOptics::Radial.mode_id(), 2.0);
    assert!(GlassTempo::Quick.speed_scale() > GlassTempo::Default.speed_scale());
}

proptest! {
    #[test]
    fn spring_always_converges_to_target(
        start in -500.0_f32..500.0,
        target in -500.0_f32..500.0,
        omega in 4.0_f32..40.0,
        zeta in 0.35_f32..1.5,
    ) {
        let mut s = SpringState::settled(start);
        let cfg = SpringConfig::new(omega, zeta);
        for _ in 0..1200 {
            if !s.step(target, cfg, 1.0 / 120.0) {
                break;
            }
        }
        prop_assert!((s.x - target).abs() < 0.05 * target.abs().max(1.0));
        prop_assert!(s.x.is_finite());
        prop_assert!(s.v.is_finite());
    }

    #[test]
    fn pull_displacement_is_bounded_and_finite(
        dx in -1000.0_f32..1000.0,
        dy in -1000.0_f32..1000.0,
        w in 24.0_f32..400.0,
        h in 24.0_f32..200.0,
    ) {
        let pull = compute_pull(dx, dy, w, h);
        prop_assert!(pull.tx.is_finite() && pull.ty.is_finite());
        prop_assert!(pull.sx >= 0.85 && pull.sx <= 1.25);
        prop_assert!(pull.sy >= 0.85 && pull.sy <= 1.25);
        let max_reach = if w.min(h) <= 72.0 { 4.0 + 0.15 * w.min(h) } else { 10.0 };
        prop_assert!(pull.tx.hypot(pull.ty) <= max_reach + 1e-3);
    }

    #[test]
    fn smoothstep_is_monotonic_and_clamped(
        a in -100.0_f32..100.0,
        delta in 0.1_f32..100.0,
        x in -200.0_f32..300.0,
    ) {
        let b = a + delta;
        let y = smoothstep(a, b, x);
        prop_assert!((0.0..=1.0).contains(&y));
        let y2 = smoothstep(a, b, x + 0.5);
        prop_assert!(y2 >= y - 1e-6);
        prop_assert_eq!(lerp(a, b, 0.0), a);
    }
}

#[test]
fn upstream_spring_presets_settle_cleanly() {
    let presets = [
        springs::PRESS,
        springs::HOVER_X,
        springs::HOVER_Y,
        springs::DROPLET_OUT,
        springs::DROPLET_IN,
        springs::BUD_BODY,
        springs::BUD_OUT,
        springs::BUD_IN,
        springs::SLIDE,
        springs::DRAG,
        springs::GOOEY_SNAP,
        springs::MORPH_OPEN,
        springs::MORPH_CROSS,
        springs::TOAST_ARRIVE,
    ];
    for cfg in presets {
        let mut s = SpringState::settled(0.0);
        let mut steps = 0;
        while s.step(1.0, cfg, 1.0 / 120.0) && steps < 1000 {
            steps += 1;
        }
        assert_eq!(s.x, 1.0);
        assert_eq!(s.v, 0.0);
    }
}
