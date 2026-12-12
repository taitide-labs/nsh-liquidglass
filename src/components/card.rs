//! `GlassCard` — frosted radial-refraction glass card surface.

use nsh_core::prelude::*;

use crate::layer::{GlassDynamicState, GlassSurfaceConfig, glass_shader_backdrop};
use crate::tokens::{GlassMaterial, GlassOptics, current_palette};

/// Props for [`GlassCard`].
#[derive(Clone, PartialEq, Props)]
pub struct GlassCardProps {
    /// Glass material (`clear` with frost blur or `tinted`).
    #[prop(default)]
    pub material: Prop<GlassMaterial>,
    /// Optical refraction model (`radial` by default for cards).
    #[prop(default = GlassOptics::Radial)]
    pub optics: Prop<GlassOptics>,
    /// Frost tint cover (`None` uses theme-adaptive `0.82` light / `0.58` dark).
    pub tint: Prop<Option<f32>>,
    /// Gaussian frost blur sigma in points (`3.5` default).
    #[prop(default = 3.5)]
    pub blur: Prop<f32>,
    /// Corner radius in points (`24.0` default).
    #[prop(default = 24.0)]
    pub radius: Prop<f32>,
    /// Card body content.
    pub children: Prop<Children>,
}

/// A frosted Liquid Glass card that blurs and subtly bends the backdrop along its rim.
#[component]
pub fn GlassCard(props: GlassCardProps) -> impl IntoElement {
    let material = props.material.get_untracked();
    let optics = props.optics.get_untracked();
    let radius = props.radius.get_untracked();
    let blur = props.blur.get_untracked();
    let tint_prop = props.tint;

    let mut cfg = GlassSurfaceConfig::frosted_card(radius, blur, 0.82);
    cfg.material = material;
    cfg.optics = optics;

    let dynamic = move || {
        let pal = current_palette();
        let frost = tint_prop.get().unwrap_or(pal.card_tint);
        GlassDynamicState {
            frost_override: Some(frost),
            ..GlassDynamicState::default()
        }
    };

    view()
        .relative()
        .rounded(px(radius))
        .p_5()
        .child(glass_shader_backdrop(cfg, dynamic))
        .child(view().relative().child(props.children))
}
