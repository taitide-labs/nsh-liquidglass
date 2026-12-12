//! `GlassDropdownMenu` — 100% Liquid Glass action dropdown rendered with WGSL frosted surface.

use nsh_base::{PopoverEvent, button, popover, theme};
use nsh_core::prelude::*;

use crate::icon::{GlassIcon, glass_icon};
use crate::layer::{GlassDynamicState, GlassSurfaceConfig, glass_shader_backdrop};
use crate::physics::{animate_spring, springs};

/// Entry inside [`GlassDropdownMenu`].
#[derive(Debug, Clone, Default, PartialEq, Eq, JsObject)]
pub struct GlassDropdownEntry {
    /// Action identifier emitted on press.
    pub id: SharedString,
    /// Visible menu label.
    pub label: SharedString,
    /// Optional leading icon.
    pub icon: Option<GlassIcon>,
    /// Optional destructive styling.
    pub destructive: bool,
    /// Optional separator rendered before this entry.
    pub separator_before: bool,
}

impl GlassDropdownEntry {
    /// Creates a standard dropdown menu item.
    pub fn new(id: impl Into<SharedString>, label: impl Into<SharedString>) -> Self {
        Self {
            id: id.into(),
            label: label.into(),
            icon: None,
            destructive: false,
            separator_before: false,
        }
    }

    /// Attaches a leading icon.
    #[must_use]
    pub const fn with_icon(mut self, icon: GlassIcon) -> Self {
        self.icon = Some(icon);
        self
    }

    /// Marks this item as destructive.
    #[must_use]
    pub const fn destructive(mut self) -> Self {
        self.destructive = true;
        self
    }

    /// Adds a divider line before this item.
    #[must_use]
    pub const fn with_separator(mut self) -> Self {
        self.separator_before = true;
        self
    }
}

/// Props for [`GlassDropdownMenu`].
#[derive(Clone, PartialEq, Props)]
pub struct GlassDropdownMenuProps {
    /// Trigger pill label.
    #[prop(default = SharedString::from("Options"))]
    pub trigger_label: Prop<SharedString>,
    /// Menu items.
    pub items: Prop<Vec<GlassDropdownEntry>>,
}

/// Events emitted by [`GlassDropdownMenu`].
#[derive(Event)]
pub enum GlassDropdownMenuEvent {
    /// Emitted when a menu entry is activated.
    #[args(id)]
    Select(SharedString),
}

/// Dropdown menu rendered 100% with Liquid Glass WGSL surfaces (never native AppKit menus).
#[component]
pub fn GlassDropdownMenu(
    props: GlassDropdownMenuProps,
    cx: Scope<GlassDropdownMenuEvent>,
) -> impl IntoElement {
    let items = props.items.get_untracked();
    let trigger_label = props.trigger_label;
    let open = signal(false);

    let popup_scale = animated_value(0.94);
    let trigger_cfg = GlassSurfaceConfig::clear_pill();
    let popup_cfg = GlassSurfaceConfig::frosted_card(20.0, 5.0, 0.72);

    let mut rows: Vec<AnyElement> = Vec::with_capacity(items.len() * 2);
    for entry in items {
        if entry.separator_before {
            rows.push(
                view()
                    .h(px(1.0))
                    .my_1()
                    .mx_2()
                    .bg(move || {
                        if dark() {
                            hsla(0.0, 0.0, 1.0, 0.12)
                        } else {
                            hsla(0.0, 0.0, 0.0, 0.08)
                        }
                    })
                    .into_element(),
            );
        }
        let id = entry.id.clone();
        let destructive = entry.destructive;
        let icon = entry.icon;
        rows.push(
            button()
                .w_full()
                .px_3()
                .py_2()
                .rounded_xl()
                .flex_row()
                .items_center()
                .gap_2p5()
                .focus_visible(|s| s.outline(px(2.0)).outline_color(move || theme().ring))
                .hover(|s| {
                    s.bg(move || {
                        if dark() {
                            hsla(0.0, 0.0, 1.0, 0.10)
                        } else {
                            hsla(0.0, 0.0, 0.0, 0.06)
                        }
                    })
                })
                .on_press(move || {
                    open.set(false);
                    cx.emit(GlassDropdownMenuEvent::Select(id.clone()));
                })
                .child(icon.map(|ic| glass_icon(ic, 14.0)))
                .child(
                    text(entry.label)
                        .text_sm()
                        .font_weight(FontWeight::MEDIUM)
                        .text_color(move || {
                            if destructive {
                                theme().destructive
                            } else {
                                theme().foreground
                            }
                        }),
                )
                .into_element(),
        );
    }

    popover()
        .open(move || open.get())
        .on_open_change(move |ev: &PopoverEvent| {
            if let PopoverEvent::OpenChange(next, _) = ev {
                open.set(*next);
                if *next {
                    popup_scale.set(0.92);
                    animate_spring(&popup_scale, 1.0, springs::MORPH_OPEN, None);
                }
            }
        })
        .offset(px(10.0))
        .popup_style(|s| s.rounded(px(20.0)))
        .trigger(
            view()
                .relative()
                .h(px(44.0))
                .rounded_full()
                .child(glass_shader_backdrop(
                    trigger_cfg,
                    GlassDynamicState::default,
                ))
                .child(
                    view()
                        .h_full()
                        .px_5()
                        .flex_row()
                        .items_center()
                        .gap_2()
                        .child(
                            text(move || trigger_label.get())
                                .text_sm()
                                .font_weight(FontWeight::MEDIUM)
                                .text_color(move || theme().foreground),
                        )
                        .child(glass_icon(GlassIcon::ChevronDown, 14.0)),
                ),
        )
        .child(
            view()
                .relative()
                .min_w(px(204.0))
                .rounded(px(20.0))
                .bind_scale(&popup_scale)
                .child(glass_shader_backdrop(popup_cfg, GlassDynamicState::default))
                .child(view().p_1p5().flex_col().gap_0p5().children(rows)),
        )
}
