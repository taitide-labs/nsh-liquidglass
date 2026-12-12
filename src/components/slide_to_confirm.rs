//! `GlassSlideToConfirm` — slide-to-confirm glass thumb with hero XL & track-fill variants.

use nsh_base::{button, theme};
use nsh_core::prelude::*;

use crate::icon::{GlassIcon, glass_icon};
use crate::layer::{GlassDynamicState, GlassSurfaceConfig, glass_shader_backdrop};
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

/// Slide-to-confirm control with a clear refracting glass thumb.
#[component]
pub fn GlassSlideToConfirm(
    props: GlassSlideToConfirmProps,
    cx: Scope<GlassSlideToConfirmEvent>,
) -> impl IntoElement {
    let confirmed = signal(false);
    let (track_w, track_h, thumb_w, font_sz) = slide_dims(props.size.get_untracked());
    let pad = 4.0_f32;
    let thumb_h = track_h - pad * 2.0;
    let travel = track_w - thumb_w - pad * 2.0;
    let show_fill = props.fill.get_untracked();
    let label_prop = props.label;
    let success_prop = props.success_label;
    let disabled_prop = props.disabled;

    let mut thumb_cfg = GlassSurfaceConfig::clear_pill();
    thumb_cfg.frost_cover = 0.22;
    thumb_cfg.refract = 16.0;
    thumb_cfg.bevel = 16.0;

    let dynamic = move || GlassDynamicState {
        glow: if confirmed.get() {
            [0.0, 0.0, thumb_h * 2.0, 2.2]
        } else {
            [0.0; 4]
        },
        ..GlassDynamicState::default()
    };

    button()
        .relative()
        .w(px(track_w))
        .h(px(track_h))
        .rounded_full()
        .disabled(move || disabled_prop.get())
        .disabled_style(|s| s.opacity(0.45))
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
        .on_press(move || {
            let next = !confirmed.get_untracked();
            confirmed.set(next);
            if next {
                cx.emit(GlassSlideToConfirmEvent::Confirm);
            }
        })
        .child(
            view()
                .absolute()
                .inset_0()
                .items_center()
                .justify_center()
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
                .relative()
                .w(px(thumb_w))
                .h(px(thumb_h))
                .mt(px(pad))
                .ml(move || px(if confirmed.get() { pad + travel } else { pad }))
                .items_center()
                .justify_center()
                .rounded_full()
                .child(glass_shader_backdrop(thumb_cfg, dynamic))
                .child(when(
                    move || confirmed.get(),
                    move || glass_icon(GlassIcon::Check, 18.0),
                ))
                .child(when(
                    move || !confirmed.get(),
                    move || glass_icon(GlassIcon::ArrowRight, 18.0),
                )),
        )
}
