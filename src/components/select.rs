//! `GlassSelect` — 100% Liquid Glass select with a clear glass trigger and WGSL frosted popup.

use nsh_base::{PopoverEvent, button, popover, theme};
use nsh_core::prelude::*;

use crate::icon::{GlassIcon, glass_icon};
use crate::layer::{GlassDynamicState, GlassSurfaceConfig, glass_shader_backdrop};
use crate::physics::{animate_spring, springs};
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

    /// Marks this option as disabled.
    #[must_use]
    pub const fn disabled(mut self) -> Self {
        self.disabled = true;
        self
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

/// Select control rendered 100% with Liquid Glass WGSL surfaces (never native AppKit menus).
#[component]
pub fn GlassSelect(props: GlassSelectProps, cx: Scope<GlassSelectEvent>) -> impl IntoElement {
    let opts = props.options.get_untracked();
    let default_val = props.default_value.get_untracked().unwrap_or_default();
    let selected = Controllable::new(props.value, default_val);
    let placeholder = props.placeholder;
    let aria_label = props.label;
    let disabled_prop = props.disabled;
    let open = signal(false);

    let popup_scale = animated_value(0.94);
    let trigger_cfg = GlassSurfaceConfig::clear_pill();
    let popup_cfg = GlassSurfaceConfig::frosted_card(20.0, 5.0, 0.72);
    let label_lookup = opts.clone();

    let list_items = opts.into_iter().map(move |opt| {
        let opt_val = opt.value.clone();
        let opt_val_sel = opt.value.clone();
        let is_disabled = opt.disabled;
        button()
            .w_full()
            .px_3()
            .py_2()
            .rounded_xl()
            .flex_row()
            .items_center()
            .justify_between()
            .gap_3()
            .disabled(is_disabled)
            .disabled_style(|s| s.opacity(0.42))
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
                let applied = selected.set(opt_val.clone());
                open.set(false);
                cx.emit(GlassSelectEvent::ValueChange(applied));
            })
            .child(
                text(opt.label)
                    .text_sm()
                    .font_weight(FontWeight::MEDIUM)
                    .text_color(move || theme().foreground),
            )
            .child(when(
                move || selected.get() == opt_val_sel,
                || glass_icon(GlassIcon::Check, 14.0),
            ))
    });

    popover()
        .open(move || open.get())
        .on_open_change(move |ev: &PopoverEvent| {
            if let PopoverEvent::OpenChange(next, _) = ev
                && !disabled_prop.get_untracked()
            {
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
                .h(px(42.0))
                .min_w(px(210.0))
                .rounded_full()
                .label(move || aria_label.get())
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
        .child(
            view()
                .relative()
                .min_w(px(220.0))
                .rounded(px(20.0))
                .bind_scale(&popup_scale)
                .child(glass_shader_backdrop(popup_cfg, GlassDynamicState::default))
                .child(view().p_1p5().flex_col().gap_0p5().children(list_items)),
        )
}
