//! `GlassDialog` — Apple HIG heavily frosted Liquid Glass modal alert/dialog.

use nsh_base::{button, dialog, theme};
use nsh_core::prelude::*;

use crate::layer::{GlassDynamicState, GlassSurfaceConfig, glass_shader_backdrop};
use crate::state::Controllable;

/// Props for [`GlassDialog`].
#[derive(Clone, PartialEq, Props)]
pub struct GlassDialogProps {
    /// Controlled open state.
    pub open: Prop<Option<bool>>,
    /// Initial open state when uncontrolled.
    #[prop(default = false)]
    pub default_open: Prop<bool>,
    /// Dialog headline.
    pub title: Prop<SharedString>,
    /// Supporting description text.
    pub description: Prop<Option<SharedString>>,
    /// Primary confirmation button label.
    #[prop(default = SharedString::from("Confirm"))]
    pub confirm_label: Prop<SharedString>,
    /// Secondary cancel button label.
    #[prop(default = SharedString::from("Cancel"))]
    pub cancel_label: Prop<SharedString>,
    /// Style primary button as destructive.
    #[prop(default = false)]
    pub destructive: Prop<bool>,
    /// Optional custom body content rendered between description and actions.
    pub children: Prop<Children>,
}

/// Events emitted by [`GlassDialog`].
#[derive(Event)]
pub enum GlassDialogEvent {
    /// Emitted when open state changes.
    #[args(open)]
    OpenChange(bool),
    /// Emitted when the primary action is confirmed.
    Confirm,
}

/// Heavily frosted Apple-HIG style Liquid Glass modal dialog.
#[component]
pub fn GlassDialog(props: GlassDialogProps, cx: Scope<GlassDialogEvent>) -> impl IntoElement {
    let open = Controllable::new(props.open, props.default_open.get_untracked());
    let title = props.title;
    let desc = props.description;
    let confirm_label = props.confirm_label;
    let cancel_label = props.cancel_label;
    let destructive = props.destructive.get_untracked();

    let mut cfg = GlassSurfaceConfig::frosted_card(28.0, 10.25, 0.72);
    cfg.shadow_soft = 24.0;
    cfg.shadow_offset = 10.0;
    cfg.overflow = 26.0;

    let close = move || {
        let applied = open.set(false);
        cx.emit(GlassDialogEvent::OpenChange(applied));
    };

    when(
        move || open.get(),
        move || {
            dialog().label(move || title.get()).on_close(close).child(
                view()
                    .flex_1()
                    .items_center()
                    .justify_center()
                    .bg(hsla(0.0, 0.0, 0.0, 0.30))
                    .child(
                        view()
                            .relative()
                            .w(px(340.0))
                            .rounded(px(28.0))
                            .child(glass_shader_backdrop(cfg, GlassDynamicState::default))
                            .child(
                                view()
                                    .p_6()
                                    .flex_col()
                                    .gap_3()
                                    .child(
                                        text(move || title.get())
                                            .text_lg()
                                            .font_weight(FontWeight::SEMIBOLD)
                                            .text_color(move || theme().foreground),
                                    )
                                    .child(when(
                                        move || desc.get().is_some(),
                                        move || {
                                            text(move || desc.get().unwrap_or_default())
                                                .text_sm()
                                                .text_color(move || theme().muted_foreground)
                                        },
                                    ))
                                    .child(props.children)
                                    .child(
                                        view()
                                            .flex_row()
                                            .items_center()
                                            .justify_end()
                                            .gap_2()
                                            .pt_2()
                                            .child(
                                                button()
                                                    .h(px(38.0))
                                                    .px_4()
                                                    .items_center()
                                                    .justify_center()
                                                    .rounded_full()
                                                    .bg(move || theme().secondary)
                                                    .on_press(close)
                                                    .child(
                                                        text(move || cancel_label.get())
                                                            .text_sm()
                                                            .font_weight(FontWeight::MEDIUM)
                                                            .text_color(move || theme().foreground),
                                                    ),
                                            )
                                            .child(
                                                button()
                                                    .h(px(38.0))
                                                    .px_4()
                                                    .items_center()
                                                    .justify_center()
                                                    .rounded_full()
                                                    .bg(move || {
                                                        if destructive {
                                                            theme().destructive
                                                        } else {
                                                            theme().primary
                                                        }
                                                    })
                                                    .on_press(move || {
                                                        cx.emit(GlassDialogEvent::Confirm);
                                                        close();
                                                    })
                                                    .child(
                                                        text(move || confirm_label.get())
                                                            .text_sm()
                                                            .font_weight(FontWeight::MEDIUM)
                                                            .text_color(move || {
                                                                theme().primary_foreground
                                                            }),
                                                    ),
                                            ),
                                    ),
                            ),
                    ),
            )
        },
    )
}
