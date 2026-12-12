//! `GlassBadge` — clear glass status pill with optional live dot indicator.

use nsh_base::theme;
use nsh_core::element::IntoProp;
use nsh_core::prelude::*;

use crate::layer::{GlassDynamicState, GlassSurfaceConfig, glass_shader_backdrop};

/// Props for [`GlassBadge`].
#[derive(Clone, PartialEq, Props)]
pub struct GlassBadgeProps {
    /// Badge text label.
    pub label: Prop<SharedString>,
    /// Optional status dot color.
    pub dot_color: Prop<Option<Hsla>>,
    /// Frost tint cover (`0.18` default for clear pill legibility).
    #[prop(default = 0.18)]
    pub tint: Prop<f32>,
}

/// A compact clear glass pill badge.
#[component]
pub fn GlassBadge(props: GlassBadgeProps) -> impl IntoElement {
    let mut cfg = GlassSurfaceConfig::clear_pill();
    cfg.frost_cover = props.tint.get_untracked();
    cfg.bevel = 12.0;
    cfg.refract = 9.0;
    cfg.shadow_soft = 8.0;
    cfg.shadow_offset = 3.0;
    cfg.overflow = 12.0;

    let label_prop = props.label;
    let dot_prop = props.dot_color;

    view()
        .relative()
        .h(px(30.0))
        .rounded_full()
        .child(glass_shader_backdrop(cfg, GlassDynamicState::default))
        .child(
            view()
                .h_full()
                .px_3()
                .flex_row()
                .items_center()
                .gap_2()
                .child(when(
                    move || dot_prop.get().is_some(),
                    move || {
                        let c = dot_prop
                            .get()
                            .unwrap_or_else(|| hsla(142.0 / 360.0, 0.72, 0.45, 1.0));
                        view().w(px(7.0)).h(px(7.0)).rounded_full().bg(c)
                    },
                ))
                .child(
                    text(move || label_prop.get())
                        .text_xs()
                        .font_weight(FontWeight::MEDIUM)
                        .text_color(move || theme().foreground),
                ),
        )
}

/// Creates a [`GlassBadgeElement`] with the given label.
pub fn glass_badge_with<M>(label: impl IntoProp<SharedString, M>) -> GlassBadgeElement {
    glass_badge().label(label)
}
