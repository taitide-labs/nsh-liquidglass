//! `GlassCheckbox` — always-clear bezel glass cap over an animated checkbox fill.

use nsh_base::{button, theme};
use nsh_core::prelude::*;

use crate::icon::{GlassIcon, glass_icon_colored};
use crate::layer::{GlassDynamicState, GlassSurfaceConfig, glass_shader_backdrop};
use crate::state::Controllable;
use crate::tokens::{GlassSize, accent_blue};

/// Shape style for [`GlassCheckbox`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Hash, PropEnum)]
#[non_exhaustive]
pub enum GlassCheckboxShape {
    /// Rounded square (`6pt` radius).
    #[default]
    Rounded,
    /// Full circle.
    Circle,
}

/// Props for [`GlassCheckbox`].
#[derive(Clone, PartialEq, Props)]
pub struct GlassCheckboxProps {
    /// Controlled checked state.
    pub checked: Prop<Option<bool>>,
    /// Initial checked state when uncontrolled.
    #[prop(default = false)]
    pub default_checked: Prop<bool>,
    /// Optional label beside the checkbox.
    pub label: Prop<Option<SharedString>>,
    /// Optional description below the label.
    pub description: Prop<Option<SharedString>>,
    /// Box corner shape (`rounded` or `circle`).
    #[prop(default)]
    pub shape: Prop<GlassCheckboxShape>,
    /// Box size (`sm`, `md`, `lg`).
    #[prop(default)]
    pub size: Prop<GlassSize>,
    /// Optional checked fill color (`#3291FF` default).
    pub color: Prop<Option<Hsla>>,
    /// Disables interaction.
    #[prop(default = false)]
    pub disabled: Prop<bool>,
}

/// Events emitted by [`GlassCheckbox`].
#[derive(Event)]
pub enum GlassCheckboxEvent {
    /// Emitted when checked state toggles.
    #[args(checked)]
    CheckedChange(bool),
}

fn checkbox_dim(size: GlassSize) -> (f32, f32) {
    match size {
        GlassSize::Sm => (18.0, 12.0),
        GlassSize::Md => (22.0, 14.0),
        GlassSize::Lg | GlassSize::Xl => (28.0, 18.0),
    }
}

/// Checkbox capped with a clear curved-bezel Liquid Glass lens.
#[component]
pub fn GlassCheckbox(props: GlassCheckboxProps, cx: Scope<GlassCheckboxEvent>) -> impl IntoElement {
    let state = Controllable::new(props.checked, props.default_checked.get_untracked());
    let (box_sz, icon_sz) = checkbox_dim(props.size.get_untracked());
    let shape = props.shape.get_untracked();
    let radius = match shape {
        GlassCheckboxShape::Rounded => 7.0,
        GlassCheckboxShape::Circle => 999.0,
    };
    let active_color = props.color.get_untracked().unwrap_or_else(accent_blue);
    let pressing = signal(false);
    let disabled_prop = props.disabled;
    let label_prop = props.label;
    let desc_prop = props.description;

    let mut cap_cfg = GlassSurfaceConfig::bezel_knob(0.08);
    cap_cfg.radius = radius;
    cap_cfg.bevel = 7.0;
    cap_cfg.refract = 6.0;
    cap_cfg.shadow_soft = 5.0;
    cap_cfg.shadow_offset = 2.0;
    cap_cfg.overflow = 8.0;

    let dynamic = move || GlassDynamicState {
        glow: if pressing.get() {
            [0.0, 0.0, box_sz * 1.5, 1.4]
        } else {
            [0.0; 4]
        },
        ..GlassDynamicState::default()
    };

    let control = button()
        .relative()
        .w(px(box_sz))
        .h(px(box_sz))
        .items_center()
        .justify_center()
        .rounded(px(radius))
        .role(AccessibilityRole::Checkbox)
        .accessibility_label(move || {
            label_prop
                .get()
                .unwrap_or_else(|| SharedString::from("Checkbox"))
        })
        .selected(move || state.get())
        .disabled(move || disabled_prop.get())
        .disabled_style(|s| s.opacity(0.45))
        .border_1()
        .border_color(move || {
            if state.get() {
                active_color
            } else {
                color(theme().border)
            }
        })
        .bg(move || {
            if state.get() {
                active_color
            } else if dark() {
                hsla(0.0, 0.0, 1.0, 0.08)
            } else {
                hsla(0.0, 0.0, 1.0, 0.72)
            }
        })
        .on_press_down(move || pressing.set(true))
        .on_press_up(move || pressing.set(false))
        .on_press(move || {
            pressing.set(false);
            let next = state.set(!state.get_untracked());
            cx.emit(GlassCheckboxEvent::CheckedChange(next));
        })
        .child(glass_shader_backdrop(cap_cfg, dynamic))
        .child(when(
            move || state.get(),
            move || glass_icon_colored(GlassIcon::Check, icon_sz, "#ffffff"),
        ));

    view()
        .flex_row()
        .items_center()
        .gap_3()
        .child(control)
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
