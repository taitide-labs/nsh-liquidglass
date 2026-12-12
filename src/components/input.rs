//! `GlassInput` — frosted glass text input with a pinching right-edge clear droplet.

use nsh_base::{button, input, theme};
use nsh_core::prelude::*;

use crate::icon::{GlassIcon, glass_icon};
use crate::layer::{GlassDynamicState, GlassSurfaceConfig, glass_shader_backdrop};
use crate::state::Controllable;
use crate::tokens::GlassSize;

/// Props for [`GlassInput`].
#[derive(Clone, PartialEq, Props)]
pub struct GlassInputProps {
    /// Controlled input text value.
    pub value: Prop<Option<SharedString>>,
    /// Initial text value when uncontrolled.
    #[prop(default)]
    pub default_value: Prop<SharedString>,
    /// Placeholder text shown when empty.
    #[prop(default = SharedString::from("Type something..."))]
    pub placeholder: Prop<SharedString>,
    /// Control height (`sm`, `md`, `lg`).
    #[prop(default)]
    pub size: Prop<GlassSize>,
    /// Show right-edge clear droplet when non-empty (`true` default).
    #[prop(default = true)]
    pub clearable: Prop<bool>,
    /// Optional validation error text shown as a frosted pill below.
    pub error: Prop<Option<SharedString>>,
}

/// Events emitted by [`GlassInput`].
#[derive(Event)]
pub enum GlassInputEvent {
    /// Emitted when the input text changes.
    #[args(value)]
    ValueChange(SharedString),
}

fn input_height(size: GlassSize) -> f32 {
    match size {
        GlassSize::Sm => 34.0,
        GlassSize::Md => 42.0,
        GlassSize::Lg | GlassSize::Xl => 50.0,
    }
}

/// Liquid Glass text input with an SDF clear-button droplet that pinches off on the right edge.
#[component]
pub fn GlassInput(props: GlassInputProps, cx: Scope<GlassInputEvent>) -> impl IntoElement {
    let state = Controllable::new(props.value, props.default_value.get_untracked());
    let h = input_height(props.size.get_untracked());
    let clearable = props.clearable.get_untracked();
    let placeholder = props.placeholder;
    let error_prop = props.error;

    let mut cfg = GlassSurfaceConfig::frosted_card(999.0, 3.5, 0.74);
    cfg.optics = crate::tokens::GlassOptics::Edge;
    cfg.refract = 11.0;
    cfg.shadow_soft = 10.0;
    cfg.shadow_offset = 4.0;
    cfg.overflow = 16.0;

    let dynamic = move || {
        let has_text = clearable && !state.get().is_empty();
        if has_text {
            GlassDynamicState {
                drop0: [128.0, 0.0, h * 0.42, 8.0],
                ..GlassDynamicState::default()
            }
        } else {
            GlassDynamicState::default()
        }
    };

    view()
        .flex_col()
        .gap_2()
        .w(px(280.0))
        .child(
            view()
                .relative()
                .h(px(h))
                .px_4()
                .flex_row()
                .items_center()
                .gap_2()
                .rounded_full()
                .child(glass_shader_backdrop(cfg, dynamic))
                .child(
                    input()
                        .flex_1()
                        .min_w_0()
                        .h(px(h - 4.0))
                        .text_sm()
                        .text_color(move || theme().foreground)
                        .placeholder(move || placeholder.get().to_string())
                        .placeholder_color(|| color(theme().muted_foreground))
                        .caret_color(|| color(theme().primary))
                        .value(move || state.get().to_string())
                        .on_change(move |text: &str| {
                            let next = state.set(SharedString::from(text.to_owned()));
                            cx.emit(GlassInputEvent::ValueChange(next));
                        }),
                )
                .child(when(
                    move || clearable && !state.get().is_empty(),
                    move || {
                        button()
                            .w(px(24.0))
                            .h(px(24.0))
                            .items_center()
                            .justify_center()
                            .rounded_full()
                            .accessibility_label("Clear")
                            .on_press(move || {
                                let next = state.set(SharedString::default());
                                cx.emit(GlassInputEvent::ValueChange(next));
                            })
                            .child(glass_icon(GlassIcon::Close, 13.0))
                    },
                )),
        )
        .child(when(
            move || error_prop.get().is_some(),
            move || {
                text(move || error_prop.get().unwrap_or_default())
                    .text_xs()
                    .px_3()
                    .text_color(move || theme().destructive)
            },
        ))
}
