//! Core `GlassLayer` surface primitive mounting the WGSL lens shader beneath children.

use nsh_core::prelude::*;

use crate::shader::{lens_shader, vec4_uniform};
use crate::tokens::{GlassMaterial, GlassOptics, current_palette};

/// Declarative optical configuration for a Liquid Glass surface.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct GlassSurfaceConfig {
    /// Clear refracting or tinted frosted material.
    pub material: GlassMaterial,
    /// Refraction algorithm (`Edge`, `Bezel`, or `Radial`).
    pub optics: GlassOptics,
    /// Corner radius in points (`999.0` for full pill).
    pub radius: f32,
    /// Bevel width in points.
    pub bevel: f32,
    /// Horizontal body shift in points (used during droplet separation).
    pub body_x: f32,
    /// Edge or radial refraction strength in points.
    pub refract: f32,
    /// Center magnification factor.
    pub magnify: f32,
    /// Chromatic dispersion amount.
    pub dispersion: f32,
    /// Flat frost tint cover (`0.0 = crystal clear`, `1.0 = fully frosted`).
    pub frost_cover: f32,
    /// Gaussian frost blur sigma in points (`0.0 = sharp`).
    pub frost_blur: f32,
    /// Blend ratio between sharp bend and frosted blur (`0.0..=1.0`).
    pub frost_mix: f32,
    /// Bend falloff exponent (`1.6` default).
    pub bend_curve: f32,
    /// Edge bend band fraction (`0.35` default).
    pub edge_band: f32,
    /// Specular rim highlight intensity (`0.55` default).
    pub rim: f32,
    /// Fresnel glow intensity (`0.02` default).
    pub fresnel: f32,
    /// Inner shading intensity (`0.10` default).
    pub inner: f32,
    /// Top reflection intensity (`0.30` default).
    pub top_refl: f32,
    /// Warm bottom caustic intensity (`0.08` default).
    pub caustic: f32,
    /// Rim highlight thickness multiplier (`1.0` default).
    pub rim_width: f32,
    /// Glisse diagonal bezel shine (`0.0..=1.0`).
    pub bezel_shine: f32,
    /// Backdrop vibrancy saturation (`1.0` neutral).
    pub saturation: f32,
    /// Drop shadow opacity multiplier (`1.0` default).
    pub shadow_scale: f32,
    /// Drop shadow softness in points.
    pub shadow_soft: f32,
    /// Vertical drop shadow offset in points.
    pub shadow_offset: f32,
    /// Whether the shadow begins flush at the glass edge.
    pub shadow_flush: bool,
    /// Hairline border width in points (`0.0` disables the flat border line).
    pub border_width: f32,
    /// Environmental rim mirror strength (`0.0..=1.0`, clear glass only).
    pub mirror: f32,
    /// Edge clear thinning for tinted glass (`0.0..=1.0`).
    pub edge_clear: f32,
    /// Shader overflow margin in points for shadows and outer refraction.
    pub overflow: f32,
    /// Optional custom RGB tint override.
    pub tint_rgb: Option<[f32; 3]>,
}

impl Default for GlassSurfaceConfig {
    fn default() -> Self {
        Self::clear_pill()
    }
}

impl GlassSurfaceConfig {
    /// Crystal-clear pill preset matching upstream `GlassButton` (`material="clear"`).
    #[must_use]
    pub const fn clear_pill() -> Self {
        Self {
            material: GlassMaterial::Clear,
            optics: GlassOptics::Edge,
            radius: 999.0,
            bevel: 44.0,
            body_x: 0.0,
            refract: 14.0,
            magnify: 0.06,
            dispersion: 0.14,
            frost_cover: 0.06,
            frost_blur: 0.0,
            frost_mix: 1.0,
            bend_curve: 1.6,
            edge_band: 0.35,
            rim: 0.58,
            fresnel: 0.02,
            inner: 0.065,
            top_refl: 0.24,
            caustic: 0.08,
            rim_width: 1.0,
            bezel_shine: 0.0,
            saturation: 1.08,
            shadow_scale: 0.92,
            shadow_soft: 12.0,
            shadow_offset: 5.0,
            shadow_flush: false,
            border_width: 0.0,
            mirror: 0.72,
            edge_clear: 0.35,
            overflow: 18.0,
            tint_rgb: None,
        }
    }

    /// Tinted pill preset matching upstream `GlassButton` (`material="tinted"`).
    #[must_use]
    pub const fn tinted_pill(tint_cover: f32) -> Self {
        let mut cfg = Self::clear_pill();
        cfg.material = GlassMaterial::Tinted;
        cfg.frost_cover = tint_cover;
        cfg.refract = 10.0;
        cfg.rim = 0.48;
        cfg.mirror = 0.0;
        cfg
    }

    /// Outline pill preset matching upstream `GlassButton` (`variant="outline"`).
    #[must_use]
    pub const fn outline_pill() -> Self {
        let mut cfg = Self::clear_pill();
        cfg.border_width = 1.0;
        cfg.rim = 0.35;
        cfg
    }

    /// Frosted radial card preset matching upstream `GlassCard`, `GlassDialog`, and popups.
    #[must_use]
    pub const fn frosted_card(radius: f32, blur: f32, tint_cover: f32) -> Self {
        Self {
            material: GlassMaterial::Clear,
            optics: GlassOptics::Radial,
            radius,
            bevel: 48.0,
            body_x: 0.0,
            refract: 14.0,
            magnify: 0.0,
            dispersion: 0.0,
            frost_cover: tint_cover,
            frost_blur: blur,
            frost_mix: 1.0,
            bend_curve: 12.0,
            edge_band: 0.35,
            rim: 0.0,
            fresnel: 0.0,
            inner: 0.0,
            top_refl: 0.0,
            caustic: 0.0,
            rim_width: 1.0,
            bezel_shine: 0.0,
            saturation: 1.35,
            shadow_scale: 0.85,
            shadow_soft: 18.0,
            shadow_offset: 8.0,
            shadow_flush: true,
            border_width: 0.0,
            mirror: 0.0,
            edge_clear: 0.25,
            overflow: 22.0,
            tint_rgb: None,
        }
    }

    /// Curved bezel lens preset matching upstream `RangeSlider`, `Switch`, and `Checkbox`.
    #[must_use]
    pub const fn bezel_knob(frost_cover: f32) -> Self {
        Self {
            material: GlassMaterial::Clear,
            optics: GlassOptics::Bezel,
            radius: 999.0,
            bevel: 34.0,
            body_x: 0.0,
            refract: 10.0,
            magnify: 0.04,
            dispersion: 0.14,
            frost_cover,
            frost_blur: 0.0,
            frost_mix: 1.0,
            bend_curve: 1.6,
            edge_band: 0.35,
            rim: 0.55,
            fresnel: 0.02,
            inner: 0.06,
            top_refl: 0.24,
            caustic: 0.08,
            rim_width: 1.0,
            bezel_shine: 0.62,
            saturation: 1.06,
            shadow_scale: 0.82,
            shadow_soft: 8.0,
            shadow_offset: 3.0,
            shadow_flush: false,
            border_width: 0.0,
            mirror: 0.55,
            edge_clear: 0.20,
            overflow: 14.0,
            tint_rgb: None,
        }
    }
}

/// Dynamic per-frame optical state layered onto a [`GlassSurfaceConfig`].
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct GlassDynamicState {
    /// Press glow `(x, y, radius, amount)`.
    pub glow: [f32; 4],
    /// Pointer light `(x, y, radius, amount)`.
    pub pointer: [f32; 4],
    /// Primary droplet `(x, y, radius, k)`.
    pub drop0: [f32; 4],
    /// Second chain droplet `(x, y, radius, k)`.
    pub drop1: [f32; 4],
    /// Third chain droplet `(x, y, radius, k)`.
    pub drop2: [f32; 4],
    /// Fourth chain droplet `(x, y, radius, k)`.
    pub drop3: [f32; 4],
    /// Melted secondary rounded box `(x, y, hx, hy)`.
    pub blob: [f32; 4],
    /// Melted box shape `(radius, k, neck_x, neck_w)`.
    pub blob_shape: [f32; 4],
    /// Dynamic frost cover override (`None` uses config's `frost_cover`).
    pub frost_override: Option<f32>,
    /// Dynamic body horizontal shift override.
    pub body_x_override: Option<f32>,
    /// Dynamic RGB tint override (for state-driven color morphs such as Pay -> Green).
    pub tint_override: Option<[f32; 3]>,
    /// Cursor-aimed rim light direction `(dx, dy)` and lean mix (`0..=1`).
    pub light_aim: [f32; 3],
}

impl Default for GlassDynamicState {
    fn default() -> Self {
        Self {
            glow: [0.0; 4],
            pointer: [0.0; 4],
            drop0: [0.0; 4],
            drop1: [0.0; 4],
            drop2: [0.0; 4],
            drop3: [0.0; 4],
            blob: [0.0; 4],
            blob_shape: [0.0; 4],
            frost_override: None,
            body_x_override: None,
            tint_override: None,
            light_aim: [0.85, -0.52, 0.0],
        }
    }
}

/// Native UI-thread [`AnimatedValue`] handles bound directly to WGSL shader uniforms.
#[derive(Debug, Clone, Copy, Default)]
pub struct GlassAnimatedUniforms {
    /// Press / success glow intensity (`0.0..=1.0`).
    pub glow: Option<AnimatedValue>,
    /// Lens clearing (`0.0` frosted at rest, `1.0` crystal-clear magnifying lens in flight).
    pub clear: Option<AnimatedValue>,
    /// Droplet merge (`0.0` separated droplets, `1.0` melted into main body).
    pub merge: Option<AnimatedValue>,
}

/// Builds the absolute-positioned non-interactive WGSL shader backdrop child.
pub fn glass_shader_backdrop(
    config: GlassSurfaceConfig,
    dynamic: impl Fn() -> GlassDynamicState + Copy + 'static,
) -> AnyElement {
    glass_shader_backdrop_animated(config, dynamic, GlassAnimatedUniforms::default())
}

fn bind_dynamic_and_anim(
    node: ShaderView,
    dynamic: impl Fn() -> GlassDynamicState + Copy + 'static,
    anim: GlassAnimatedUniforms,
    mirror: f32,
) -> ShaderView {
    let mut node = node
        .uniform("glow", move || vec4_uniform(dynamic().glow))
        .uniform("pointer", move || vec4_uniform(dynamic().pointer))
        .uniform("drop0", move || vec4_uniform(dynamic().drop0))
        .uniform("drop1", move || vec4_uniform(dynamic().drop1))
        .uniform("drop2", move || vec4_uniform(dynamic().drop2))
        .uniform("drop3", move || vec4_uniform(dynamic().drop3))
        .uniform("blob", move || vec4_uniform(dynamic().blob))
        .uniform("blob_shape", move || vec4_uniform(dynamic().blob_shape))
        .uniform("anim_mirror", mirror);
    node = if let Some(glow) = anim.glow {
        node.uniform("anim_glow", &glow)
    } else {
        node.uniform("anim_glow", 0.0_f32)
    };
    node = if let Some(clear) = anim.clear {
        node.uniform("anim_clear", &clear)
    } else {
        node.uniform("anim_clear", 0.0_f32)
    };
    if let Some(merge) = anim.merge {
        node.uniform("anim_merge", &merge)
    } else {
        node.uniform("anim_merge", 0.0_f32)
    }
}

/// Builds the WGSL shader backdrop with optional UI-thread [`AnimatedValue`] uniform bindings.
pub fn glass_shader_backdrop_animated(
    config: GlassSurfaceConfig,
    dynamic: impl Fn() -> GlassDynamicState + Copy + 'static,
    anim: GlassAnimatedUniforms,
) -> AnyElement {
    let Some(compiled) = lens_shader() else {
        return view().into_element();
    };

    let ov = config.overflow.max(0.0);
    let node = shader()
        .source(compiled)
        .absolute()
        .top(px(-ov))
        .bottom(px(-ov))
        .left(px(-ov))
        .right(px(-ov))
        .pointer_events(PointerEvents::None)
        .uniform("shape", move || {
            let dyn_s = dynamic();
            vec4_uniform([
                config.radius,
                config.bevel,
                dyn_s.body_x_override.unwrap_or(config.body_x),
                config.optics.mode_id(),
            ])
        })
        .uniform("optics", move || {
            let dyn_s = dynamic();
            let frost = dyn_s.frost_override.unwrap_or(config.frost_cover);
            vec4_uniform([config.refract, config.magnify, config.dispersion, frost])
        })
        .uniform("frost", move || {
            vec4_uniform([
                config.frost_blur,
                config.frost_mix,
                config.bend_curve,
                config.edge_band,
            ])
        })
        .uniform("light", move || {
            let pal = current_palette();
            vec4_uniform([
                config.rim * pal.rim_scale,
                config.fresnel,
                config.inner,
                config.top_refl,
            ])
        })
        .uniform("accent", move || {
            vec4_uniform([
                config.caustic,
                config.rim_width,
                config.bezel_shine,
                config.saturation,
            ])
        })
        .uniform("shadow", move || {
            let pal = current_palette();
            vec4_uniform([
                pal.shadow_strength * config.shadow_scale,
                config.shadow_soft,
                config.shadow_offset,
                ov,
            ])
        })
        .uniform("surface", move || {
            let pal = current_palette();
            let textured = match config.material {
                GlassMaterial::Clear => 1.0,
                GlassMaterial::Tinted => 0.0,
            };
            vec4_uniform([pal.surface[0], pal.surface[1], pal.surface[2], textured])
        })
        .uniform("tint", move || {
            let rgb = dynamic()
                .tint_override
                .or(config.tint_rgb)
                .unwrap_or(current_palette().frost_center);
            vec4_uniform([rgb[0], rgb[1], rgb[2], config.edge_clear])
        })
        .uniform("border", move || {
            let p = current_palette();
            vec4_uniform([p.border[0], p.border[1], p.border[2], p.border_alpha])
        })
        .uniform("border_dim", move || {
            let dyn_s = dynamic();
            let b_w = if config.border_width > 0.0 {
                config.border_width
            } else if matches!(config.optics, GlassOptics::Radial) && dark() {
                0.95
            } else {
                0.0
            };
            vec4_uniform([
                b_w,
                dyn_s.light_aim[0],
                dyn_s.light_aim[1],
                dyn_s.light_aim[2],
            ])
        });

    bind_dynamic_and_anim(node, dynamic, anim, config.mirror).into_element()
}

/// Props for the reusable [`GlassLayer`] component.
#[derive(Clone, PartialEq, Props)]
pub struct GlassLayerProps {
    /// Material mode (`clear` or `tinted`).
    #[prop(default)]
    pub material: Prop<GlassMaterial>,
    /// Refraction optics mode (`edge`, `bezel`, or `radial`).
    #[prop(default)]
    pub optics: Prop<GlassOptics>,
    /// Corner radius in points (`999.0` for full pill).
    #[prop(default = 999.0)]
    pub radius: Prop<f32>,
    /// Frosted Gaussian blur sigma in points.
    #[prop(default = 0.0)]
    pub blur: Prop<f32>,
    /// Tint / frost cover (`0.0..=1.0`).
    #[prop(default = 0.08)]
    pub tint: Prop<f32>,
    /// Content rendered above the optical glass surface.
    pub children: Prop<Children>,
}

/// Standalone Liquid Glass surface component usable from both Rust and TSX.
#[component]
pub fn GlassLayer(props: GlassLayerProps) -> impl IntoElement {
    let mat = props.material.get_untracked();
    let opt = props.optics.get_untracked();
    let rad = props.radius.get_untracked();
    let blur = props.blur.get_untracked();
    let tint = props.tint.get_untracked();

    let mut cfg = match opt {
        GlassOptics::Edge => match mat {
            GlassMaterial::Clear => GlassSurfaceConfig::clear_pill(),
            GlassMaterial::Tinted => GlassSurfaceConfig::tinted_pill(tint),
        },
        GlassOptics::Bezel => GlassSurfaceConfig::bezel_knob(tint),
        GlassOptics::Radial => GlassSurfaceConfig::frosted_card(rad, blur, tint),
    };
    cfg.radius = rad;
    cfg.frost_blur = blur;
    cfg.frost_cover = tint;

    view()
        .relative()
        .child(glass_shader_backdrop(cfg, GlassDynamicState::default))
        .child(props.children)
}

/// Creates a [`GlassLayerElement`] with default clear glass settings.
pub fn glass_surface() -> GlassLayerElement {
    glass_layer()
}
