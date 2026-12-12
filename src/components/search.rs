//! `GlassSearch` — command search field that buds three unclipped layer droplets when empty
//! and smoothly melts them into the search pill as you type.

use nsh_base::{button, input, theme};
use nsh_core::{element::Composition, prelude::*};

use crate::icon::{GlassIcon, glass_icon};
use crate::layer::{
    GlassAnimatedUniforms, GlassDynamicState, GlassSurfaceConfig, glass_shader_backdrop,
    glass_shader_backdrop_animated,
};
use crate::physics::{animate_spring, springs};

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

/// Search field with a chain of three layer droplets when empty that melt on typing.
#[component]
pub fn GlassSearch(props: GlassSearchProps, cx: Scope<GlassSearchEvent>) -> impl IntoElement {
    let query = signal(String::new());
    let composing = signal(false);
    let items_all = props.items.get_untracked();
    let placeholder = props.placeholder;

    let field_w = 260.0_f32;
    let merge_av = animated_value(0.0);

    let mut field_cfg = GlassSurfaceConfig::frosted_card(999.0, 3.0, 0.56);
    field_cfg.optics = crate::tokens::GlassOptics::Edge;
    field_cfg.refract = 11.0;
    field_cfg.rim = 0.48;
    field_cfg.inner = 0.05;
    field_cfg.overflow = 112.0;

    let results_cfg = GlassSurfaceConfig::frosted_card(20.0, 4.0, 0.72);

    let dynamic = move || {
        let half_w = field_w * 0.5;
        GlassDynamicState {
            drop0: [half_w + 22.0, 0.0, 14.0, 8.0],
            drop1: [half_w + 54.0, 0.0, 12.0, 7.0],
            drop2: [half_w + 82.0, 0.0, 10.0, 6.0],
            ..GlassDynamicState::default()
        }
    };

    let items_for_list = items_all;

    view()
        .flex_col()
        .gap_2()
        .w(px(field_w + 104.0))
        .child(
            view()
                .relative()
                .w(px(field_w))
                .h(px(44.0))
                .rounded_full()
                .child(glass_shader_backdrop_animated(
                    field_cfg,
                    dynamic,
                    GlassAnimatedUniforms {
                        merge: Some(merge_av),
                        ..GlassAnimatedUniforms::default()
                    },
                ))
                .child(
                    view()
                        .w_full()
                        .h_full()
                        .px_4()
                        .flex_row()
                        .items_center()
                        .gap_2()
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
                                .on_composition_change(move |comp: &Composition| {
                                    composing.set(comp.composing);
                                })
                                .on_change(move |text: &str| {
                                    let owned = text.to_owned();
                                    let empty = owned.is_empty();
                                    query.set(owned);
                                    if empty {
                                        animate_spring(&merge_av, 0.0, springs::BUD_OUT, None);
                                    } else {
                                        animate_spring(&merge_av, 1.0, springs::BUD_IN, None);
                                    }
                                }),
                        ),
                ),
        )
        .child(when(
            move || !query.with(String::is_empty) && !composing.get(),
            move || {
                let matched = query.with(|q| filter_search_items(&items_for_list, q));
                view()
                    .relative()
                    .w(px(field_w))
                    .rounded(px(20.0))
                    .child(glass_shader_backdrop(
                        results_cfg,
                        GlassDynamicState::default,
                    ))
                    .child(
                        view()
                            .p_2()
                            .flex_col()
                            .gap_1()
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
                                            .focus_visible(|s| {
                                                s.outline(px(2.0))
                                                    .outline_color(move || theme().ring)
                                            })
                                            .hover(|s| s.bg(move || theme().accent))
                                            .on_press(move || {
                                                query.set(String::new());
                                                animate_spring(
                                                    &merge_av,
                                                    0.0,
                                                    springs::BUD_OUT,
                                                    None,
                                                );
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
                            }),
                    )
            },
        ))
}
