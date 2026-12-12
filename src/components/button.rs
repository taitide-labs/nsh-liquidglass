//! `GlassButton` — clear refracting or tinted glass pill button with press glow & pointer light.

use nsh_base::{button, theme};
use nsh_core::element::IntoProp;
use nsh_core::prelude::*;

use crate::icon::{GlassIcon, glass_icon};
use crate::layer::{GlassDynamicState, GlassSurfaceConfig, glass_shader_backdrop};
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

/// A pill button made of optical Liquid Glass.
#[component]
pub fn GlassButton(props: GlassButtonProps, cx: Scope<GlassButtonEvent>) -> impl IntoElement {
    let material = props.material.get_untracked();
    let size = props.size.get_untracked();
    let tint = props.tint.get_untracked();
    let (height, pad_x, font_sz, icon_sz) = button_metrics(size);

    let pressed = signal(false);
    let hovered = signal(false);

    let cfg = match material {
        GlassMaterial::Clear => GlassSurfaceConfig::clear_pill(),
        GlassMaterial::Tinted => GlassSurfaceConfig::tinted_pill(tint),
    };

    let dynamic = move || {
        let pal = current_palette();
        let is_pressed = pressed.get();
        let is_hovered = hovered.get();
        GlassDynamicState {
            glow: if is_pressed {
                [0.0, 0.0, height * 1.65, 1.85]
            } else {
                [0.0; 4]
            },
            pointer: if is_pressed {
                [0.0, 0.0, height * 1.1, pal.pointer_light]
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

    button()
        .relative()
        .h(px(height))
        .px(px(pad_x))
        .flex_row()
        .items_center()
        .justify_center()
        .gap_2()
        .rounded_full()
        .disabled(move || disabled_prop.get())
        .disabled_style(|s| s.opacity(0.48))
        .focus_visible(|s| s.outline(px(2.0)).outline_color(move || theme().ring))
        .hover(|s| s.opacity(0.98))
        .on_press_down(move || {
            hovered.set(true);
            pressed.set(true);
        })
        .on_press_up(move || {
            pressed.set(false);
            hovered.set(false);
        })
        .on_press(move || {
            pressed.set(false);
            cx.emit(GlassButtonEvent::Press);
        })
        .child(glass_shader_backdrop(cfg, dynamic))
        .child(
            view()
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
