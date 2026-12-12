//! Live interactive component preview stages matching `liquidglass.onemorethink.dev`.

use nsh_base::theme;
use nsh_core::prelude::*;
use nsh_liquidglass::{
    GlassAccordionItemData, GlassAccordionVariant, GlassCarouselSlide, GlassCheckboxShape,
    GlassDateReelMode, GlassDropdownEntry, GlassGroupItem, GlassIcon, GlassMaterial,
    GlassMenuItemData, GlassSearchItem, GlassSelectOption, GlassSize, GlassSweepDirection,
    GlassTabOption, GlassToastItem, GlassToastVariant, accent_blue, glass_accordion,
    glass_action_button, glass_badge_with, glass_button_group, glass_button_with, glass_card,
    glass_carousel, glass_checkbox, glass_counter, glass_date_reel, glass_dialog,
    glass_dropdown_menu, glass_icon, glass_input, glass_menu, glass_popover, glass_search,
    glass_select, glass_slide_to_confirm, glass_slider, glass_sweep, glass_switch, glass_tabs,
    glass_toaster,
};

fn subtle_grid_backdrop() -> impl IntoElement {
    view()
        .absolute()
        .inset_0()
        .items_center()
        .justify_center()
        .pointer_events(PointerEvents::None)
        .child(
            view()
                .w(px(336.0))
                .h(px(192.0))
                .flex_col()
                .children((0..6).map(|_| {
                    view().flex_1().flex_row().children((0..10).map(|_| {
                        view()
                            .flex_1()
                            .border_r_1()
                            .border_b_1()
                            .border_color(move || {
                                if dark() {
                                    hsla(0.0, 0.0, 1.0, 0.06)
                                } else {
                                    hsla(0.0, 0.0, 0.0, 0.05)
                                }
                            })
                    }))
                })),
        )
}

fn card_pill_backdrop() -> impl IntoElement {
    let row_a = [
        hsla(212.0 / 360.0, 0.92, 0.60, 0.95),
        hsla(14.0 / 360.0, 0.94, 0.56, 0.95),
        hsla(142.0 / 360.0, 0.76, 0.46, 0.95),
        hsla(338.0 / 360.0, 0.88, 0.56, 0.95),
        hsla(44.0 / 360.0, 0.96, 0.54, 0.95),
        hsla(210.0 / 360.0, 0.94, 0.54, 0.95),
    ];
    let row_b = [
        hsla(344.0 / 360.0, 0.92, 0.56, 0.95),
        hsla(46.0 / 360.0, 0.96, 0.54, 0.95),
        hsla(256.0 / 360.0, 0.84, 0.62, 0.95),
        hsla(146.0 / 360.0, 0.72, 0.46, 0.95),
        hsla(18.0 / 360.0, 0.92, 0.56, 0.95),
    ];

    view()
        .absolute()
        .inset_0()
        .items_center()
        .justify_center()
        .gap_4()
        .pointer_events(PointerEvents::None)
        .child(
            view().flex_row().items_center().gap_4().children(
                row_a
                    .into_iter()
                    .map(|c| view().w(px(96.0)).h(px(46.0)).rounded_full().bg(c)),
            ),
        )
        .child(
            view().flex_row().items_center().gap_4().children(
                row_b
                    .into_iter()
                    .map(|c| view().w(px(110.0)).h(px(46.0)).rounded_full().bg(c)),
            ),
        )
}

fn button_stage() -> AnyElement {
    let plays = signal(0_u32);
    let playing = signal(false);
    let mode = signal(GlassMaterial::Clear);
    view()
        .relative()
        .w_full()
        .h(px(340.0))
        .items_center()
        .justify_center()
        .gap_5()
        .child(subtle_grid_backdrop())
        .child(when(
            move || mode.get() == GlassMaterial::Clear,
            move || {
                glass_button_with(move || {
                    if playing.get() {
                        SharedString::from("Pause")
                    } else {
                        SharedString::from("Play")
                    }
                })
                .icon(move || {
                    Some(if playing.get() {
                        GlassIcon::Pause
                    } else {
                        GlassIcon::Play
                    })
                })
                .clear()
                .lg()
                .on_press(move || {
                    playing.update(|p| *p = !*p);
                    plays.update(|n| *n += 1);
                })
            },
        ))
        .child(when(
            move || mode.get() == GlassMaterial::Tinted,
            move || {
                glass_button_with(move || {
                    if playing.get() {
                        SharedString::from("Pause")
                    } else {
                        SharedString::from("Play")
                    }
                })
                .icon(move || {
                    Some(if playing.get() {
                        GlassIcon::Pause
                    } else {
                        GlassIcon::Play
                    })
                })
                .tinted()
                .lg()
                .on_press(move || {
                    playing.update(|p| *p = !*p);
                    plays.update(|n| *n += 1);
                })
            },
        ))
        .child(
            view()
                .flex_row()
                .items_center()
                .gap_3()
                .child(
                    glass_button_with("Clear")
                        .clear()
                        .sm()
                        .on_press(move || mode.set(GlassMaterial::Clear)),
                )
                .child(
                    glass_button_with("Tinted")
                        .tinted()
                        .sm()
                        .on_press(move || mode.set(GlassMaterial::Tinted)),
                )
                .child(
                    text(move || {
                        let m = match mode.get() {
                            GlassMaterial::Clear => "Clear",
                            GlassMaterial::Tinted => "Tinted",
                            _ => "Glass",
                        };
                        format!("{m} · Pressed {}x", plays.get())
                    })
                    .text_xs()
                    .tabular_nums()
                    .text_color(move || theme().muted_foreground),
                ),
        )
        .into_element()
}

fn card_stage() -> AnyElement {
    view()
        .relative()
        .w_full()
        .h(px(340.0))
        .items_center()
        .justify_center()
        .child(card_pill_backdrop())
        .child(
            view()
                .flex_row()
                .items_center()
                .gap_4()
                .child(
                    glass_card()
                        .w(px(176.0))
                        .h(px(176.0))
                        .radius(24.0)
                        .blur(4.0)
                        .child(
                            view()
                                .flex_col()
                                .justify_between()
                                .h(px(136.0))
                                .child(
                                    view()
                                        .flex_col()
                                        .gap_0p5()
                                        .child(
                                            text("Istanbul")
                                                .text_xs()
                                                .font_weight(FontWeight::SEMIBOLD)
                                                .text_color(move || theme().foreground),
                                        )
                                        .child(
                                            text("16°")
                                                .text_size(px(40.0))
                                                .font_weight(FontWeight::MEDIUM)
                                                .text_color(move || theme().foreground),
                                        ),
                                )
                                .child(
                                    view()
                                        .flex_col()
                                        .gap_0p5()
                                        .child(glass_icon(GlassIcon::Cloud, 15.0))
                                        .child(
                                            text("Cloudy")
                                                .text_xs()
                                                .font_weight(FontWeight::MEDIUM)
                                                .text_color(move || theme().foreground),
                                        )
                                        .child(
                                            text("H:19° L:15°")
                                                .text_xs()
                                                .text_color(move || theme().muted_foreground),
                                        ),
                                ),
                        ),
                )
                .child(
                    glass_card()
                        .w(px(236.0))
                        .h(px(176.0))
                        .radius(24.0)
                        .blur(4.0)
                        .child(
                            view()
                                .flex_col()
                                .justify_between()
                                .h(px(136.0))
                                .child(
                                    view()
                                        .flex_row()
                                        .items_center()
                                        .justify_between()
                                        .child(
                                            text("Sunday")
                                                .text_xs()
                                                .font_weight(FontWeight::SEMIBOLD)
                                                .text_color(move || theme().foreground),
                                        )
                                        .child(
                                            text("13")
                                                .text_size(px(28.0))
                                                .font_weight(FontWeight::BOLD)
                                                .tabular_nums()
                                                .text_color(move || theme().foreground),
                                        ),
                                )
                                .child(
                                    view()
                                        .flex_col()
                                        .gap_2()
                                        .child(
                                            view()
                                                .flex_row()
                                                .items_center()
                                                .gap_2()
                                                .child(
                                                    view()
                                                        .w(px(3.0))
                                                        .h(px(26.0))
                                                        .rounded_full()
                                                        .bg(accent_blue()),
                                                )
                                                .child(
                                                    view()
                                                        .flex_col()
                                                        .child(
                                                            text("Design review")
                                                                .text_xs()
                                                                .font_weight(FontWeight::SEMIBOLD)
                                                                .text_color(move || {
                                                                    theme().foreground
                                                                }),
                                                        )
                                                        .child(
                                                            text("10:00 · Studio")
                                                                .text_xs()
                                                                .text_color(move || {
                                                                    theme().muted_foreground
                                                                }),
                                                        ),
                                                ),
                                        )
                                        .child(
                                            view()
                                                .flex_row()
                                                .items_center()
                                                .gap_2()
                                                .child(
                                                    view()
                                                        .w(px(3.0))
                                                        .h(px(26.0))
                                                        .rounded_full()
                                                        .bg(hsla(142.0 / 360.0, 0.72, 0.45, 1.0)),
                                                )
                                                .child(
                                                    view()
                                                        .flex_col()
                                                        .child(
                                                            text("Team standup")
                                                                .text_xs()
                                                                .font_weight(FontWeight::SEMIBOLD)
                                                                .text_color(move || {
                                                                    theme().foreground
                                                                }),
                                                        )
                                                        .child(
                                                            text("14:30 · Room 4")
                                                                .text_xs()
                                                                .text_color(move || {
                                                                    theme().muted_foreground
                                                                }),
                                                        ),
                                                ),
                                        ),
                                ),
                        ),
                ),
        )
        .into_element()
}

fn tabs_stage() -> AnyElement {
    let range = signal(SharedString::from("week"));
    let distance = move || match range.get().as_ref() {
        "day" => 8.4,
        "week" => 52.1,
        "month" => 214.6,
        _ => 1842.0,
    };
    let subtitle = move || match range.get().as_ref() {
        "day" => "Distance today",
        "week" => "Distance this week",
        "month" => "Distance this month",
        _ => "Distance this year",
    };

    view()
        .w_full()
        .h(px(340.0))
        .flex_col()
        .items_center()
        .justify_center()
        .gap_5()
        .child(
            view()
                .flex_col()
                .items_center()
                .gap_1()
                .child(
                    glass_counter()
                        .value(distance)
                        .decimals(1)
                        .suffix("km")
                        .font_size(44.0),
                )
                .child(
                    text(subtitle)
                        .text_sm()
                        .text_color(move || theme().muted_foreground),
                ),
        )
        .child(
            glass_tabs()
                .options(vec![
                    GlassTabOption::new("day", "Day"),
                    GlassTabOption::new("week", "Week"),
                    GlassTabOption::new("month", "Month"),
                    GlassTabOption::new("year", "Year"),
                ])
                .value(move || Some(range.get()))
                .on_value_change(move |v: &SharedString| range.set(v.clone())),
        )
        .into_element()
}

fn switch_stage() -> AnyElement {
    let enabled = signal(true);
    view()
        .w_full()
        .h(px(340.0))
        .items_center()
        .justify_center()
        .child(
            glass_switch()
                .checked(move || Some(enabled.get()))
                .label("Notifications")
                .description("Banners and sounds")
                .on_checked_change(move |v: &bool| enabled.set(*v)),
        )
        .into_element()
}

fn slider_stage() -> AnyElement {
    let brightness = signal(40.0_f64);
    view()
        .w_full()
        .h(px(340.0))
        .items_center()
        .justify_center()
        .child(
            glass_slider()
                .label("Brightness")
                .value(move || Some(brightness.get()))
                .start_icon(GlassIcon::Moon)
                .end_icon(GlassIcon::Sun)
                .on_value_change(move |v: &f64| brightness.set(*v)),
        )
        .into_element()
}

fn popups_stage(slug: &str) -> AnyElement {
    let chosen = signal(SharedString::from("None"));
    let content = match slug {
        "select" => glass_select()
            .label("Render backend")
            .placeholder("Select backend")
            .options(vec![
                GlassSelectOption::new("metal", "Metal (macOS / iOS)"),
                GlassSelectOption::new("vulkan", "Vulkan (Linux / Android)"),
                GlassSelectOption::new("webgl", "WebGL2 (Web)"),
            ])
            .on_value_change(move |v: &SharedString| chosen.set(v.clone()))
            .into_element(),
        "dropdown-menu" => glass_dropdown_menu()
            .trigger_label("Actions")
            .items(vec![
                GlassDropdownEntry::new("duplicate", "Duplicate"),
                GlassDropdownEntry::new("share", "Share link"),
                GlassDropdownEntry::new("delete", "Delete")
                    .destructive()
                    .with_separator(),
            ])
            .on_select(move |v: &SharedString| chosen.set(v.clone()))
            .into_element(),
        "popover" => glass_popover()
            .trigger_label("Inspect optics")
            .title("WGSL Optical Engine")
            .description(
                "304-byte uniform buffer, 0 idle GPU frames, direct GPU backdrop sampling.",
            )
            .into_element(),
        _ => glass_menu()
            .trigger_label("File menu")
            .items(vec![
                GlassMenuItemData::new("copy", "Copy")
                    .with_icon(GlassIcon::Copy)
                    .with_shortcut("⌘C"),
                GlassMenuItemData::new("edit", "Edit")
                    .with_icon(GlassIcon::Edit)
                    .with_shortcut("⌘E"),
                GlassMenuItemData::new("trash", "Move to Trash")
                    .with_icon(GlassIcon::Trash)
                    .destructive()
                    .with_separator(),
            ])
            .on_select(move |v: &SharedString| chosen.set(v.clone()))
            .into_element(),
    };

    view()
        .w_full()
        .h(px(340.0))
        .flex_col()
        .items_center()
        .justify_center()
        .gap_4()
        .child(content)
        .child(
            text(move || format!("Last selection: {}", chosen.get()))
                .text_xs()
                .text_color(move || theme().muted_foreground),
        )
        .into_element()
}

fn overlays_stage(slug: &str) -> AnyElement {
    match slug {
        "dialog" => {
            let open = signal(false);
            let confirmed = signal(0_u32);
            view()
                .w_full()
                .h(px(340.0))
                .flex_col()
                .items_center()
                .justify_center()
                .gap_3()
                .child(
                    glass_button_with("Open Dialog")
                        .on_press(move || open.set(true)),
                )
                .child(
                    text(move || format!("Confirmed {}x", confirmed.get()))
                        .text_xs()
                        .text_color(move || theme().muted_foreground),
                )
                .child(
                    glass_dialog()
                        .open(move || Some(open.get()))
                        .title("Publish release?")
                        .description("This publishes nsh-liquidglass to crates.io and updates the showcase.")
                        .confirm_label("Publish")
                        .on_open_change(move |v: &bool| open.set(*v))
                        .on_confirm(move || confirmed.update(|n| *n += 1)),
                )
                .into_element()
        }
        "accordion" => view()
            .w_full()
            .h(px(340.0))
            .items_center()
            .justify_center()
            .child(
                glass_accordion()
                    .variant(GlassAccordionVariant::Pills)
                    .default_value("optics")
                    .items(vec![
                        GlassAccordionItemData::new(
                            "optics",
                            "Zero DOM snapshots",
                            "Reads the live GPU framebuffer via nsh-core sample_backdrop(uv) with zero CPU texture uploads.",
                        ),
                        GlassAccordionItemData::new(
                            "idle",
                            "Zero idle GPU polling",
                            "LENS_WGSL never reads nsh.time, so resting glass consumes 0% GPU between interactions.",
                        ),
                    ]),
            )
            .into_element(),
        "toast" => {
            let toasts = signal(vec![
                GlassToastItem::new("sync", "Shader compiled in 4.1ms")
                    .with_description("304B uniform buffer · 120fps ready")
                    .with_variant(GlassToastVariant::Success),
            ]);
            let next_id = signal(1_u32);
            view()
                .w_full()
                .h(px(340.0))
                .flex_col()
                .items_center()
                .justify_center()
                .gap_4()
                .child(glass_button_with("Send Toast").on_press(move || {
                    let id = next_id.get_untracked();
                    next_id.set(id + 1);
                    toasts.update(|list| {
                        list.push(
                            GlassToastItem::new(
                                format!("t-{id}"),
                                format!("Notification #{id}"),
                            )
                            .with_description("Arrived with frosted glass optics")
                            .with_variant(GlassToastVariant::Default),
                        );
                    });
                }))
                .child(
                    glass_toaster()
                        .toasts(move || toasts.get())
                        .on_dismiss(move |id: &SharedString| {
                            toasts.update(|list| list.retain(|t| t.id != *id));
                        }),
                )
                .into_element()
        }
        "date-reel" => view()
            .w_full()
            .h(px(340.0))
            .items_center()
            .justify_center()
            .child(glass_date_reel().mode(GlassDateReelMode::DateTime))
            .into_element(),
        "carousel" => view()
            .w_full()
            .h(px(340.0))
            .items_center()
            .justify_center()
            .child(glass_carousel().slides(vec![
                GlassCarouselSlide::new("WGSL Optics", "Direct GPU backdrop refraction without WebGL2 canvas copies."),
                GlassCarouselSlide::new("Zero Idle Cost", "Static shaders stay completely asleep between gestures."),
                GlassCarouselSlide::new("Cross-Platform", "Runs identically on macOS, iOS, Android, Linux, Windows, and Web."),
            ]))
            .into_element(),
        _ => {
            let active = signal(false);
            let dir = signal(GlassSweepDirection::Top);
            view()
                .w_full()
                .h(px(340.0))
                .flex_col()
                .items_center()
                .justify_center()
                .gap_3()
                .child(
                    view()
                        .flex_row()
                        .items_center()
                        .gap_3()
                        .child(
                            glass_button_with("Run Sweep Wave")
                                .icon(GlassIcon::Sparkles)
                                .on_press(move || {
                                    dir.set(GlassSweepDirection::Top);
                                    active.set(true);
                                }),
                        )
                        .child(
                            glass_button_with("Left to Right")
                                .tinted()
                                .on_press(move || {
                                    dir.set(GlassSweepDirection::Left);
                                    active.set(true);
                                }),
                        ),
                )
                .child(
                    text(move || {
                        if active.get() {
                            "120fps WGSL liquid sweep running..."
                        } else {
                            "Resting (screen_effect unmounted — 0 GPU cost)"
                        }
                    })
                    .text_xs()
                    .text_color(move || theme().muted_foreground),
                )
                .child(
                    glass_sweep()
                        .active(move || active.get())
                        .direction(move || dir.get())
                        .on_complete(move || active.set(false)),
                )
                .into_element()
        }
    }
}

/// Renders the live interactive preview stage for the requested component slug.
pub fn render_stage(slug: &str) -> AnyElement {
    match slug {
        "button" => button_stage(),
        "action-button" => view()
            .w_full()
            .h(px(340.0))
            .items_center()
            .justify_center()
            .child(
                glass_action_button()
                    .label("Deploy build")
                    .size(GlassSize::Lg),
            )
            .into_element(),
        "tabs" => tabs_stage(),
        "badge" => view()
            .w_full()
            .h(px(340.0))
            .flex_row()
            .items_center()
            .justify_center()
            .gap_3()
            .child(glass_badge_with("120fps Native Metal").dot_color(hsla(
                142.0 / 360.0,
                0.72,
                0.45,
                1.0,
            )))
            .child(glass_badge_with("Zero Dependencies"))
            .into_element(),
        "slide-to-confirm" => view()
            .w_full()
            .h(px(340.0))
            .items_center()
            .justify_center()
            .child(
                glass_slide_to_confirm()
                    .label("Slide to confirm")
                    .success_label("Confirmed")
                    .size(GlassSize::Lg),
            )
            .into_element(),
        "card" => card_stage(),
        "slider" => slider_stage(),
        "switch" => switch_stage(),
        "checkbox" => view()
            .w_full()
            .h(px(340.0))
            .items_center()
            .justify_center()
            .child(
                view()
                    .flex_col()
                    .items_start()
                    .gap_4()
                    .child(
                        glass_checkbox()
                            .default_checked(true)
                            .label("Native WGSL shaders")
                            .description("Render through Metal / Vulkan / WebGPU"),
                    )
                    .child(
                        glass_checkbox()
                            .default_checked(false)
                            .shape(GlassCheckboxShape::Circle)
                            .label("Reduce motion"),
                    ),
            )
            .into_element(),
        "button-group" => {
            let last_action = signal(SharedString::from("None"));
            view()
                .w_full()
                .h(px(340.0))
                .flex_col()
                .items_center()
                .justify_center()
                .gap_4()
                .child(
                    glass_button_group()
                        .material(GlassMaterial::Tinted)
                        .items(vec![
                            GlassGroupItem::new("edit", "Edit").with_icon(GlassIcon::Edit),
                            GlassGroupItem::new("share", "Share").with_icon(GlassIcon::Share),
                            GlassGroupItem::new("star", "Star").with_icon(GlassIcon::Star),
                        ])
                        .on_item_press(move |id: &SharedString| last_action.set(id.clone())),
                )
                .child(
                    text(move || format!("Last action: {}", last_action.get()))
                        .text_xs()
                        .text_color(move || theme().muted_foreground),
                )
                .into_element()
        }
        "input" => view()
            .w_full()
            .h(px(340.0))
            .items_center()
            .justify_center()
            .child(
                glass_input()
                    .default_value("nsh-liquidglass")
                    .placeholder("Workspace name"),
            )
            .into_element(),
        "search" => {
            let picked = signal(SharedString::from("None"));
            view()
                .w_full()
                .h(px(340.0))
                .flex_col()
                .items_center()
                .justify_center()
                .gap_4()
                .child(
                    glass_search()
                        .items(vec![
                            GlassSearchItem::new("button", "GlassButton", "Controls"),
                            GlassSearchItem::new("card", "GlassCard", "Surfaces"),
                            GlassSearchItem::new("tabs", "GlassTabs", "Navigation"),
                            GlassSearchItem::new("slider", "GlassSlider", "Controls"),
                            GlassSearchItem::new("dialog", "GlassDialog", "Overlays"),
                        ])
                        .on_select(move |id: &SharedString| picked.set(id.clone())),
                )
                .child(
                    text(move || format!("Selected: {}", picked.get()))
                        .text_xs()
                        .text_color(move || theme().muted_foreground),
                )
                .into_element()
        }
        "select" | "dropdown-menu" | "popover" | "menu" => popups_stage(slug),
        _ => overlays_stage(slug),
    }
}
