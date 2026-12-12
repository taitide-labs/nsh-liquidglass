//! `GlassSlider` — range slider with `#3291FF` track and frosted-to-clear bezel glass thumb.

use nsh_base::{button, theme};
use nsh_core::prelude::*;

use crate::components::counter::glass_counter;
use crate::icon::{GlassIcon, glass_icon};
use crate::layer::{GlassDynamicState, GlassSurfaceConfig, glass_shader_backdrop};
use crate::state::Controllable;
use crate::tokens::{GlassSize, accent_blue};

/// Props for [`GlassSlider`].
#[derive(Clone, PartialEq, Props)]
pub struct GlassSliderProps {
    /// Controlled numeric value.
    pub value: Prop<Option<f64>>,
    /// Initial value when uncontrolled (`40.0` default).
    #[prop(default = 40.0)]
    pub default_value: Prop<f64>,
    /// Minimum value (`0.0` default).
    #[prop(default = 0.0)]
    pub min: Prop<f64>,
    /// Maximum value (`100.0` default).
    #[prop(default = 100.0)]
    pub max: Prop<f64>,
    /// Step increment (`5.0` default).
    #[prop(default = 5.0)]
    pub step: Prop<f64>,
    /// Optional label shown above the track.
    pub label: Prop<Option<SharedString>>,
    /// Show numeric counter beside the label (`true` default).
    #[prop(default = true)]
    pub show_value: Prop<bool>,
    /// Optional leading icon beside the track.
    pub start_icon: Prop<Option<GlassIcon>>,
    /// Optional trailing icon beside the track.
    pub end_icon: Prop<Option<GlassIcon>>,
    /// Track thickness scale (`sm`, `md`, `lg`, `xl`).
    #[prop(default)]
    pub size: Prop<GlassSize>,
    /// Optional active track fill color (`#3291FF` default).
    pub color: Prop<Option<Hsla>>,
}

/// Events emitted by [`GlassSlider`].
#[derive(Event)]
pub enum GlassSliderEvent {
    /// Emitted when the slider value changes.
    #[args(value)]
    ValueChange(f64),
}

fn slider_dims(size: GlassSize) -> (f32, f32, f32) {
    match size {
        GlassSize::Sm => (8.0, 30.0, 20.0),
        GlassSize::Md => (10.0, 36.0, 24.0),
        GlassSize::Lg => (14.0, 42.0, 28.0),
        GlassSize::Xl => (20.0, 48.0, 34.0),
    }
}

/// Clamps and snaps a slider value into `[min, max]` along `step`.
#[must_use]
pub fn snap_slider_value(raw: f64, min: f64, max: f64, step: f64) -> f64 {
    let lo = min.min(max);
    let hi = max.max(min);
    let clamped = raw.clamp(lo, hi);
    if step <= 0.0 {
        return clamped;
    }
    let steps = ((clamped - lo) / step).round();
    (lo + steps * step).clamp(lo, hi)
}

/// Range slider with a bezel Liquid Glass pill thumb.
#[component]
pub fn GlassSlider(props: GlassSliderProps, cx: Scope<GlassSliderEvent>) -> impl IntoElement {
    let min = props.min.get_untracked();
    let max = props.max.get_untracked();
    let step = props.step.get_untracked().max(1.0);
    let initial = snap_slider_value(props.default_value.get_untracked(), min, max, step);
    let state = Controllable::new(props.value, initial);

    let (track_h, thumb_w, thumb_h) = slider_dims(props.size.get_untracked());
    let track_w = 240.0_f32;
    let active_color = props.color.get_untracked().unwrap_or_else(accent_blue);
    let pressing = signal(false);

    let label_prop = props.label;
    let show_val = props.show_value.get_untracked();
    let start_ic = props.start_icon.get_untracked();
    let end_ic = props.end_icon.get_untracked();

    let thumb_cfg = GlassSurfaceConfig::bezel_knob(0.95);
    let dynamic = move || GlassDynamicState {
        frost_override: Some(if pressing.get() { 0.12 } else { 0.95 }),
        ..GlassDynamicState::default()
    };

    let ratio = move || {
        let span = (max - min).max(1e-6);
        ((state.get() - min) / span).clamp(0.0, 1.0) as f32
    };

    let step_by = move |delta: f64| {
        let next = snap_slider_value(state.get_untracked() + delta, min, max, step);
        let applied = state.set(next);
        cx.emit(GlassSliderEvent::ValueChange(applied));
    };

    view()
        .flex_col()
        .gap_2p5()
        .w(px(track_w + 56.0))
        .child(when(
            move || label_prop.get().is_some() || show_val,
            move || {
                view()
                    .flex_row()
                    .items_center()
                    .justify_between()
                    .child(
                        text(move || label_prop.get().unwrap_or_default())
                            .text_sm()
                            .font_weight(FontWeight::MEDIUM)
                            .text_color(move || theme().foreground),
                    )
                    .child(when(
                        move || show_val,
                        move || glass_counter().value(move || state.get()).font_size(14.0),
                    ))
            },
        ))
        .child(
            view()
                .flex_row()
                .items_center()
                .gap_3()
                .child(
                    button()
                        .w(px(22.0))
                        .h(px(22.0))
                        .items_center()
                        .justify_center()
                        .rounded_full()
                        .accessibility_label("Decrease")
                        .on_press(move || step_by(-step))
                        .child(
                            start_ic
                                .map(|ic| glass_icon(ic, 15.0).into_element())
                                .unwrap_or_else(|| {
                                    glass_icon(GlassIcon::Minus, 13.0).into_element()
                                }),
                        ),
                )
                .child(
                    view()
                        .relative()
                        .w(px(track_w))
                        .h(px(thumb_h))
                        .justify_center()
                        .child(
                            view()
                                .w(px(track_w))
                                .h(px(track_h))
                                .rounded_full()
                                .bg(move || {
                                    if dark() {
                                        hsla(0.0, 0.0, 1.0, 0.16)
                                    } else {
                                        hsla(0.0, 0.0, 0.0, 0.12)
                                    }
                                })
                                .child(
                                    view()
                                        .h(px(track_h))
                                        .w(move || px((ratio() * track_w).max(track_h)))
                                        .rounded_full()
                                        .bg(active_color),
                                ),
                        )
                        .child(
                            button()
                                .absolute()
                                .top(px(0.0))
                                .left(move || px(ratio() * (track_w - thumb_w)))
                                .w(px(thumb_w))
                                .h(px(thumb_h))
                                .rounded_full()
                                .accessibility_label("Slider thumb")
                                .on_press_down(move || pressing.set(true))
                                .on_press_up(move || pressing.set(false))
                                .on_press(move || {
                                    pressing.set(false);
                                    step_by(step);
                                })
                                .child(glass_shader_backdrop(thumb_cfg, dynamic)),
                        ),
                )
                .child(
                    button()
                        .w(px(22.0))
                        .h(px(22.0))
                        .items_center()
                        .justify_center()
                        .rounded_full()
                        .accessibility_label("Increase")
                        .on_press(move || step_by(step))
                        .child(
                            end_ic
                                .map(|ic| glass_icon(ic, 15.0).into_element())
                                .unwrap_or_else(|| {
                                    glass_icon(GlassIcon::Plus, 13.0).into_element()
                                }),
                        ),
                ),
        )
}
