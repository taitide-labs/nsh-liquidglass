//! `GlassSearch` — command search field that buds layer droplets when empty and expands results.

use nsh_base::{button, input, theme};
use nsh_core::prelude::*;

use crate::icon::{GlassIcon, glass_icon};
use crate::layer::{GlassDynamicState, GlassSurfaceConfig, glass_shader_backdrop};

/// Searchable command item for [`GlassSearch`].
#[derive(Debug, Clone, Default, PartialEq, Eq, JsObject)]
pub struct GlassSearchItem {
    /// Unique identifier emitted on selection.
    pub id: SharedString,
    /// Display title.
    pub title: SharedString,
    /// Category / layer name.
    pub category: SharedString,
}

impl GlassSearchItem {
    /// Creates a search item.
    pub fn new(
        id: impl Into<SharedString>,
        title: impl Into<SharedString>,
        category: impl Into<SharedString>,
    ) -> Self {
        Self {
            id: id.into(),
            title: title.into(),
            category: category.into(),
        }
    }
}

/// Props for [`GlassSearch`].
#[derive(Clone, PartialEq, Props)]
pub struct GlassSearchProps {
    /// Searchable items.
    pub items: Prop<Vec<GlassSearchItem>>,
    /// Input placeholder text.
    #[prop(default = SharedString::from("Search components..."))]
    pub placeholder: Prop<SharedString>,
}

/// Events emitted by [`GlassSearch`].
#[derive(Event)]
pub enum GlassSearchEvent {
    /// Emitted when a matching search result is chosen.
    #[args(id)]
    Select(SharedString),
}

/// Filters search items case-insensitively by `query`.
#[must_use]
pub fn filter_search_items(items: &[GlassSearchItem], query: &str) -> Vec<GlassSearchItem> {
    let needle = query.trim().to_lowercase();
    if needle.is_empty() {
        return Vec::new();
    }
    items
        .iter()
        .filter(|it| {
            it.title.to_lowercase().contains(&needle)
                || it.category.to_lowercase().contains(&needle)
        })
        .cloned()
        .collect()
}

/// Search field with a chain of layer droplets when empty and frosted results list when typing.
#[component]
pub fn GlassSearch(props: GlassSearchProps, cx: Scope<GlassSearchEvent>) -> impl IntoElement {
    let query = signal(String::new());
    let items_all = props.items.get_untracked();
    let placeholder = props.placeholder;

    let mut field_cfg = GlassSurfaceConfig::frosted_card(999.0, 3.5, 0.74);
    field_cfg.optics = crate::tokens::GlassOptics::Edge;
    field_cfg.refract = 11.0;

    let results_cfg = GlassSurfaceConfig::frosted_card(20.0, 5.0, 0.84);

    let dynamic = move || {
        if query.with(String::is_empty) {
            GlassDynamicState {
                drop0: [152.0, 0.0, 16.0, 8.0],
                drop1: [188.0, 0.0, 14.0, 7.0],
                drop2: [220.0, 0.0, 12.0, 6.0],
                ..GlassDynamicState::default()
            }
        } else {
            GlassDynamicState::default()
        }
    };

    let items_for_list = items_all;

    view()
        .flex_col()
        .gap_2()
        .w(px(320.0))
        .child(
            view()
                .relative()
                .h(px(44.0))
                .px_4()
                .flex_row()
                .items_center()
                .gap_2()
                .rounded_full()
                .child(glass_shader_backdrop(field_cfg, dynamic))
                .child(glass_icon(GlassIcon::Search, 15.0))
                .child(
                    input()
                        .flex_1()
                        .min_w_0()
                        .h(px(38.0))
                        .text_sm()
                        .text_color(move || theme().foreground)
                        .placeholder(move || placeholder.get().to_string())
                        .placeholder_color(|| color(theme().muted_foreground))
                        .caret_color(|| color(theme().primary))
                        .value(move || query.get())
                        .on_change(move |text: &str| query.set(text.to_owned())),
                ),
        )
        .child(when(
            move || !query.with(String::is_empty),
            move || {
                let matched = query.with(|q| filter_search_items(&items_for_list, q));
                view()
                    .relative()
                    .p_2()
                    .rounded(px(20.0))
                    .flex_col()
                    .gap_1()
                    .child(glass_shader_backdrop(
                        results_cfg,
                        GlassDynamicState::default,
                    ))
                    .child(if matched.is_empty() {
                        text("No matches")
                            .text_xs()
                            .px_3()
                            .py_2()
                            .text_color(move || theme().muted_foreground)
                            .into_element()
                    } else {
                        view()
                            .flex_col()
                            .gap_0p5()
                            .children(matched.into_iter().map(move |item| {
                                let id = item.id.clone();
                                button()
                                    .px_3()
                                    .py_2()
                                    .flex_row()
                                    .items_center()
                                    .justify_between()
                                    .rounded_lg()
                                    .hover(|s| s.bg(move || theme().accent))
                                    .on_press(move || {
                                        query.set(String::new());
                                        cx.emit(GlassSearchEvent::Select(id.clone()));
                                    })
                                    .child(
                                        text(item.title)
                                            .text_sm()
                                            .text_color(move || theme().foreground),
                                    )
                                    .child(
                                        text(item.category)
                                            .text_xs()
                                            .text_color(move || theme().muted_foreground),
                                    )
                            }))
                            .into_element()
                    })
            },
        ))
}
