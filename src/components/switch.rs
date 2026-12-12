//! `GlassSwitch` — on/off toggle whose bezel glass knob glides on a native 120fps spring,
//! clearing into a magnifying refracting lens while in flight and supporting direct drag.

use nsh_base::{button, theme};
use nsh_core::{
    TransformKind,
    animation::{Easing, Extrapolate, Output},
    element::{Animation, Interpolation, PanEvent, Timing, reduce_motion},
    prelude::*,
};

use crate::layer::{
    GlassAnimatedUniforms, GlassDynamicState, GlassSurfaceConfig, glass_shader_backdrop_animated,
};
use crate::physics::{animate_spring, springs};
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

/// On/off toggle with a spring-sliding bezel glass thumb that clears while moving.
#[component]
pub fn GlassSwitch(props: GlassSwitchProps, cx: Scope<GlassSwitchEvent>) -> impl IntoElement {
    let initial = props.default_checked.get_untracked();
    let state = Controllable::new(props.checked, initial);
    let (track_w, track_h, knob_w, knob_h) = switch_dims(props.size.get_untracked());
    let pad = (track_h - knob_h) * 0.5;
    let travel = (track_w - knob_w - pad * 2.0).max(1.0);

    let active_color = props.color.get_untracked().unwrap_or_else(accent_blue);
    let disabled_prop = props.disabled;
    let label_prop = props.label;
    let desc_prop = props.description;

    let knob_x = animated_value(if state.get_untracked() { travel } else { 0.0 });
    let clamped_x = knob_x.interpolate_with(
        &[0.0, travel],
        Output::Numbers(vec![0.0, travel]),
        Interpolation::extrapolate(Extrapolate::Clamp),
    );
    let clear_av = animated_value(0.0);
    let scale_x = animated_value(1.0);

    let flight_clear = Animation::sequence([
        Animation::timing(&clear_av, 1.0, Timing::new(75.0, Easing::EaseOut)),
        Animation::timing(&clear_av, 0.0, Timing::new(230.0, Easing::EaseInOut)),
    ]);
    let flight_stretch = Animation::sequence([
        Animation::timing(&scale_x, 1.18, Timing::new(80.0, Easing::EaseOut)),
        Animation::spring(&scale_x, 1.0, springs::SLIDE.to_nsh_spring(None)),
    ]);

    let knob_cfg = GlassSurfaceConfig::bezel_knob(0.96);

    let track = view()
        .relative()
        .w(px(track_w))
        .h(px(track_h))
        .pan_values(Some(&knob_x), None)
        .pan_enabled(move || !disabled_prop.get())
        .on_pan_start(move |_: &PanEvent| {
            animate_spring(&clear_av, 1.0, springs::PRESS, None);
            animate_spring(&scale_x, 1.18, springs::PRESS, None);
        })
        .on_pan_end(move |ev: &PanEvent| {
            animate_spring(&clear_av, 0.0, springs::SLIDE, None);
            animate_spring(&scale_x, 1.0, springs::SLIDE, None);
            let pos = ev
                .value_x
                .unwrap_or_else(|| {
                    let base = if state.get_untracked() { travel } else { 0.0 };
                    base + ev.translation.x.0
                })
                .clamp(0.0, travel);
            let next_checked = if ev.cancelled {
                state.get_untracked()
            } else {
                pos >= travel * 0.5
            };
            let applied = state.set(next_checked);
            animate_spring(
                &knob_x,
                if applied { travel } else { 0.0 },
                springs::SLIDE,
                Some(ev.velocity_x * 0.2),
            );
            if !ev.cancelled {
                cx.emit(GlassSwitchEvent::CheckedChange(applied));
            }
        })
        .child(
            button()
                .relative()
                .w(px(track_w))
                .h(px(track_h))
                .rounded_full()
                .role(AccessibilityRole::Switch)
                .focus_visible(|s| {
                    s.outline(px(2.0))
                        .outline_offset(px(2.0))
                        .outline_color(move || theme().ring)
                })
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
                .on_press_down(move || {
                    animate_spring(&clear_av, 1.0, springs::PRESS, None);
                    animate_spring(&scale_x, 1.15, springs::PRESS, None);
                })
                .on_press_up(move || {
                    animate_spring(&clear_av, 0.0, springs::SLIDE, None);
                    animate_spring(&scale_x, 1.0, springs::SLIDE, None);
                })
                .on_press(move || {
                    let next = state.set(!state.get_untracked());
                    animate_spring(
                        &knob_x,
                        if next { travel } else { 0.0 },
                        springs::SLIDE,
                        None,
                    );
                    if !reduce_motion() {
                        drop(flight_clear.start());
                        drop(flight_stretch.start());
                    }
                    cx.emit(GlassSwitchEvent::CheckedChange(next));
                })
                .child(
                    view()
                        .absolute()
                        .top(px(pad))
                        .left(px(pad))
                        .w(px(knob_w))
                        .h(px(knob_h))
                        .rounded_full()
                        .pointer_events(PointerEvents::None)
                        .bind_translate_x(&clamped_x)
                        .bind_transform(TransformKind::ScaleX, &scale_x)
                        .child(glass_shader_backdrop_animated(
                            knob_cfg,
                            GlassDynamicState::default,
                            GlassAnimatedUniforms {
                                clear: Some(clear_av),
                                ..GlassAnimatedUniforms::default()
                            },
                        )),
                ),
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
