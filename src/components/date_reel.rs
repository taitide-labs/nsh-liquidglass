//! `GlassDateReel` — cylindrical drum-style date and time picker with tabular numerals.

use nsh_base::{button, theme};
use nsh_core::prelude::*;

use crate::icon::{GlassIcon, glass_icon};
use crate::layer::{GlassDynamicState, GlassSurfaceConfig, glass_shader_backdrop};

/// Picker mode for [`GlassDateReel`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Hash, PropEnum)]
#[non_exhaustive]
pub enum GlassDateReelMode {
    /// Combined date and time drums.
    #[default]
    DateTime,
    /// Date-only drums (month / day).
    Date,
    /// Time-only drums (hour / minute).
    Time,
}

/// Props for [`GlassDateReel`].
#[derive(Clone, PartialEq, Props)]
pub struct GlassDateReelProps {
    /// Active drum mode (`date-time`, `date`, or `time`).
    #[prop(default)]
    pub mode: Prop<GlassDateReelMode>,
    /// Initial month (`1..=12`).
    #[prop(default = 12)]
    pub default_month: Prop<u32>,
    /// Initial day (`1..=31`).
    #[prop(default = 13)]
    pub default_day: Prop<u32>,
    /// Initial hour (`0..=23`).
    #[prop(default = 10)]
    pub default_hour: Prop<u32>,
    /// Initial minute (`0..=59`).
    #[prop(default = 30)]
    pub default_minute: Prop<u32>,
}

/// Events emitted by [`GlassDateReel`].
#[derive(Event)]
pub enum GlassDateReelEvent {
    /// Emitted whenever any drum value changes (`"MM-DD HH:MM"`).
    #[args(formatted)]
    ValueChange(SharedString),
}

const MONTHS: [&str; 12] = [
    "Jan", "Feb", "Mar", "Apr", "May", "Jun", "Jul", "Aug", "Sep", "Oct", "Nov", "Dec",
];

fn wrap_u8(val: u8, delta: i16, min: u8, max: u8) -> u8 {
    let span = i16::from(max) - i16::from(min) + 1;
    let offset = (i16::from(val) - i16::from(min) + delta).rem_euclid(span);
    (i16::from(min) + offset) as u8
}

fn month_name(month: u8) -> &'static str {
    MONTHS
        .get(usize::from(month.saturating_sub(1)))
        .copied()
        .unwrap_or("Jan")
}

fn drum_column(
    label: &'static str,
    prev_text: impl Fn() -> String + 'static,
    curr_text: impl Fn() -> String + 'static,
    next_text: impl Fn() -> String + 'static,
    on_dec: impl Fn() + 'static,
    on_inc: impl Fn() + 'static,
) -> impl IntoElement {
    view()
        .flex_col()
        .items_center()
        .gap_1()
        .w(px(64.0))
        .child(
            button()
                .w(px(44.0))
                .h(px(24.0))
                .items_center()
                .justify_center()
                .rounded_md()
                .accessibility_label(format!("Previous {label}"))
                .on_press(on_dec)
                .child(
                    text(prev_text)
                        .text_xs()
                        .tabular_nums()
                        .text_color(move || theme().muted_foreground),
                ),
        )
        .child(
            view()
                .w(px(58.0))
                .h(px(34.0))
                .items_center()
                .justify_center()
                .rounded_xl()
                .bg(move || {
                    if dark() {
                        hsla(0.0, 0.0, 1.0, 0.10)
                    } else {
                        hsla(0.0, 0.0, 0.0, 0.06)
                    }
                })
                .child(
                    text(curr_text)
                        .text_base()
                        .font_weight(FontWeight::SEMIBOLD)
                        .tabular_nums()
                        .text_color(move || theme().foreground),
                ),
        )
        .child(
            button()
                .w(px(44.0))
                .h(px(24.0))
                .items_center()
                .justify_center()
                .rounded_md()
                .accessibility_label(format!("Next {label}"))
                .on_press(on_inc)
                .child(
                    text(next_text)
                        .text_xs()
                        .tabular_nums()
                        .text_color(move || theme().muted_foreground),
                ),
        )
}

/// Cylindrical drum-style date/time selector with frosted Liquid Glass frame.
#[component]
pub fn GlassDateReel(props: GlassDateReelProps, cx: Scope<GlassDateReelEvent>) -> impl IntoElement {
    let mode = props.mode.get_untracked();
    let month = signal(props.default_month.get_untracked().clamp(1, 12) as u8);
    let day = signal(props.default_day.get_untracked().clamp(1, 31) as u8);
    let hour = signal(props.default_hour.get_untracked().min(23) as u8);
    let minute = signal(props.default_minute.get_untracked().min(59) as u8);

    let emit = move || {
        let formatted = format!(
            "{:02}-{:02} {:02}:{:02}",
            month.get_untracked(),
            day.get_untracked(),
            hour.get_untracked(),
            minute.get_untracked()
        );
        cx.emit(GlassDateReelEvent::ValueChange(SharedString::from(
            formatted,
        )));
    };

    let show_date = matches!(mode, GlassDateReelMode::DateTime | GlassDateReelMode::Date);
    let show_time = matches!(mode, GlassDateReelMode::DateTime | GlassDateReelMode::Time);
    let card_cfg = GlassSurfaceConfig::frosted_card(24.0, 6.0, 0.80);

    view()
        .relative()
        .px_4()
        .py_3()
        .rounded(px(24.0))
        .flex_row()
        .items_center()
        .gap_2()
        .child(glass_shader_backdrop(card_cfg, GlassDynamicState::default))
        .child(glass_icon(GlassIcon::Calendar, 16.0))
        .child(when(
            move || show_date,
            move || {
                view()
                    .flex_row()
                    .items_center()
                    .gap_1()
                    .child(drum_column(
                        "month",
                        move || month_name(wrap_u8(month.get(), -1, 1, 12)).to_owned(),
                        move || month_name(month.get()).to_owned(),
                        move || month_name(wrap_u8(month.get(), 1, 1, 12)).to_owned(),
                        move || {
                            month.update(|m| *m = wrap_u8(*m, -1, 1, 12));
                            emit();
                        },
                        move || {
                            month.update(|m| *m = wrap_u8(*m, 1, 1, 12));
                            emit();
                        },
                    ))
                    .child(drum_column(
                        "day",
                        move || format!("{:02}", wrap_u8(day.get(), -1, 1, 31)),
                        move || format!("{:02}", day.get()),
                        move || format!("{:02}", wrap_u8(day.get(), 1, 1, 31)),
                        move || {
                            day.update(|d| *d = wrap_u8(*d, -1, 1, 31));
                            emit();
                        },
                        move || {
                            day.update(|d| *d = wrap_u8(*d, 1, 1, 31));
                            emit();
                        },
                    ))
            },
        ))
        .child(when(
            move || show_time,
            move || {
                view()
                    .flex_row()
                    .items_center()
                    .gap_1()
                    .child(drum_column(
                        "hour",
                        move || format!("{:02}", wrap_u8(hour.get(), -1, 0, 23)),
                        move || format!("{:02}", hour.get()),
                        move || format!("{:02}", wrap_u8(hour.get(), 1, 0, 23)),
                        move || {
                            hour.update(|h| *h = wrap_u8(*h, -1, 0, 23));
                            emit();
                        },
                        move || {
                            hour.update(|h| *h = wrap_u8(*h, 1, 0, 23));
                            emit();
                        },
                    ))
                    .child(drum_column(
                        "minute",
                        move || format!("{:02}", wrap_u8(minute.get(), -5, 0, 59)),
                        move || format!("{:02}", minute.get()),
                        move || format!("{:02}", wrap_u8(minute.get(), 5, 0, 59)),
                        move || {
                            minute.update(|m| *m = wrap_u8(*m, -5, 0, 59));
                            emit();
                        },
                        move || {
                            minute.update(|m| *m = wrap_u8(*m, 5, 0, 59));
                            emit();
                        },
                    ))
            },
        ))
}
