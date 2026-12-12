//! `GlassButton` — clear refracting or tinted glass pill button with native 120fps springs,
//! out-of-phase hover liquid wobble, rubber-band pull drag, and luminous press glow.

use nsh_base::{button, theme};
use nsh_core::{
    TransformKind,
    animation::{Extrapolate, Output},
    element::{Interpolation, IntoProp, PanEvent},
    prelude::*,
};

use crate::icon::{GlassIcon, glass_icon};
use crate::layer::{
    GlassAnimatedUniforms, GlassDynamicState, GlassSurfaceConfig, glass_shader_backdrop_animated,
};
use crate::physics::{animate_spring, springs};
use crate::tokens::{GlassMaterial, GlassSize, GlassTempo, current_palette};

/// Props for [`GlassButton`].
#[derive(Clone, PartialEq, Props)]
pub struct GlassButtonProps {
    /// Button text label.
    pub label: Prop<SharedString>,
    /// Optical material (`clear` or `tinted`).
    #[prop(default)]
    pub material: Prop<GlassMaterial>,
    /// Control height scale (`sm`, `md`, `lg`, `xl`).
    #[prop(default)]
    pub size: Prop<GlassSize>,
    /// Optional leading or trailing icon.
    pub icon: Prop<Option<GlassIcon>>,
    /// Place icon after the label when `true`.
    #[prop(default = false)]
    pub icon_end: Prop<bool>,
    /// Tint opacity for `tinted` material (`0.0..=1.0`).
    #[prop(default = 0.6)]
    pub tint: Prop<f32>,
    /// Disables pointer and keyboard activation.
    #[prop(default = false)]
    pub disabled: Prop<bool>,
    /// Spring tempo preset (`default` or `quick`).
    #[prop(default)]
    pub tempo: Prop<GlassTempo>,
    /// Optional additional children rendered inside the button.
    pub children: Prop<Children>,
}

/// Events emitted by [`GlassButton`].
#[derive(Event)]
pub enum GlassButtonEvent {
    /// Emitted when the button is activated via pointer or keyboard.
    Press,
}

fn button_metrics(size: GlassSize) -> (f32, f32, f32, f32) {
    match size {
        GlassSize::Sm => (32.0, 14.0, 13.0, 14.0),
        GlassSize::Md => (40.0, 18.0, 14.0, 15.0),
        GlassSize::Lg => (48.0, 22.0, 15.0, 17.0),
        GlassSize::Xl => (64.0, 30.0, 17.0, 20.0),
    }
}

/// A pill button made of optical Liquid Glass with native GPU spring physics and rubber-band pull.
#[component]
pub fn GlassButton(props: GlassButtonProps, cx: Scope<GlassButtonEvent>) -> impl IntoElement {
    let material = props.material.get_untracked();
    let size = props.size.get_untracked();
    let tint = props.tint.get_untracked();
    let (height, pad_x, font_sz, icon_sz) = button_metrics(size);

    let pressed = signal(false);
    let hovered = signal(false);

    let scale_x = animated_value(1.0);
    let scale_y = animated_value(1.0);
    let pull_x = animated_value(0.0);
    let pull_y = animated_value(0.0);
    let glow_av = animated_value(0.0);

    let rubber_x = pull_x.interpolate_with(
        &[-140.0, -40.0, 0.0, 40.0, 140.0],
        Output::Numbers(vec![-13.0, -6.5, 0.0, 6.5, 13.0]),
        Interpolation::extrapolate(Extrapolate::Clamp),
    );
    let rubber_y = pull_y.interpolate_with(
        &[-140.0, -40.0, 0.0, 40.0, 140.0],
        Output::Numbers(vec![-10.0, -5.0, 0.0, 5.0, 10.0]),
        Interpolation::extrapolate(Extrapolate::Clamp),
    );

    let cfg = match material {
        GlassMaterial::Clear => GlassSurfaceConfig::clear_pill(),
        GlassMaterial::Tinted => GlassSurfaceConfig::tinted_pill(tint),
    };

    let dynamic = move || {
        let pal = current_palette();
        let is_pressed = pressed.get();
        let is_hovered = hovered.get();
        GlassDynamicState {
            glow: [0.0, 0.0, height * 1.65, 0.0],
            pointer: if is_pressed {
                [0.0, 0.0, height * 1.15, pal.pointer_light]
            } else {
                [0.0; 4]
            },
            light_aim: if is_hovered {
                [0.72, -0.68, 0.65]
            } else {
                [0.85, -0.52, 0.0]
            },
            ..GlassDynamicState::default()
        }
    };

    let label_prop = props.label;
    let icon_prop = props.icon;
    let icon_end = props.icon_end.get_untracked();
    let disabled_prop = props.disabled;

    view()
        .relative()
        .bind_translate_x(&rubber_x)
        .bind_translate_y(&rubber_y)
        .bind_transform(TransformKind::ScaleX, &scale_x)
        .bind_transform(TransformKind::ScaleY, &scale_y)
        .pan_values(Some(&pull_x), Some(&pull_y))
        .pan_enabled(move || !disabled_prop.get())
        .on_mouse_enter(move |_: &MouseEvent| {
            hovered.set(true);
            if !pressed.get_untracked() {
                animate_spring(&scale_x, 1.045, springs::HOVER_X, None);
                animate_spring(&scale_y, 1.032, springs::HOVER_Y, None);
            }
        })
        .on_mouse_leave(move |_: &MouseEvent| {
            hovered.set(false);
            if !pressed.get_untracked() {
                animate_spring(&scale_x, 1.0, springs::HOVER_X, None);
                animate_spring(&scale_y, 1.0, springs::HOVER_Y, None);
            }
        })
        .on_pan_start(move |_: &PanEvent| {
            pressed.set(true);
            animate_spring(&scale_x, 1.09, springs::PRESS, None);
            animate_spring(&scale_y, 0.96, springs::PRESS, None);
            animate_spring(&glow_av, 1.5, springs::PRESS, None);
        })
        .on_pan_end(move |ev: &PanEvent| {
            pressed.set(false);
            animate_spring(&pull_x, 0.0, springs::PRESS, Some(ev.velocity_x * 0.15));
            animate_spring(&pull_y, 0.0, springs::PRESS, Some(ev.velocity_y * 0.15));
            animate_spring(&scale_x, 1.0, springs::PRESS, None);
            animate_spring(&scale_y, 1.0, springs::PRESS, None);
            animate_spring(&glow_av, 0.0, springs::PRESS, None);
        })
        .child(
            button()
                .relative()
                .h(px(height))
                .rounded_full()
                .disabled(move || disabled_prop.get())
                .disabled_style(|s| s.opacity(0.48))
                .focus_visible(|s| {
                    s.outline(px(2.0))
                        .outline_offset(px(2.0))
                        .outline_color(move || theme().ring)
                })
                .on_press_down(move || {
                    pressed.set(true);
                    animate_spring(&scale_x, 1.085, springs::PRESS, None);
                    animate_spring(&scale_y, 1.075, springs::PRESS, None);
                    animate_spring(&glow_av, 1.75, springs::PRESS, None);
                })
                .on_press_up(move || {
                    pressed.set(false);
                    let target = if hovered.get_untracked() { 1.04 } else { 1.0 };
                    animate_spring(&scale_x, target, springs::PRESS, None);
                    animate_spring(&scale_y, target, springs::PRESS, None);
                    animate_spring(&glow_av, 0.0, springs::PRESS, None);
                })
                .on_press(move || {
                    pressed.set(false);
                    animate_spring(&glow_av, 0.0, springs::PRESS, None);
                    cx.emit(GlassButtonEvent::Press);
                })
                .child(glass_shader_backdrop_animated(
                    cfg,
                    dynamic,
                    GlassAnimatedUniforms {
                        glow: Some(glow_av),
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
                        .child(when(
                            move || !icon_end && icon_prop.get().is_some(),
                            move || {
                                icon_prop
                                    .get()
                                    .map(|ic| glass_icon(ic, icon_sz).into_element())
                                    .unwrap_or_else(|| view().into_element())
                            },
                        ))
                        .child(
                            text(move || label_prop.get())
                                .text_size(px(font_sz))
                                .font_weight(FontWeight::MEDIUM)
                                .text_color(move || theme().foreground),
                        )
                        .child(when(
                            move || icon_end && icon_prop.get().is_some(),
                            move || {
                                icon_prop
                                    .get()
                                    .map(|ic| glass_icon(ic, icon_sz).into_element())
                                    .unwrap_or_else(|| view().into_element())
                            },
                        ))
                        .child(props.children),
                ),
        )
}

impl GlassButtonElement {
    /// Selects crystal-clear refracting glass material.
    pub fn clear(self) -> Self {
        self.material(GlassMaterial::Clear)
    }

    /// Selects tinted translucent glass material.
    pub fn tinted(self) -> Self {
        self.material(GlassMaterial::Tinted)
    }

    /// Selects small (`32pt`) button height.
    pub fn sm(self) -> Self {
        self.size(GlassSize::Sm)
    }

    /// Selects large (`48pt`) button height.
    pub fn lg(self) -> Self {
        self.size(GlassSize::Lg)
    }

    /// Selects hero (`64pt`) button height.
    pub fn xl(self) -> Self {
        self.size(GlassSize::Xl)
    }
}

/// Creates a [`GlassButtonElement`] with the given label.
pub fn glass_button_with<M>(label: impl IntoProp<SharedString, M>) -> GlassButtonElement {
    glass_button().label(label)
}
