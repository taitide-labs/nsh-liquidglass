//! `GlassSlideToConfirm` — continuous drag slide-to-confirm glass thumb with threshold commit
//! and rubber-band spring-back on incomplete release.

use nsh_base::{button, theme};
use nsh_core::{
    TransformKind,
    animation::{Easing, Extrapolate, Output},
    element::{Animation, Interpolation, PanEvent, Timing, reduce_motion},
    prelude::*,
};

use crate::icon::{GlassIcon, glass_icon};
use crate::layer::{
    GlassAnimatedUniforms, GlassDynamicState, GlassSurfaceConfig, glass_shader_backdrop_animated,
};
use crate::physics::{animate_spring, springs};
use crate::tokens::{GlassSize, accent_blue};

/// Props for [`GlassSlideToConfirm`].
#[derive(Clone, PartialEq, Props)]
pub struct GlassSlideToConfirmProps {
    /// Resting prompt text on the track (e.g. `"Slide to confirm"`).
    #[prop(default = SharedString::from("Slide to confirm"))]
    pub label: Prop<SharedString>,
    /// Label displayed once confirmed.
    #[prop(default = SharedString::from("Confirmed"))]
    pub success_label: Prop<SharedString>,
    /// Track height scale (`sm`, `md`, `lg`, `xl`).
    #[prop(default)]
    pub size: Prop<GlassSize>,
    /// Whether the track shows an active accent fill behind the thumb (`true` default).
    #[prop(default = true)]
    pub fill: Prop<bool>,
    /// Disables user interaction.
    #[prop(default = false)]
    pub disabled: Prop<bool>,
}

/// Events emitted by [`GlassSlideToConfirm`].
#[derive(Event)]
pub enum GlassSlideToConfirmEvent {
    /// Emitted when the slider reaches confirmation.
    Confirm,
}

fn slide_dims(size: GlassSize) -> (f32, f32, f32, f32) {
    match size {
        GlassSize::Sm => (220.0, 40.0, 52.0, 13.0),
        GlassSize::Md => (272.0, 48.0, 62.0, 14.0),
        GlassSize::Lg => (310.0, 56.0, 72.0, 15.0),
        GlassSize::Xl => (360.0, 84.0, 108.0, 18.0),
    }
}

/// Slide-to-confirm control with continuous native pan drag and rubber-band spring return.
#[component]
pub fn GlassSlideToConfirm(
    props: GlassSlideToConfirmProps,
    cx: Scope<GlassSlideToConfirmEvent>,
) -> impl IntoElement {
    let confirmed = signal(false);
    let (track_w, track_h, thumb_w, font_sz) = slide_dims(props.size.get_untracked());
    let pad = 4.0_f32;
    let thumb_h = track_h - pad * 2.0;
    let travel = (track_w - thumb_w - pad * 2.0).max(1.0);
    let show_fill = props.fill.get_untracked();
    let label_prop = props.label;
    let success_prop = props.success_label;
    let disabled_prop = props.disabled;

    let thumb_x = animated_value(0.0);
    let clamped_x = thumb_x.interpolate_with(
        &[0.0, travel],
        Output::Numbers(vec![0.0, travel]),
        Interpolation::extrapolate(Extrapolate::Clamp),
    );
    let clear_av = animated_value(0.0);
    let glow_av = animated_value(0.0);
    let scale_x = animated_value(1.0);
    let scale_y = animated_value(1.0);

    let confirm_glow = Animation::sequence([
        Animation::timing(&glow_av, 2.3, Timing::new(120.0, Easing::EaseOut)),
        Animation::timing(&glow_av, 0.0, Timing::new(380.0, Easing::EaseInOut)),
    ]);

    let mut thumb_cfg = GlassSurfaceConfig::clear_pill();
    thumb_cfg.frost_cover = 0.24;
    thumb_cfg.refract = 16.0;
    thumb_cfg.bevel = 40.0;

    let glow_for_pan = confirm_glow.clone();
    let glow_for_click = confirm_glow;

    view()
        .relative()
        .w(px(track_w))
        .h(px(track_h))
        .rounded_full()
        .bg(move || {
            if show_fill && confirmed.get() {
                accent_blue()
            } else if dark() {
                hsla(0.0, 0.0, 1.0, 0.09)
            } else {
                hsla(0.0, 0.0, 0.0, 0.06)
            }
        })
        .border_1()
        .border_color(move || theme().border)
        .child(
            view()
                .absolute()
                .inset_0()
                .items_center()
                .justify_center()
                .pointer_events(PointerEvents::None)
                .child(
                    text(move || {
                        if confirmed.get() {
                            success_prop.get()
                        } else {
                            label_prop.get()
                        }
                    })
                    .text_size(px(font_sz))
                    .font_weight(FontWeight::MEDIUM)
                    .text_color(move || {
                        if show_fill && confirmed.get() {
                            hsla(0.0, 0.0, 1.0, 0.96)
                        } else {
                            color(theme().muted_foreground)
                        }
                    }),
                ),
        )
        .child(
            view()
                .absolute()
                .top(px(pad))
                .left(px(pad))
                .w(px(thumb_w))
                .h(px(thumb_h))
                .bind_translate_x(&clamped_x)
                .bind_transform(TransformKind::ScaleX, &scale_x)
                .bind_transform(TransformKind::ScaleY, &scale_y)
                .pan_values(Some(&thumb_x), None)
                .pan_enabled(move || !disabled_prop.get())
                .on_pan_start(move |_: &PanEvent| {
                    animate_spring(&clear_av, 1.0, springs::PRESS, None);
                    animate_spring(&scale_x, 1.12, springs::PRESS, None);
                    animate_spring(&scale_y, 1.05, springs::PRESS, None);
                })
                .on_pan_end(move |ev: &PanEvent| {
                    animate_spring(&clear_av, 0.0, springs::SLIDE, None);
                    animate_spring(&scale_x, 1.0, springs::SLIDE, None);
                    animate_spring(&scale_y, 1.0, springs::SLIDE, None);
                    let pos = ev
                        .value_x
                        .unwrap_or_else(|| {
                            let base = if confirmed.get_untracked() {
                                travel
                            } else {
                                0.0
                            };
                            base + ev.translation.x.0
                        })
                        .clamp(0.0, travel);
                    if !ev.cancelled && pos >= travel * 0.72 {
                        let was_confirmed = confirmed.get_untracked();
                        confirmed.set(true);
                        animate_spring(&thumb_x, travel, springs::SLIDE, Some(ev.velocity_x * 0.2));
                        if !was_confirmed {
                            if !reduce_motion() {
                                drop(glow_for_pan.start());
                            }
                            cx.emit(GlassSlideToConfirmEvent::Confirm);
                        }
                    } else {
                        confirmed.set(false);
                        animate_spring(&thumb_x, 0.0, springs::PRESS, Some(ev.velocity_x * 0.25));
                    }
                })
                .child(
                    button()
                        .relative()
                        .w_full()
                        .h_full()
                        .items_center()
                        .justify_center()
                        .rounded_full()
                        .disabled(move || disabled_prop.get())
                        .disabled_style(|s| s.opacity(0.45))
                        .focus_visible(|s| {
                            s.outline(px(2.0))
                                .outline_offset(px(2.0))
                                .outline_color(move || theme().ring)
                        })
                        .accessibility_label(move || {
                            if confirmed.get() {
                                success_prop.get()
                            } else {
                                label_prop.get()
                            }
                        })
                        .on_press(move || {
                            let next = !confirmed.get_untracked();
                            confirmed.set(next);
                            animate_spring(
                                &thumb_x,
                                if next { travel } else { 0.0 },
                                springs::SLIDE,
                                None,
                            );
                            if next {
                                if !reduce_motion() {
                                    drop(glow_for_click.start());
                                }
                                cx.emit(GlassSlideToConfirmEvent::Confirm);
                            }
                        })
                        .child(glass_shader_backdrop_animated(
                            thumb_cfg,
                            GlassDynamicState::default,
                            GlassAnimatedUniforms {
                                glow: Some(glow_av),
                                clear: Some(clear_av),
                                ..GlassAnimatedUniforms::default()
                            },
                        ))
                        .child(when(
                            move || confirmed.get(),
                            move || glass_icon(GlassIcon::Check, 18.0),
                        ))
                        .child(when(
                            move || !confirmed.get(),
                            move || glass_icon(GlassIcon::ArrowRight, 18.0),
                        )),
                ),
        )
}
