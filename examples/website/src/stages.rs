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
        "select" => view()
            .flex_col()
            .items_start()
            .gap_1p5()
            .child(
                text("Delivery")
                    .text_xs()
                    .font_weight(FontWeight::MEDIUM)
                    .px_1()
                    .text_color(move || theme().muted_foreground),
            )
            .child(
                glass_select()
                    .label("Delivery")
                    .placeholder("Choose a speed")
                    .options(vec![
                        GlassSelectOption::new("standard", "Standard"),
                        GlassSelectOption::new("express", "Express"),
                        GlassSelectOption::new("same-day", "Same day"),
                        GlassSelectOption::new("pickup", "Pickup (closed today)").disabled(),
                    ])
                    .on_value_change(move |v: &SharedString| chosen.set(v.clone())),
            )
            .into_element(),
        "dropdown-menu" => glass_dropdown_menu()
            .trigger_label("Options")
            .items(vec![
                GlassDropdownEntry::new("rename", "Rename").with_icon(GlassIcon::Edit),
                GlassDropdownEntry::new("duplicate", "Duplicate").with_icon(GlassIcon::Copy),
                GlassDropdownEntry::new("share", "Share").with_icon(GlassIcon::Share),
                GlassDropdownEntry::new("delete", "Delete")
                    .with_icon(GlassIcon::Trash)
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
            .trigger_label("More")
            .items(vec![
                GlassMenuItemData::new("save", "Save to library").with_icon(GlassIcon::Heart),
                GlassMenuItemData::new("share", "Share").with_icon(GlassIcon::Share),
                GlassMenuItemData::new("download", "Download")
                    .with_icon(GlassIcon::ExternalLink)
                    .with_shortcut("⌘D"),
                GlassMenuItemData::new("move", "Move to").with_icon(GlassIcon::Folder),
                GlassMenuItemData::new("delete", "Delete")
                    .with_icon(GlassIcon::Trash)
                    .destructive()
                    .with_separator(),
            ])
            .on_select(move |v: &SharedString| chosen.set(v.clone()))
            .into_element(),
    };

    view()
        .relative()
        .w_full()
        .h(px(340.0))
        .flex_col()
        .items_center()
        .justify_center()
        .gap_4()
        .child(subtle_grid_backdrop())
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
            let toasts = signal(Vec::<GlassToastItem>::new());
            let next_id = signal(0_usize);
            let news = [
                ("Event created", "Friday, June 12 at 10:00", GlassToastVariant::Default),
                ("Message sent", "To the whole design team", GlassToastVariant::Success),
                ("Hollis joined the board", "They can edit the launch plan", GlassToastVariant::Default),
                ("Invoice sent", "Inès Moreau · $240.00", GlassToastVariant::Success),
            ];
            view()
                .relative()
                .w_full()
                .h(px(340.0))
                .flex_col()
                .items_center()
                .justify_center()
                .gap_4()
                .child(subtle_grid_backdrop())
                .child(
                    glass_button_with("Notify")
                        .icon(GlassIcon::Bell)
                        .lg()
                        .on_press(move || {
                            let idx = next_id.get_untracked();
                            next_id.set(idx + 1);
                            let (title, desc, variant) = news[idx % news.len()];
                            toasts.update(|list| {
                                list.push(
                                    GlassToastItem::new(format!("news-{idx}"), title)
                                        .with_description(desc)
                                        .with_variant(variant),
                                );
                            });
                        }),
                )
                .child(
                    view()
                        .flex_row()
                        .items_center()
                        .gap_2()
                        .child(glass_button_with("Success").sm().on_press(move || {
                            let idx = next_id.get_untracked();
                            next_id.set(idx + 1);
                            toasts.update(|list| {
                                list.push(
                                    GlassToastItem::new(format!("ok-{idx}"), "Changes saved")
                                        .with_variant(GlassToastVariant::Success),
                                );
                            });
                        }))
                        .child(glass_button_with("Warning").sm().on_press(move || {
                            let idx = next_id.get_untracked();
                            next_id.set(idx + 1);
                            toasts.update(|list| {
                                list.push(
                                    GlassToastItem::new(
                                        format!("warn-{idx}"),
                                        "Storage is almost full",
                                    )
                                    .with_variant(GlassToastVariant::Warning),
                                );
                            });
                        }))
                        .child(glass_button_with("Error").sm().on_press(move || {
                            let idx = next_id.get_untracked();
                            next_id.set(idx + 1);
                            toasts.update(|list| {
                                list.push(
                                    GlassToastItem::new(
                                        format!("err-{idx}"),
                                        "Changes not saved",
                                    )
                                    .with_description("You are offline. Reconnect, then try again.")
                                    .with_variant(GlassToastVariant::Error),
                                );
                            });
                        })),
                )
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
            let paid = signal(false);
            let sweep_active = signal(false);
            view()
                .relative()
                .w_full()
                .h(px(340.0))
                .flex_col()
                .items_center()
                .justify_center()
                .gap_5()
                .child(subtle_grid_backdrop())
                .child(
                    text(move || if paid.get() { "Paid" } else { "$48.00" })
                        .text_size(px(36.0))
                        .font_weight(FontWeight::SEMIBOLD)
                        .tabular_nums()
                        .text_color(move || theme().foreground),
                )
                .child(
                    glass_action_button()
                        .label("Pay now")
                        .pending_label("Paying")
                        .success_label("Paid")
                        .icon(GlassIcon::ArrowUp)
                        .material(GlassMaterial::Tinted)
                        .dark_tint(true)
                        .success_green(true)
                        .size(GlassSize::Lg)
                        .on_action(move || {
                            if !paid.get_untracked() {
                                paid.set(true);
                                sweep_active.set(true);
                            }
                        }),
                )
                .child(when(
                    move || !paid.get(),
                    || {
                        text("Two tickets, Friday at 20:00")
                            .text_sm()
                            .text_color(move || theme().muted_foreground)
                    },
                ))
                .child(when(
                    move || paid.get(),
                    move || {
                        nsh_base::button()
                            .px_3()
                            .py_1()
                            .rounded_full()
                            .on_press(move || {
                                paid.set(false);
                                sweep_active.set(false);
                            })
                            .child(
                                text("Back to the order")
                                    .text_sm()
                                    .text_color(move || theme().muted_foreground),
                            )
                    },
                ))
                .child(
                    glass_sweep()
                        .active(move || sweep_active.get())
                        .direction(GlassSweepDirection::Top)
                        .green(true)
                        .on_complete(move || sweep_active.set(false)),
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
            .flex_col()
            .items_center()
            .justify_center()
            .gap_4()
            .child(
                glass_action_button()
                    .label("Deploy to production")
                    .pending_label("Deploying")
                    .success_label("Deployed")
                    .material(GlassMaterial::Tinted)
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
