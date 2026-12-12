//! `GlassMenu` — iOS 26 style growing Liquid Glass context/action menu with shortcuts.

use nsh_base::{menu, menu_item, menu_separator, theme};
use nsh_core::prelude::*;

use crate::icon::{GlassIcon, glass_icon};
use crate::layer::{GlassDynamicState, GlassSurfaceConfig, glass_shader_backdrop};

/// Item definition for [`GlassMenu`].
#[derive(Debug, Clone, Default, PartialEq, Eq, JsObject)]
pub struct GlassMenuItemData {
    /// Action identifier emitted on press.
    pub id: SharedString,
    /// Visible label.
    pub label: SharedString,
    /// Optional keyboard shortcut hint (e.g. `"⌘C"`).
    pub shortcut: Option<SharedString>,
    /// Optional leading icon.
    pub icon: Option<GlassIcon>,
    /// Destructive tinting.
    pub destructive: bool,
    /// Divider rendered before this item.
    pub separator_before: bool,
}

impl GlassMenuItemData {
    /// Creates a standard menu item.
    pub fn new(id: impl Into<SharedString>, label: impl Into<SharedString>) -> Self {
        Self {
            id: id.into(),
            label: label.into(),
            shortcut: None,
            icon: None,
            destructive: false,
            separator_before: false,
        }
    }

    /// Attaches a shortcut label.
    pub fn with_shortcut(mut self, shortcut: impl Into<SharedString>) -> Self {
        self.shortcut = Some(shortcut.into());
        self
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

    /// Adds a separator before this item.
    #[must_use]
    pub const fn with_separator(mut self) -> Self {
        self.separator_before = true;
        self
    }
}

/// Props for [`GlassMenu`].
#[derive(Clone, PartialEq, Props)]
pub struct GlassMenuProps {
    /// Trigger pill label.
    #[prop(default = SharedString::from("Menu"))]
    pub trigger_label: Prop<SharedString>,
    /// Menu items.
    pub items: Prop<Vec<GlassMenuItemData>>,
}

/// Events emitted by [`GlassMenu`].
#[derive(Event)]
pub enum GlassMenuEvent {
    /// Emitted when a menu item is chosen.
    #[args(id)]
    Select(SharedString),
}

/// Action menu with frosted glass surface, leading icons, and shortcut hints.
#[component]
pub fn GlassMenu(props: GlassMenuProps, cx: Scope<GlassMenuEvent>) -> impl IntoElement {
    let items = props.items.get_untracked();
    let trigger_label = props.trigger_label;
    let trigger_cfg = GlassSurfaceConfig::clear_pill();

    let mut m = menu()
        .offset(px(8.0))
        .popup_style(|s| {
            s.p_1p5()
                .min_w(px(220.0))
                .rounded(px(20.0))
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
                        .child(glass_icon(GlassIcon::Menu, 15.0))
                        .child(
                            text(move || trigger_label.get())
                                .text_sm()
                                .font_weight(FontWeight::MEDIUM)
                                .text_color(move || theme().foreground),
                        ),
                ),
        );

    for item in items {
        if item.separator_before {
            m = m.child(
                menu_separator()
                    .h(px(1.0))
                    .my_1()
                    .bg(move || theme().border),
            );
        }
        let id = item.id.clone();
        let destructive = item.destructive;
        let icon = item.icon;
        let shortcut = item.shortcut;
        m = m.child(
            menu_item()
                .px_3()
                .py_2()
                .rounded_xl()
                .flex_row()
                .items_center()
                .justify_between()
                .gap_4()
                .on_select(move || cx.emit(GlassMenuEvent::Select(id.clone())))
                .hover(|s| s.bg(move || theme().accent))
                .child(
                    view()
                        .flex_row()
                        .items_center()
                        .gap_2()
                        .child(icon.map(|ic| glass_icon(ic, 14.0)))
                        .child(text(item.label).text_sm().text_color(move || {
                            if destructive {
                                theme().destructive
                            } else {
                                theme().foreground
                            }
                        })),
                )
                .child(shortcut.map(|sc| {
                    text(sc)
                        .text_xs()
                        .text_color(move || theme().muted_foreground)
                })),
        );
    }

    m
}
