//! `GlassSelect` — Liquid Glass select built on `nsh_base::select` with frosted popup.

use nsh_base::{SelectEntry, SelectItem, select, theme};
use nsh_core::prelude::*;

use crate::icon::{GlassIcon, glass_icon};
use crate::layer::{GlassDynamicState, GlassSurfaceConfig, glass_shader_backdrop};
use crate::state::Controllable;

/// Option entry for [`GlassSelect`].
#[derive(Debug, Clone, Default, PartialEq, Eq, JsObject)]
pub struct GlassSelectOption {
    /// Option value emitted on selection.
    pub value: SharedString,
    /// Visible option label.
    pub label: SharedString,
    /// Whether this option is disabled.
    pub disabled: bool,
}

impl GlassSelectOption {
    /// Creates an enabled select option.
    pub fn new(value: impl Into<SharedString>, label: impl Into<SharedString>) -> Self {
        Self {
            value: value.into(),
            label: label.into(),
            disabled: false,
        }
    }
}

/// Props for [`GlassSelect`].
#[derive(Clone, PartialEq, Props)]
pub struct GlassSelectProps {
    /// Available options.
    pub options: Prop<Vec<GlassSelectOption>>,
    /// Controlled selected value.
    pub value: Prop<Option<SharedString>>,
    /// Initial selected value when uncontrolled.
    pub default_value: Prop<Option<SharedString>>,
    /// Placeholder text when nothing is selected.
    #[prop(default = SharedString::from("Select option"))]
    pub placeholder: Prop<SharedString>,
    /// Accessibility label for the trigger.
    #[prop(default = SharedString::from("Select"))]
    pub label: Prop<SharedString>,
    /// Disables selection.
    #[prop(default = false)]
    pub disabled: Prop<bool>,
}

/// Events emitted by [`GlassSelect`].
#[derive(Event)]
pub enum GlassSelectEvent {
    /// Emitted when the selected value changes.
    #[args(value)]
    ValueChange(SharedString),
}

/// Select control with a clear Liquid Glass trigger and frosted popup list.
#[component]
pub fn GlassSelect(props: GlassSelectProps, cx: Scope<GlassSelectEvent>) -> impl IntoElement {
    let opts = props.options.get_untracked();
    let default_val = props.default_value.get_untracked().unwrap_or_default();
    let selected = Controllable::new(props.value, default_val);
    let placeholder = props.placeholder;
    let aria_label = props.label;
    let disabled_prop = props.disabled;

    let base_items: Vec<SelectItem> = opts
        .iter()
        .map(|o| SelectItem::new(o.value.clone(), o.label.clone()).disabled(o.disabled))
        .collect();
    let label_lookup = opts;

    let trigger_cfg = GlassSurfaceConfig::clear_pill();

    select()
        .items(base_items)
        .value(move || {
            let v = selected.get();
            if v.is_empty() { None } else { Some(v) }
        })
        .disabled(move || disabled_prop.get())
        .accessibility_label(move || aria_label.get())
        .offset(px(8.0))
        .on_change(move |next: &Option<SharedString>| {
            if let Some(val) = next {
                let applied = selected.set(val.clone());
                cx.emit(GlassSelectEvent::ValueChange(applied));
            }
        })
        .popup_style(|s| {
            s.p_1p5()
                .min_w(px(196.0))
                .rounded(px(18.0))
                .border_1()
                .border_color(move || theme().border)
                .bg(move || theme().popover)
                .shadow_lg()
        })
        .item_class("rounded-xl focus:bg-accent selected:font-semibold disabled:opacity-45")
        .render_item(|entry: &SelectEntry| {
            view()
                .px_3()
                .py_2()
                .flex_row()
                .items_center()
                .justify_between()
                .child(
                    text(entry.title.clone())
                        .text_sm()
                        .text_color(move || theme().foreground),
                )
        })
        .trigger(
            view()
                .relative()
                .h(px(40.0))
                .min_w(px(188.0))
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
                        .justify_between()
                        .gap_3()
                        .child(
                            text(move || {
                                let current = selected.get();
                                if current.is_empty() {
                                    return placeholder.get();
                                }
                                label_lookup
                                    .iter()
                                    .find(|o| o.value == current)
                                    .map(|o| o.label.clone())
                                    .unwrap_or(current)
                            })
                            .text_sm()
                            .font_weight(FontWeight::MEDIUM)
                            .text_color(move || theme().foreground),
                        )
                        .child(glass_icon(GlassIcon::ChevronDown, 14.0)),
                ),
        )
}
