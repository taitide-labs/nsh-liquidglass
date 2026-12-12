//! `GlassActionButton` — glass pill with a separated right-edge SDF droplet that stretches a
//! gooey liquid bridge and merges on press, with idempotent pending lock and success glow pulse.

use nsh_base::{button, theme};
use nsh_core::{
    animation::Easing,
    element::{Animation, Timing, reduce_motion},
    prelude::*,
};

use crate::icon::{GlassIcon, glass_icon, glass_icon_colored};
use crate::layer::{
    GlassAnimatedUniforms, GlassDynamicState, GlassSurfaceConfig, glass_shader_backdrop_animated,
};
use crate::physics::{animate_spring, springs};
use crate::tokens::{GlassMaterial, GlassSize};

/// Lifecycle state of [`GlassActionButton`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Hash, PropEnum)]
#[non_exhaustive]
pub enum GlassActionState {
    /// Resting with separated right-edge arrow droplet.
    #[default]
    Idle,
    /// Droplet merged while asynchronous work runs.
    Pending,
    /// Action succeeded with center glow and checkmark.
    Success,
    /// Action failed with error label.
    Error,
}

/// Props for [`GlassActionButton`].
#[derive(Clone, PartialEq, Props)]
pub struct GlassActionButtonProps {
    /// Resting button label.
    pub label: Prop<SharedString>,
    /// Label displayed while pending.
    #[prop(default = SharedString::from("Working..."))]
    pub pending_label: Prop<SharedString>,
    /// Label displayed after success.
    #[prop(default = SharedString::from("Done"))]
    pub success_label: Prop<SharedString>,
    /// Label displayed after error.
    #[prop(default = SharedString::from("Retry"))]
    pub error_label: Prop<SharedString>,
    /// Optional controlled lifecycle state.
    pub state: Prop<Option<GlassActionState>>,
    /// Glass material (`clear` or `tinted`).
    #[prop(default)]
    pub material: Prop<GlassMaterial>,
    /// Control height (`sm`, `md`, `lg`).
    #[prop(default)]
    pub size: Prop<GlassSize>,
    /// Optional trailing droplet icon (`ArrowRight` default).
    #[prop(default = GlassIcon::ArrowRight)]
    pub icon: Prop<GlassIcon>,
    /// High-contrast inverted dark/light tinted glass (`Pay now` style).
    #[prop(default = false)]
    pub dark_tint: Prop<bool>,
    /// Turn `#30d158` green on success (`Pay now -> Paid` style).
    #[prop(default = false)]
    pub success_green: Prop<bool>,
}

/// Events emitted by [`GlassActionButton`].
#[derive(Event)]
pub enum GlassActionButtonEvent {
    /// Emitted when the action button is triggered.
    Action,
}

fn action_metrics(size: GlassSize) -> (f32, f32, f32) {
    match size {
        GlassSize::Sm => (34.0, 14.0, 13.0),
        GlassSize::Md => (42.0, 18.0, 14.0),
        GlassSize::Lg | GlassSize::Xl => (50.0, 22.0, 15.0),
    }
}

/// Pill action button with a gooey right-edge SDF droplet that smoothly merges into the body.
#[component]
pub fn GlassActionButton(
    props: GlassActionButtonProps,
    cx: Scope<GlassActionButtonEvent>,
) -> impl IntoElement {
    let internal_state = signal(GlassActionState::Idle);
    let controlled = props.state;
    let current_state = move || controlled.get().unwrap_or_else(|| internal_state.get());

    let (height, pad_x, font_sz) = action_metrics(props.size.get_untracked());
    let drop_r = height * 0.48;
    let drop_gap = 8.0_f32;
    let pill_w = signal(132.0_f32);

    let merge_av = animated_value(0.0);
    let glow_av = animated_value(0.0);
    let scale_av = animated_value(1.0);
    let icon_tx = animated_value(0.0);

    let success_glow = Animation::sequence([
        Animation::timing(&glow_av, 2.35, Timing::new(140.0, Easing::EaseOut)),
        Animation::timing(&glow_av, 0.0, Timing::new(420.0, Easing::EaseInOut)),
    ]);
    let success_swell = Animation::sequence([
        Animation::timing(&scale_av, 1.07, Timing::new(110.0, Easing::EaseOut)),
        Animation::spring(&scale_av, 1.0, springs::PRESS.to_nsh_spring(None)),
    ]);

    let dark_tint = props.dark_tint.get_untracked();
    let success_green = props.success_green.get_untracked();
    let material = props.material.get_untracked();
    let mut cfg = match material {
        GlassMaterial::Clear => GlassSurfaceConfig::clear_pill(),
        GlassMaterial::Tinted => GlassSurfaceConfig::tinted_pill(0.92),
    };
    cfg.overflow = height * 1.65;

    let dynamic = move || {
        let half_w = pill_w.get() * 0.5;
        let drop_x = half_w + drop_gap + drop_r;
        let st = current_state();
        let tint_override = if success_green && st == GlassActionState::Success {
            Some([0.188, 0.820, 0.345])
        } else if dark_tint {
            if dark() {
                Some([0.96, 0.96, 0.97])
            } else {
                Some([0.09, 0.09, 0.10])
            }
        } else {
            None
        };
        GlassDynamicState {
            glow: [0.0, 0.0, height * 1.9, 0.0],
            drop0: [drop_x, 0.0, drop_r, 8.5],
            tint_override,
            ..GlassDynamicState::default()
        }
    };

    let label_prop = props.label;
    let pending_prop = props.pending_label;
    let success_prop = props.success_label;
    let error_prop = props.error_label;
    let icon_val = props.icon.get_untracked();

    view()
        .relative()
        .flex_row()
        .items_center()
        .pr(px(drop_gap + drop_r * 2.0 + 4.0))
        .bind_scale(&scale_av)
        .child(
            button()
                .relative()
                .h(px(height))
                .rounded_full()
                .focus_visible(|s| {
                    s.outline(px(2.0))
                        .outline_offset(px(2.0))
                        .outline_color(move || theme().ring)
                })
                .on_layout(move |bounds: &Bounds<Points>| {
                    let w = bounds.size.width.0;
                    if w > 1.0 {
                        pill_w.set(w);
                    }
                })
                .on_press_down(move || {
                    if current_state() == GlassActionState::Idle {
                        animate_spring(&merge_av, 0.55, springs::DROPLET_IN, None);
                        animate_spring(
                            &icon_tx,
                            -(drop_gap + drop_r) * 0.55,
                            springs::DROPLET_IN,
                            None,
                        );
                        animate_spring(&scale_av, 1.05, springs::PRESS, None);
                    }
                })
                .on_press_up(move || {
                    if current_state() == GlassActionState::Idle {
                        animate_spring(&scale_av, 1.0, springs::PRESS, None);
                    }
                })
                .on_press(move || {
                    let st = current_state();
                    if st == GlassActionState::Pending {
                        return;
                    }
                    if controlled.get_untracked().is_none() {
                        match st {
                            GlassActionState::Idle | GlassActionState::Error => {
                                internal_state.set(GlassActionState::Pending);
                                let merge_end =
                                    merge_av.spring(1.0, springs::DROPLET_IN.to_nsh_spring(None));
                                animate_spring(
                                    &icon_tx,
                                    -(drop_gap + drop_r),
                                    springs::DROPLET_IN,
                                    None,
                                );
                                animate_spring(&glow_av, 1.15, springs::PRESS, None);
                                let sg = success_glow.clone();
                                let ss = success_swell.clone();
                                if reduce_motion() {
                                    merge_av.set(1.0);
                                    internal_state.set(GlassActionState::Success);
                                    glow_av.set(0.0);
                                    scale_av.set(1.0);
                                } else {
                                    spawn(async move {
                                        let _ = merge_end.await;
                                        internal_state.set(GlassActionState::Success);
                                        drop(sg.start());
                                        drop(ss.start());
                                    });
                                }
                            }
                            GlassActionState::Success => {
                                internal_state.set(GlassActionState::Idle);
                                animate_spring(&merge_av, 0.0, springs::DROPLET_OUT, None);
                                animate_spring(&icon_tx, 0.0, springs::DROPLET_OUT, None);
                                animate_spring(&glow_av, 0.0, springs::PRESS, None);
                            }
                            GlassActionState::Pending => {}
                        }
                    }
                    cx.emit(GlassActionButtonEvent::Action);
                })
                .child(glass_shader_backdrop_animated(
                    cfg,
                    dynamic,
                    GlassAnimatedUniforms {
                        glow: Some(glow_av),
                        merge: Some(merge_av),
                        ..GlassAnimatedUniforms::default()
                    },
                ))
                .child(
                    view()
                        .h_full()
                        .px(px(pad_x))
                        .flex_row()
                        .items_center()
                        .justify_center()
                        .gap_2()
                        .child(
                            text(move || match current_state() {
                                GlassActionState::Idle => label_prop.get(),
                                GlassActionState::Pending => pending_prop.get(),
                                GlassActionState::Success => success_prop.get(),
                                GlassActionState::Error => error_prop.get(),
                            })
                            .text_size(px(font_sz))
                            .font_weight(FontWeight::MEDIUM)
                            .text_color(move || {
                                let st = current_state();
                                if success_green && st == GlassActionState::Success {
                                    hsla(0.0, 0.0, 0.06, 1.0)
                                } else if dark_tint {
                                    if dark() {
                                        hsla(0.0, 0.0, 0.08, 1.0)
                                    } else {
                                        hsla(0.0, 0.0, 1.0, 0.98)
                                    }
                                } else {
                                    color(theme().foreground)
                                }
                            }),
                        )
                        .child(when(
                            move || current_state() == GlassActionState::Success,
                            move || {
                                if success_green {
                                    glass_icon_colored(GlassIcon::Check, 15.0, "#111111")
                                        .into_element()
                                } else {
                                    glass_icon(GlassIcon::Check, 15.0).into_element()
                                }
                            },
                        )),
                ),
        )
        .child(
            view()
                .absolute()
                .top(px((height - drop_r * 2.0) * 0.5))
                .left(move || px(pill_w.get() + drop_gap))
                .w(px(drop_r * 2.0))
                .h(px(drop_r * 2.0))
                .items_center()
                .justify_center()
                .pointer_events(PointerEvents::None)
                .bind_translate_x(&icon_tx)
                .child(when(
                    move || {
                        current_state() == GlassActionState::Idle
                            || current_state() == GlassActionState::Error
                    },
                    move || {
                        if dark_tint {
                            let hex = if dark() { "#171717" } else { "#ffffff" };
                            glass_icon_colored(icon_val, 15.0, hex).into_element()
                        } else {
                            glass_icon(icon_val, 15.0).into_element()
                        }
                    },
                )),
        )
}
