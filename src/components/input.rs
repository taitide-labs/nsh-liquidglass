//! `GlassInput` — frosted glass text input with an animated pinching right-edge clear droplet
//! and IME composition protection.

use nsh_base::{button, input, theme};
use nsh_core::{element::Composition, prelude::*};

use crate::icon::{GlassIcon, glass_icon};
use crate::layer::{
    GlassAnimatedUniforms, GlassDynamicState, GlassSurfaceConfig, glass_shader_backdrop_animated,
};
use crate::physics::{animate_spring, springs};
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

/// Liquid Glass text input with a clear-button droplet that smoothly pinches off on the right.
#[component]
pub fn GlassInput(props: GlassInputProps, cx: Scope<GlassInputEvent>) -> impl IntoElement {
    let initial = props.default_value.get_untracked();
    let state = Controllable::new(props.value, initial);
    let h = input_height(props.size.get_untracked());
    let clearable = props.clearable.get_untracked();
    let placeholder = props.placeholder;
    let error_prop = props.error;
    let composing = signal(false);

    let field_w = 248.0_f32;
    let drop_r = h * 0.44;
    let drop_gap = 8.0_f32;

    let starts_open = clearable && !state.get_untracked().is_empty();
    let merge_av = animated_value(if starts_open { 0.0 } else { 1.0 });

    let mut cfg = GlassSurfaceConfig::frosted_card(999.0, 3.0, 0.56);
    cfg.optics = crate::tokens::GlassOptics::Edge;
    cfg.refract = 11.0;
    cfg.rim = 0.48;
    cfg.inner = 0.05;
    cfg.shadow_soft = 10.0;
    cfg.shadow_offset = 4.0;
    cfg.overflow = h * 1.45;

    let dynamic = move || {
        let show_drop = clearable && !state.get().is_empty();
        if show_drop {
            GlassDynamicState {
                drop0: [field_w * 0.5 + drop_gap + drop_r, 0.0, drop_r, 8.0],
                ..GlassDynamicState::default()
            }
        } else {
            GlassDynamicState::default()
        }
    };

    view()
        .flex_col()
        .gap_2()
        .w(px(field_w + drop_gap + drop_r * 2.0 + 4.0))
        .child(
            view()
                .relative()
                .flex_row()
                .items_center()
                .child(
                    view()
                        .relative()
                        .w(px(field_w))
                        .h(px(h))
                        .rounded_full()
                        .child(glass_shader_backdrop_animated(
                            cfg,
                            dynamic,
                            GlassAnimatedUniforms {
                                merge: Some(merge_av),
                                ..GlassAnimatedUniforms::default()
                            },
                        ))
                        .child(
                            view()
                                .w_full()
                                .h_full()
                                .px_4()
                                .flex_row()
                                .items_center()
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
                                        .on_composition_change(move |comp: &Composition| {
                                            composing.set(comp.composing);
                                        })
                                        .on_change(move |text: &str| {
                                            let next =
                                                state.set(SharedString::from(text.to_owned()));
                                            if clearable {
                                                if next.is_empty() {
                                                    animate_spring(
                                                        &merge_av,
                                                        1.0,
                                                        springs::DROPLET_IN,
                                                        None,
                                                    );
                                                } else {
                                                    animate_spring(
                                                        &merge_av,
                                                        0.0,
                                                        springs::DROPLET_OUT,
                                                        None,
                                                    );
                                                }
                                            }
                                            cx.emit(GlassInputEvent::ValueChange(next));
                                        }),
                                ),
                        ),
                )
                .child(when(
                    move || clearable && !state.get().is_empty() && !composing.get(),
                    move || {
                        button()
                            .ml(px(drop_gap))
                            .w(px(drop_r * 2.0))
                            .h(px(drop_r * 2.0))
                            .items_center()
                            .justify_center()
                            .rounded_full()
                            .focus_visible(|s| {
                                s.outline(px(2.0))
                                    .outline_offset(px(2.0))
                                    .outline_color(move || theme().ring)
                            })
                            .accessibility_label("Clear")
                            .on_press(move || {
                                animate_spring(&merge_av, 1.0, springs::DROPLET_IN, None);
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
