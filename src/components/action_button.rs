//! `GlassActionButton` — glass pill with an idle right-edge SDF droplet that merges on press.

use nsh_base::{button, theme};
use nsh_core::prelude::*;

use crate::icon::{GlassIcon, glass_icon};
use crate::layer::{GlassDynamicState, GlassSurfaceConfig, glass_shader_backdrop};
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

/// Pill action button with a gooey right-edge SDF droplet that merges into the body on press.
#[component]
pub fn GlassActionButton(
    props: GlassActionButtonProps,
    cx: Scope<GlassActionButtonEvent>,
) -> impl IntoElement {
    let internal_state = signal(GlassActionState::Idle);
    let controlled = props.state;
    let current_state = move || controlled.get().unwrap_or_else(|| internal_state.get());

    let (height, pad_x, font_sz) = action_metrics(props.size.get_untracked());
    let material = props.material.get_untracked();
    let cfg = match material {
        GlassMaterial::Clear => GlassSurfaceConfig::clear_pill(),
        GlassMaterial::Tinted => GlassSurfaceConfig::tinted_pill(0.6),
    };

    let dynamic = move || {
        let st = current_state();
        match st {
            GlassActionState::Idle => GlassDynamicState {
                body_x_override: Some(-height * 0.28),
                drop0: [height * 1.42, 0.0, height * 0.44, 9.0],
                ..GlassDynamicState::default()
            },
            GlassActionState::Pending => GlassDynamicState {
                glow: [0.0, 0.0, height * 1.6, 1.4],
                ..GlassDynamicState::default()
            },
            GlassActionState::Success => GlassDynamicState {
                glow: [0.0, 0.0, height * 2.0, 2.4],
                ..GlassDynamicState::default()
            },
            GlassActionState::Error => GlassDynamicState::default(),
        }
    };

    let label_prop = props.label;
    let pending_prop = props.pending_label;
    let success_prop = props.success_label;
    let error_prop = props.error_label;
    let icon_val = props.icon.get_untracked();

    button()
        .relative()
        .h(px(height))
        .pl(px(pad_x))
        .pr(px(pad_x + height * 0.65))
        .flex_row()
        .items_center()
        .justify_center()
        .gap_3()
        .rounded_full()
        .on_press(move || {
            if controlled.get_untracked().is_none() {
                let next = match internal_state.get_untracked() {
                    GlassActionState::Idle | GlassActionState::Error => GlassActionState::Success,
                    GlassActionState::Pending | GlassActionState::Success => GlassActionState::Idle,
                };
                internal_state.set(next);
            }
            cx.emit(GlassActionButtonEvent::Action);
        })
        .child(glass_shader_backdrop(cfg, dynamic))
        .child(
            text(move || match current_state() {
                GlassActionState::Idle => label_prop.get(),
                GlassActionState::Pending => pending_prop.get(),
                GlassActionState::Success => success_prop.get(),
                GlassActionState::Error => error_prop.get(),
            })
            .text_size(px(font_sz))
            .font_weight(FontWeight::MEDIUM)
            .text_color(move || theme().foreground),
        )
        .child(
            view()
                .w(px(height * 0.55))
                .h(px(height * 0.55))
                .items_center()
                .justify_center()
                .child(when(
                    move || current_state() == GlassActionState::Success,
                    move || glass_icon(GlassIcon::Check, 15.0),
                ))
                .child(when(
                    move || current_state() != GlassActionState::Success,
                    move || glass_icon(icon_val, 15.0),
                )),
        )
}
