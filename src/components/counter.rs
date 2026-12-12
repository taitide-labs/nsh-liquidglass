//! `GlassCounter` — tabular numeric display with formatted precision for Tabs and Sliders.

use nsh_base::theme;
use nsh_core::prelude::*;

/// Props for [`GlassCounter`].
#[derive(Clone, PartialEq, Props)]
pub struct GlassCounterProps {
    /// Numeric value to display.
    pub value: Prop<f64>,
    /// Number of decimal places (`0` default).
    #[prop(default = 0)]
    pub decimals: Prop<u32>,
    /// Optional prefix string (e.g. `"$"`).
    pub prefix: Prop<Option<SharedString>>,
    /// Optional suffix string (e.g. `" km"` or `"%"`).
    pub suffix: Prop<Option<SharedString>>,
    /// Font size in points (`32.0` default).
    #[prop(default = 32.0)]
    pub font_size: Prop<f32>,
}

/// Formats a counter value with fixed decimal precision.
#[must_use]
pub fn format_counter(value: f64, decimals: u32) -> String {
    let clamped = (decimals.min(6)) as usize;
    format!("{value:.clamped$}")
}

/// Tabular-numerals counter component matching upstream `GlassCounter`.
#[component]
pub fn GlassCounter(props: GlassCounterProps) -> impl IntoElement {
    let val_prop = props.value;
    let dec_prop = props.decimals;
    let prefix_prop = props.prefix;
    let suffix_prop = props.suffix;
    let font_sz = props.font_size.get_untracked();

    view()
        .flex_row()
        .items_baseline()
        .gap_1()
        .child(when(
            move || prefix_prop.get().is_some(),
            move || {
                text(move || prefix_prop.get().unwrap_or_default())
                    .text_size(px(font_sz * 0.55))
                    .font_weight(FontWeight::MEDIUM)
                    .text_color(move || theme().muted_foreground)
            },
        ))
        .child(
            text(move || format_counter(val_prop.get(), dec_prop.get()))
                .text_size(px(font_sz))
                .font_weight(FontWeight::BOLD)
                .tabular_nums()
                .text_color(move || theme().foreground),
        )
        .child(when(
            move || suffix_prop.get().is_some(),
            move || {
                text(move || suffix_prop.get().unwrap_or_default())
                    .text_size(px(font_sz * 0.45))
                    .font_weight(FontWeight::MEDIUM)
                    .text_color(move || theme().muted_foreground)
            },
        ))
}
