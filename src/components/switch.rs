//! `GlassSwitch` — on/off toggle whose pill knob is a curved bezel Liquid Glass lens.

use nsh_base::{button, theme};
use nsh_core::prelude::*;

use crate::layer::{GlassDynamicState, GlassSurfaceConfig, glass_shader_backdrop};
use crate::state::Controllable;
use crate::tokens::{GlassSize, accent_blue};

/// Props for [`GlassSwitch`].
#[derive(Clone, PartialEq, Props)]
pub struct GlassSwitchProps {
    /// Controlled checked state.
    pub checked: Prop<Option<bool>>,
    /// Initial checked state when uncontrolled.
    #[prop(default = false)]
    pub default_checked: Prop<bool>,
    /// Optional primary label displayed beside the track.
    pub label: Prop<Option<SharedString>>,
    /// Optional secondary description displayed beneath the label.
    pub description: Prop<Option<SharedString>>,
    /// Control size (`sm`, `md`, `lg`).
    #[prop(default)]
    pub size: Prop<GlassSize>,
    /// Optional active track color (`#3291FF` default).
    pub color: Prop<Option<Hsla>>,
    /// Disables user interaction.
    #[prop(default = false)]
    pub disabled: Prop<bool>,
}

/// Events emitted by [`GlassSwitch`].
#[derive(Event)]
pub enum GlassSwitchEvent {
    /// Emitted when the switch toggles.
    #[args(checked)]
    CheckedChange(bool),
}

fn switch_dims(size: GlassSize) -> (f32, f32, f32, f32) {
    match size {
        GlassSize::Sm => (44.0, 24.0, 26.0, 20.0),
        GlassSize::Md => (54.0, 30.0, 32.0, 24.0),
        GlassSize::Lg | GlassSize::Xl => (64.0, 36.0, 38.0, 30.0),
    }
}

/// On/off toggle with a curved-bezel glass thumb that clears while pressed.
#[component]
pub fn GlassSwitch(props: GlassSwitchProps, cx: Scope<GlassSwitchEvent>) -> impl IntoElement {
    let state = Controllable::new(props.checked, props.default_checked.get_untracked());
    let (track_w, track_h, knob_w, knob_h) = switch_dims(props.size.get_untracked());
    let pad = (track_h - knob_h) * 0.5;
    let travel = track_w - knob_w - pad * 2.0;

    let pressing = signal(false);
    let active_color = props.color.get_untracked().unwrap_or_else(accent_blue);
    let disabled_prop = props.disabled;
    let label_prop = props.label;
    let desc_prop = props.description;

    let knob_cfg = GlassSurfaceConfig::bezel_knob(0.96);
    let dynamic = move || GlassDynamicState {
        frost_override: Some(if pressing.get() { 0.14 } else { 0.96 }),
        ..GlassDynamicState::default()
    };

    let track = button()
        .relative()
        .w(px(track_w))
        .h(px(track_h))
        .rounded_full()
        .role(AccessibilityRole::Switch)
        .accessibility_label(move || {
            label_prop
                .get()
                .unwrap_or_else(|| SharedString::from("Toggle"))
        })
        .selected(move || state.get())
        .disabled(move || disabled_prop.get())
        .disabled_style(|s| s.opacity(0.45))
        .bg(move || {
            if state.get() {
                active_color
            } else if dark() {
                hsla(0.0, 0.0, 1.0, 0.22)
            } else {
                hsla(0.0, 0.0, 0.48, 0.28)
            }
        })
        .on_press_down(move || pressing.set(true))
        .on_press_up(move || pressing.set(false))
        .on_press(move || {
            pressing.set(false);
            let next = state.set(!state.get_untracked());
            cx.emit(GlassSwitchEvent::CheckedChange(next));
        })
        .child(
            view()
                .relative()
                .w(px(knob_w))
                .h(px(knob_h))
                .mt(px(pad))
                .ml(move || px(if state.get() { pad + travel } else { pad }))
                .rounded_full()
                .child(glass_shader_backdrop(knob_cfg, dynamic)),
        );

    view()
        .flex_row()
        .items_center()
        .gap_3()
        .child(track)
        .child(when(
            move || label_prop.get().is_some() || desc_prop.get().is_some(),
            move || {
                view()
                    .flex_col()
                    .gap_0p5()
                    .child(when(
                        move || label_prop.get().is_some(),
                        move || {
                            text(move || label_prop.get().unwrap_or_default())
                                .text_sm()
                                .font_weight(FontWeight::MEDIUM)
                                .text_color(move || theme().foreground)
                        },
                    ))
                    .child(when(
                        move || desc_prop.get().is_some(),
                        move || {
                            text(move || desc_prop.get().unwrap_or_default())
                                .text_xs()
                                .text_color(move || theme().muted_foreground)
                        },
                    ))
            },
        ))
}
