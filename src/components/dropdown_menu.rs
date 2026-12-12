//! `GlassDropdownMenu` — Liquid Glass action dropdown built on `nsh_base::menu`.

use nsh_base::{menu, menu_item, menu_separator, theme};
use nsh_core::prelude::*;

use crate::icon::{GlassIcon, glass_icon};
use crate::layer::{GlassDynamicState, GlassSurfaceConfig, glass_shader_backdrop};

/// Entry inside [`GlassDropdownMenu`].
#[derive(Debug, Clone, Default, PartialEq, Eq, JsObject)]
pub struct GlassDropdownEntry {
    /// Action identifier emitted on press.
    pub id: SharedString,
    /// Visible menu label.
    pub label: SharedString,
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
            destructive: false,
            separator_before: false,
        }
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
    #[prop(default = SharedString::from("Actions"))]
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

/// Dropdown menu with a clear glass pill trigger and frosted menu sheet.
#[component]
pub fn GlassDropdownMenu(
    props: GlassDropdownMenuProps,
    cx: Scope<GlassDropdownMenuEvent>,
) -> impl IntoElement {
    let items = props.items.get_untracked();
    let trigger_label = props.trigger_label;
    let trigger_cfg = GlassSurfaceConfig::clear_pill();

    let mut m = menu()
        .offset(px(8.0))
        .popup_style(|s| {
            s.p_1p5()
                .min_w(px(192.0))
                .rounded(px(18.0))
                .border_1()
                .border_color(move || theme().border)
                .bg(move || theme().popover)
                .shadow_lg()
        })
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
                        .gap_2()
                        .child(
                            text(move || trigger_label.get())
                                .text_sm()
                                .font_weight(FontWeight::MEDIUM)
                                .text_color(move || theme().foreground),
                        )
                        .child(glass_icon(GlassIcon::ChevronDown, 14.0)),
                ),
        );

    for entry in items {
        if entry.separator_before {
            m = m.child(
                menu_separator()
                    .h(px(1.0))
                    .my_1()
                    .bg(move || theme().border),
            );
        }
        let id = entry.id.clone();
        let destructive = entry.destructive;
        m = m.child(
            menu_item()
                .px_3()
                .py_2()
                .rounded_xl()
                .on_select(move || cx.emit(GlassDropdownMenuEvent::Select(id.clone())))
                .hover(|s| s.bg(move || theme().accent))
                .child(text(entry.label).text_sm().text_color(move || {
                    if destructive {
                        theme().destructive
                    } else {
                        theme().foreground
                    }
                })),
        );
    }

    m
}
