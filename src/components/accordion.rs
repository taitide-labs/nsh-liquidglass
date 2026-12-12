//! `GlassAccordion` — expanding frosted Liquid Glass pills or parted tiles.

use nsh_base::{button, theme};
use nsh_core::prelude::*;

use crate::icon::{GlassIcon, glass_icon};
use crate::layer::{GlassDynamicState, GlassSurfaceConfig, glass_shader_backdrop};

/// Visual layout variant for [`GlassAccordion`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Hash, PropEnum)]
#[non_exhaustive]
pub enum GlassAccordionVariant {
    /// Separate rounded pills that expand into frosted cards.
    #[default]
    Pills,
    /// Stacked tile block that parts apart around the open section.
    Tiles,
}

/// Single collapsible entry in [`GlassAccordion`].
#[derive(Debug, Clone, Default, PartialEq, Eq, JsObject)]
pub struct GlassAccordionItemData {
    /// Unique item value.
    pub value: SharedString,
    /// Trigger headline.
    pub title: SharedString,
    /// Collapsible body copy.
    pub content: SharedString,
}

impl GlassAccordionItemData {
    /// Creates an accordion entry.
    pub fn new(
        value: impl Into<SharedString>,
        title: impl Into<SharedString>,
        content: impl Into<SharedString>,
    ) -> Self {
        Self {
            value: value.into(),
            title: title.into(),
            content: content.into(),
        }
    }
}

/// Props for [`GlassAccordion`].
#[derive(Clone, PartialEq, Props)]
pub struct GlassAccordionProps {
    /// Accordion entries.
    pub items: Prop<Vec<GlassAccordionItemData>>,
    /// Visual variant (`pills` or `tiles`).
    #[prop(default)]
    pub variant: Prop<GlassAccordionVariant>,
    /// Initially expanded item value.
    pub default_value: Prop<Option<SharedString>>,
}

/// Events emitted by [`GlassAccordion`].
#[derive(Event)]
pub enum GlassAccordionEvent {
    /// Emitted when the active expanded item changes.
    #[args(value)]
    ValueChange(Option<SharedString>),
}

/// Frosted Liquid Glass accordion supporting `pills` and `tiles` styles.
#[component]
pub fn GlassAccordion(
    props: GlassAccordionProps,
    cx: Scope<GlassAccordionEvent>,
) -> impl IntoElement {
    let items = props.items.get_untracked();
    let variant = props.variant.get_untracked();
    let open_item = signal(props.default_value.get_untracked());

    let radius = match variant {
        GlassAccordionVariant::Pills => 22.0,
        GlassAccordionVariant::Tiles => 16.0,
    };
    let gap_pt = match variant {
        GlassAccordionVariant::Pills => 10.0,
        GlassAccordionVariant::Tiles => 4.0,
    };

    let card_cfg = GlassSurfaceConfig::frosted_card(radius, 8.0, 0.78);

    view()
        .flex_col()
        .w(px(360.0))
        .gap(px(gap_pt))
        .children(items.into_iter().map(move |item| {
            let val = item.value.clone();
            let val_click = item.value.clone();
            let val_icon = item.value.clone();
            let content = item.content.clone();

            view()
                .relative()
                .rounded(px(radius))
                .child(glass_shader_backdrop(card_cfg, GlassDynamicState::default))
                .child(
                    view()
                        .flex_col()
                        .child(
                            button()
                                .w_full()
                                .px_4()
                                .py_3()
                                .flex_row()
                                .items_center()
                                .justify_between()
                                .on_press(move || {
                                    let current = open_item.get_untracked();
                                    let next = if current.as_ref() == Some(&val_click) {
                                        None
                                    } else {
                                        Some(val_click.clone())
                                    };
                                    open_item.set(next.clone());
                                    cx.emit(GlassAccordionEvent::ValueChange(next));
                                })
                                .child(
                                    text(item.title)
                                        .text_sm()
                                        .font_weight(FontWeight::MEDIUM)
                                        .text_color(move || theme().foreground),
                                )
                                .child(when(
                                    move || open_item.get().as_ref() == Some(&val_icon),
                                    move || glass_icon(GlassIcon::ChevronDown, 15.0),
                                ))
                                .child(when(
                                    move || open_item.get().as_ref() != Some(&val),
                                    move || glass_icon(GlassIcon::ChevronRight, 15.0),
                                )),
                        )
                        .child(when(
                            move || open_item.get().as_ref() == Some(&item.value),
                            move || {
                                view().px_4().pb_4().child(
                                    text(content.clone())
                                        .text_sm()
                                        .text_color(move || theme().muted_foreground),
                                )
                            },
                        )),
                )
        }))
}
