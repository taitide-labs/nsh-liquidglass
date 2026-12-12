//! `GlassToaster` & `GlassToast` — frosted Liquid Glass notification stack with transient gather.

use nsh_base::{button, theme};
use nsh_core::prelude::*;

use crate::icon::{GlassIcon, glass_icon};
use crate::layer::{GlassDynamicState, GlassSurfaceConfig, glass_shader_backdrop};
use crate::shader::gather_shader;

/// Visual intent for a [`GlassToastItem`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Hash, PropEnum)]
#[non_exhaustive]
pub enum GlassToastVariant {
    /// Neutral informational toast.
    #[default]
    Default,
    /// Success confirmation toast.
    Success,
    /// Warning toast.
    Warning,
    /// Error / destructive toast.
    Error,
}

/// Data model for one toast entry in [`GlassToaster`].
#[derive(Debug, Clone, Default, PartialEq, Eq, JsObject)]
pub struct GlassToastItem {
    /// Unique identifier for dismissal.
    pub id: SharedString,
    /// Primary toast title.
    pub title: SharedString,
    /// Optional secondary description.
    pub description: Option<SharedString>,
    /// Visual intent.
    pub variant: GlassToastVariant,
}

impl GlassToastItem {
    /// Creates a default toast notification.
    pub fn new(id: impl Into<SharedString>, title: impl Into<SharedString>) -> Self {
        Self {
            id: id.into(),
            title: title.into(),
            description: None,
            variant: GlassToastVariant::Default,
        }
    }

    /// Attaches description copy.
    pub fn with_description(mut self, description: impl Into<SharedString>) -> Self {
        self.description = Some(description.into());
        self
    }

    /// Sets the toast variant.
    #[must_use]
    pub const fn with_variant(mut self, variant: GlassToastVariant) -> Self {
        self.variant = variant;
        self
    }
}

/// Props for [`GlassToaster`].
#[derive(Clone, PartialEq, Props)]
pub struct GlassToasterProps {
    /// Active toast items (empty renders zero overlay and zero screen effect).
    pub toasts: Prop<Vec<GlassToastItem>>,
    /// Whether the transient gather ripple pulse is currently active (`false` at rest).
    #[prop(default = false)]
    pub gather_pulse: Prop<bool>,
}

/// Events emitted by [`GlassToaster`].
#[derive(Event)]
pub enum GlassToasterEvent {
    /// Emitted when a toast is dismissed by the user.
    #[args(id)]
    Dismiss(SharedString),
}

fn toast_icon(variant: GlassToastVariant) -> GlassIcon {
    match variant {
        GlassToastVariant::Default => GlassIcon::Info,
        GlassToastVariant::Success => GlassIcon::Check,
        GlassToastVariant::Warning | GlassToastVariant::Error => GlassIcon::Warning,
    }
}

/// Frosted Liquid Glass toast stack. Never mounts `screen_effect()` when resting.
#[component]
pub fn GlassToaster(props: GlassToasterProps, cx: Scope<GlassToasterEvent>) -> impl IntoElement {
    let toasts_prop = props.toasts;
    let gather_prop = props.gather_pulse;
    let toast_cfg = GlassSurfaceConfig::frosted_card(20.0, 9.0, 0.80);

    view()
        .relative()
        .flex_col()
        .gap_2()
        .child(when(
            move || gather_prop.get(),
            move || {
                gather_shader()
                    .map(|sh| {
                        screen_effect()
                            .source(sh)
                            .uniform("origin", [180.0_f32, 48.0, 420.0, 0.28])
                            .uniform("params", [0.35_f32, 28.0, 0.45, 2.0])
                            .into_element()
                    })
                    .unwrap_or_else(|| view().into_element())
            },
        ))
        .child(when(
            move || !toasts_prop.with(Vec::is_empty),
            move || {
                let items = toasts_prop.get();
                view()
                    .flex_col()
                    .gap_2()
                    .w(px(340.0))
                    .children(items.into_iter().map(move |toast| {
                        let id = toast.id.clone();
                        let icon = toast_icon(toast.variant);
                        view()
                            .relative()
                            .rounded(px(20.0))
                            .child(glass_shader_backdrop(toast_cfg, GlassDynamicState::default))
                            .child(
                                view()
                                    .px_4()
                                    .py_3()
                                    .flex_row()
                                    .items_center()
                                    .justify_between()
                                    .gap_3()
                                    .child(
                                        view()
                                            .flex_row()
                                            .items_center()
                                            .gap_3()
                                            .flex_1()
                                            .min_w_0()
                                            .child(glass_icon(icon, 16.0))
                                            .child(
                                                view()
                                                    .flex_col()
                                                    .gap_0p5()
                                                    .child(
                                                        text(toast.title)
                                                            .text_sm()
                                                            .font_weight(FontWeight::MEDIUM)
                                                            .text_color(move || theme().foreground),
                                                    )
                                                    .child(toast.description.map(|d| {
                                                        text(d).text_xs().text_color(move || {
                                                            theme().muted_foreground
                                                        })
                                                    })),
                                            ),
                                    )
                                    .child(
                                        button()
                                            .w(px(26.0))
                                            .h(px(26.0))
                                            .items_center()
                                            .justify_center()
                                            .rounded_full()
                                            .accessibility_label("Dismiss toast")
                                            .on_press(move || {
                                                cx.emit(GlassToasterEvent::Dismiss(id.clone()))
                                            })
                                            .child(glass_icon(GlassIcon::Close, 13.0)),
                                    ),
                            )
                    }))
            },
        ))
}
