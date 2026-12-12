//! `GlassPopover` — anchored frosted Liquid Glass popover built on `nsh_base::popover`.

use nsh_base::{PopoverEvent, popover, theme};
use nsh_core::prelude::*;

use crate::layer::{GlassDynamicState, GlassSurfaceConfig, glass_shader_backdrop};
use crate::state::Controllable;

/// Props for [`GlassPopover`].
#[derive(Clone, PartialEq, Props)]
pub struct GlassPopoverProps {
    /// Trigger pill label.
    #[prop(default = SharedString::from("Open popover"))]
    pub trigger_label: Prop<SharedString>,
    /// Popover header title.
    pub title: Prop<Option<SharedString>>,
    /// Popover descriptive copy.
    pub description: Prop<Option<SharedString>>,
    /// Controlled open state.
    pub open: Prop<Option<bool>>,
    /// Initial open state when uncontrolled.
    #[prop(default = false)]
    pub default_open: Prop<bool>,
    /// Body content inside the popover.
    pub children: Prop<Children>,
}

/// Events emitted by [`GlassPopover`].
#[derive(Event)]
pub enum GlassPopoverEvent {
    /// Emitted when the popover opens or closes.
    #[args(open)]
    OpenChange(bool),
}

/// Anchored frosted glass popover card that unfolds from its glass pill trigger.
#[component]
pub fn GlassPopover(props: GlassPopoverProps, cx: Scope<GlassPopoverEvent>) -> impl IntoElement {
    let open = Controllable::new(props.open, props.default_open.get_untracked());
    let trigger_label = props.trigger_label;
    let title_prop = props.title;
    let desc_prop = props.description;

    let trigger_cfg = GlassSurfaceConfig::clear_pill();
    let card_cfg = GlassSurfaceConfig::frosted_card(20.0, 6.0, 0.86);

    popover()
        .open(move || open.get())
        .offset(px(10.0))
        .on_open_change(move |ev: &PopoverEvent| {
            if let PopoverEvent::OpenChange(next, _) = ev {
                let applied = open.set(*next);
                cx.emit(GlassPopoverEvent::OpenChange(applied));
            }
        })
        .popup_style(|s| s.rounded(px(20.0)))
        .trigger(
            view()
                .relative()
                .h(px(40.0))
                .rounded_full()
                .child(glass_shader_backdrop(
                    trigger_cfg,
                    GlassDynamicState::default,
                ))
                .child(
                    view()
                        .h_full()
                        .px_4()
                        .flex_row()
                        .items_center()
                        .justify_center()
                        .child(
                            text(move || trigger_label.get())
                                .text_sm()
                                .font_weight(FontWeight::MEDIUM)
                                .text_color(move || theme().foreground),
                        ),
                ),
        )
        .child(
            view()
                .relative()
                .w(px(280.0))
                .rounded(px(20.0))
                .child(glass_shader_backdrop(card_cfg, GlassDynamicState::default))
                .child(
                    view()
                        .p_4()
                        .flex_col()
                        .gap_2()
                        .child(when(
                            move || title_prop.get().is_some(),
                            move || {
                                text(move || title_prop.get().unwrap_or_default())
                                    .text_sm()
                                    .font_weight(FontWeight::SEMIBOLD)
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
                        .child(props.children),
                ),
        )
}
