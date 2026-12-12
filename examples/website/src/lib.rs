//! 1:1 Native NSH replication of `https://liquidglass.onemorethink.dev`.

pub mod catalog;
pub mod stages;

use nsh_base::{button, theme};
use nsh_core::element::desktop::window as app_window;
use nsh_core::prelude::*;
use nsh_core::storage::Storage;
use nsh_liquidglass::{
    GlassIcon, GlassTempo, accent_blue, current_glass_tempo, glass_icon, set_glass_tempo,
};

use crate::catalog::{CATALOG, DocEntry, find_entry};
use crate::stages::render_stage;

/// Native module export for NSH CLI and test runner.
#[native_module("nsh-liquidglass-website")]
fn native(registry: &mut Registry) {
    registry.register::<App>();
}

fn page_bg() -> Hsla {
    if dark() {
        hsla(220.0 / 360.0, 0.11, 0.035, 1.0)
    } else {
        hsla(240.0 / 360.0, 0.14, 0.985, 1.0)
    }
}

fn stage_bg() -> Hsla {
    if dark() {
        hsla(225.0 / 360.0, 0.10, 0.08, 1.0)
    } else {
        hsla(240.0 / 360.0, 0.08, 0.945, 1.0)
    }
}

fn hairline() -> Hsla {
    if dark() {
        hsla(0.0, 0.0, 1.0, 0.09)
    } else {
        hsla(0.0, 0.0, 0.0, 0.08)
    }
}

fn badge_pill(label: &'static str) -> impl IntoElement {
    view()
        .px_2()
        .py_0p5()
        .rounded_full()
        .bg(move || {
            if dark() {
                hsla(212.0 / 360.0, 0.90, 0.55, 0.22)
            } else {
                hsla(212.0 / 360.0, 0.95, 0.55, 0.14)
            }
        })
        .child(
            text(label)
                .text_size(px(11.0))
                .font_weight(FontWeight::MEDIUM)
                .text_color(accent_blue()),
        )
}

fn top_header(active_slug: Signal<SharedString>) -> impl IntoElement {
    view()
        .h(px(60.0))
        .w_full()
        .px_6()
        .flex_row()
        .items_center()
        .justify_between()
        .border_b_1()
        .border_color(hairline)
        .bg(page_bg)
        .child(
            view()
                .flex_row()
                .items_center()
                .gap_2p5()
                .child(
                    text("Liquid Glass")
                        .text_base()
                        .font_weight(FontWeight::BOLD)
                        .text_color(move || theme().foreground),
                )
                .child(
                    text("v0.1 NSH")
                        .text_xs()
                        .text_color(move || theme().muted_foreground),
                ),
        )
        .child(
            view()
                .h(px(38.0))
                .px_2()
                .flex_row()
                .items_center()
                .gap_1()
                .rounded_full()
                .border_1()
                .border_color(hairline)
                .bg(page_bg)
                .child(
                    button()
                        .px_3()
                        .py_1()
                        .rounded_full()
                        .on_press(move || active_slug.set(SharedString::from("button")))
                        .child(
                            text("Components")
                                .text_xs()
                                .font_weight(FontWeight::SEMIBOLD)
                                .text_color(move || {
                                    let s = active_slug.get();
                                    if s.as_ref() != "card"
                                        && s.as_ref() != "tabs"
                                        && s.as_ref() != "sweep"
                                    {
                                        theme().foreground
                                    } else {
                                        theme().muted_foreground
                                    }
                                }),
                        ),
                )
                .child(
                    button()
                        .px_3()
                        .py_1()
                        .rounded_full()
                        .on_press(move || active_slug.set(SharedString::from("card")))
                        .child(
                            text("Cards")
                                .text_xs()
                                .font_weight(FontWeight::SEMIBOLD)
                                .text_color(move || {
                                    if active_slug.get().as_ref() == "card" {
                                        theme().foreground
                                    } else {
                                        theme().muted_foreground
                                    }
                                }),
                        ),
                )
                .child(
                    button()
                        .px_3()
                        .py_1()
                        .rounded_full()
                        .on_press(move || active_slug.set(SharedString::from("tabs")))
                        .child(
                            text("Tabs")
                                .text_xs()
                                .font_weight(FontWeight::SEMIBOLD)
                                .text_color(move || {
                                    if active_slug.get().as_ref() == "tabs" {
                                        theme().foreground
                                    } else {
                                        theme().muted_foreground
                                    }
                                }),
                        ),
                )
                .child(
                    button()
                        .px_3()
                        .py_1()
                        .rounded_full()
                        .on_press(move || active_slug.set(SharedString::from("sweep")))
                        .child(
                            text("Sweep")
                                .text_xs()
                                .font_weight(FontWeight::SEMIBOLD)
                                .text_color(move || {
                                    if active_slug.get().as_ref() == "sweep" {
                                        theme().foreground
                                    } else {
                                        theme().muted_foreground
                                    }
                                }),
                        ),
                ),
        )
        .child(
            view()
                .flex_row()
                .items_center()
                .gap_2()
                .child({
                    let quick = signal(matches!(current_glass_tempo(), GlassTempo::Quick));
                    button()
                        .h(px(32.0))
                        .px_3()
                        .items_center()
                        .justify_center()
                        .rounded_full()
                        .border_1()
                        .border_color(hairline)
                        .accessibility_label("Toggle spring tempo")
                        .on_press(move || {
                            let next = !quick.get_untracked();
                            quick.set(next);
                            set_glass_tempo(if next {
                                GlassTempo::Quick
                            } else {
                                GlassTempo::Default
                            });
                        })
                        .child(
                            text(move || {
                                if quick.get() {
                                    "Tempo: Quick"
                                } else {
                                    "Tempo: Default"
                                }
                            })
                            .text_size(px(11.0))
                            .font_weight(FontWeight::MEDIUM)
                            .text_color(move || theme().foreground),
                        )
                })
                .child(
                    button()
                        .w(px(34.0))
                        .h(px(34.0))
                        .items_center()
                        .justify_center()
                        .rounded_full()
                        .border_1()
                        .border_color(hairline)
                        .accessibility_label("Toggle color scheme")
                        .on_press(|| {
                            let next = if dark() {
                                Appearance::Light
                            } else {
                                Appearance::Dark
                            };
                            set_color_scheme(next);
                        })
                        .child(when(dark, || glass_icon(GlassIcon::Sun, 16.0)))
                        .child(when(|| !dark(), || glass_icon(GlassIcon::Moon, 16.0))),
                ),
        )
}

fn sidebar(active_slug: Signal<SharedString>) -> impl IntoElement {
    scroll()
        .w(px(236.0))
        .h_full()
        .border_r_1()
        .border_color(hairline)
        .child(
            view()
                .p_3()
                .flex_col()
                .gap_3()
                .child(
                    view()
                        .flex_col()
                        .gap_1p5()
                        .child(
                            text("Platform")
                                .text_xs()
                                .px_2()
                                .text_color(move || theme().muted_foreground),
                        )
                        .child(
                            view()
                                .px_2()
                                .py_1p5()
                                .flex_row()
                                .items_center()
                                .justify_between()
                                .child(
                                    text("NSH Rust")
                                        .text_xs()
                                        .font_weight(FontWeight::SEMIBOLD)
                                        .text_color(move || theme().foreground),
                                )
                                .child(badge_pill("Native")),
                        )
                        .child(
                            view()
                                .px_2()
                                .py_1()
                                .flex_row()
                                .items_center()
                                .justify_between()
                                .child(
                                    text("NSH TSX")
                                        .text_xs()
                                        .text_color(move || theme().muted_foreground),
                                )
                                .child(
                                    text("Ready")
                                        .text_size(px(11.0))
                                        .text_color(move || theme().muted_foreground),
                                ),
                        ),
                )
                .child(
                    view()
                        .flex_col()
                        .gap_0p5()
                        .child(
                            text("Components")
                                .text_xs()
                                .px_2()
                                .pb_1()
                                .text_color(move || theme().muted_foreground),
                        )
                        .children(CATALOG.iter().map(move |entry| {
                            let slug = entry.slug;
                            button()
                                .w_full()
                                .px_2p5()
                                .py_1()
                                .rounded_lg()
                                .flex_row()
                                .items_center()
                                .justify_between()
                                .bg(move || {
                                    if active_slug.get().as_ref() == slug {
                                        if dark() {
                                            hsla(0.0, 0.0, 1.0, 0.08)
                                        } else {
                                            hsla(0.0, 0.0, 0.0, 0.05)
                                        }
                                    } else {
                                        hsla(0.0, 0.0, 0.0, 0.0)
                                    }
                                })
                                .on_press(move || active_slug.set(SharedString::from(slug)))
                                .child(
                                    text(entry.title)
                                        .text_xs()
                                        .font_weight(FontWeight::MEDIUM)
                                        .text_color(move || {
                                            if active_slug.get().as_ref() == slug {
                                                theme().foreground
                                            } else {
                                                theme().muted_foreground
                                            }
                                        }),
                                )
                                .child(entry.badge.map(badge_pill))
                        })),
                ),
        )
}

fn doc_article(entry: &'static DocEntry, active_slug: Signal<SharedString>) -> impl IntoElement {
    let show_code = signal(false);
    let idx = CATALOG
        .iter()
        .position(|e| e.slug == entry.slug)
        .unwrap_or(0);
    let prev_slug = CATALOG[(idx + CATALOG.len() - 1) % CATALOG.len()].slug;
    let next_slug = CATALOG[(idx + 1) % CATALOG.len()].slug;

    view()
        .flex_col()
        .gap_6()
        .max_w(px(760.0))
        .w_full()
        .child(
            view()
                .flex_col()
                .gap_2()
                .child(
                    view()
                        .flex_row()
                        .items_center()
                        .justify_between()
                        .child(
                            text("Components")
                                .text_xs()
                                .text_color(move || theme().muted_foreground),
                        )
                        .child(
                            view()
                                .flex_row()
                                .items_center()
                                .gap_1p5()
                                .child(
                                    button()
                                        .w(px(28.0))
                                        .h(px(28.0))
                                        .items_center()
                                        .justify_center()
                                        .rounded_lg()
                                        .border_1()
                                        .border_color(hairline)
                                        .accessibility_label("Previous component")
                                        .on_press(move || {
                                            active_slug.set(SharedString::from(prev_slug));
                                        })
                                        .child(glass_icon(GlassIcon::ArrowLeft, 13.0)),
                                )
                                .child(
                                    button()
                                        .w(px(28.0))
                                        .h(px(28.0))
                                        .items_center()
                                        .justify_center()
                                        .rounded_lg()
                                        .border_1()
                                        .border_color(hairline)
                                        .accessibility_label("Next component")
                                        .on_press(move || {
                                            active_slug.set(SharedString::from(next_slug));
                                        })
                                        .child(glass_icon(GlassIcon::ArrowRight, 13.0)),
                                ),
                        ),
                )
                .child(
                    view()
                        .flex_row()
                        .items_center()
                        .gap_3()
                        .child(
                            text(entry.title)
                                .text_size(px(32.0))
                                .font_weight(FontWeight::BOLD)
                                .text_color(move || theme().foreground),
                        )
                        .child(entry.badge.map(badge_pill)),
                )
                .child(
                    text(entry.lead)
                        .text_sm()
                        .text_color(move || theme().muted_foreground),
                ),
        )
        .child(
            view()
                .rounded(px(16.0))
                .border_1()
                .border_color(hairline)
                .overflow_hidden()
                .child(
                    view()
                        .h(px(44.0))
                        .px_3()
                        .flex_row()
                        .items_center()
                        .justify_between()
                        .border_b_1()
                        .border_color(hairline)
                        .bg(page_bg)
                        .child(
                            view()
                                .flex_row()
                                .items_center()
                                .gap_1()
                                .child(
                                    button()
                                        .px_2p5()
                                        .py_1()
                                        .rounded_lg()
                                        .bg(move || {
                                            if !show_code.get() {
                                                stage_bg()
                                            } else {
                                                hsla(0.0, 0.0, 0.0, 0.0)
                                            }
                                        })
                                        .on_press(move || show_code.set(false))
                                        .child(
                                            text("Preview")
                                                .text_xs()
                                                .font_weight(FontWeight::MEDIUM)
                                                .text_color(move || theme().foreground),
                                        ),
                                )
                                .child(
                                    button()
                                        .px_2p5()
                                        .py_1()
                                        .rounded_lg()
                                        .bg(move || {
                                            if show_code.get() {
                                                stage_bg()
                                            } else {
                                                hsla(0.0, 0.0, 0.0, 0.0)
                                            }
                                        })
                                        .on_press(move || show_code.set(true))
                                        .child(
                                            text("Code")
                                                .text_xs()
                                                .font_weight(FontWeight::MEDIUM)
                                                .text_color(move || theme().muted_foreground),
                                        ),
                                ),
                        )
                        .child(
                            text(entry.filename)
                                .text_xs()
                                .text_color(move || theme().muted_foreground),
                        ),
                )
                .child(
                    view()
                        .w_full()
                        .bg(stage_bg)
                        .child(when(
                            move || !show_code.get(),
                            move || render_stage(entry.slug),
                        ))
                        .child(when(
                            move || show_code.get(),
                            move || {
                                view().p_6().min_h(px(220.0)).child(
                                    text(entry.code)
                                        .text_xs()
                                        .text_color(move || theme().foreground),
                                )
                            },
                        )),
                ),
        )
        .child(
            view()
                .flex_row()
                .rounded(px(14.0))
                .border_1()
                .border_color(hairline)
                .child(
                    view()
                        .flex_1()
                        .p_4()
                        .gap_2()
                        .border_r_1()
                        .border_color(hairline)
                        .child(
                            text("Use it for")
                                .text_xs()
                                .font_weight(FontWeight::SEMIBOLD)
                                .text_color(move || theme().foreground),
                        )
                        .children(entry.use_for.iter().map(|line| {
                            text(format!("✓  {line}"))
                                .text_xs()
                                .text_color(move || theme().muted_foreground)
                        })),
                )
                .child(
                    view()
                        .flex_1()
                        .p_4()
                        .gap_2()
                        .child(
                            text("Not for")
                                .text_xs()
                                .font_weight(FontWeight::SEMIBOLD)
                                .text_color(move || theme().foreground),
                        )
                        .children(entry.not_for.iter().map(|line| {
                            text(format!("—  {line}"))
                                .text_xs()
                                .text_color(move || theme().muted_foreground)
                        })),
                ),
        )
        .child(
            view()
                .flex_col()
                .gap_2()
                .child(
                    text("API reference")
                        .text_base()
                        .font_weight(FontWeight::SEMIBOLD)
                        .text_color(move || theme().foreground),
                )
                .child(
                    view()
                        .rounded(px(12.0))
                        .border_1()
                        .border_color(hairline)
                        .children(entry.props.iter().map(|(name, ty, def)| {
                            view()
                                .px_4()
                                .py_2p5()
                                .flex_row()
                                .items_center()
                                .justify_between()
                                .border_b_1()
                                .border_color(hairline)
                                .child(
                                    text(*name)
                                        .text_xs()
                                        .font_weight(FontWeight::SEMIBOLD)
                                        .text_color(move || theme().foreground),
                                )
                                .child(text(*ty).text_xs().text_color(accent_blue()))
                                .child(
                                    text(*def)
                                        .text_xs()
                                        .text_color(move || theme().muted_foreground),
                                )
                        })),
                ),
        )
}

fn right_rail() -> impl IntoElement {
    view()
        .w(px(210.0))
        .p_5()
        .flex_col()
        .gap_4()
        .child(
            view()
                .flex_col()
                .gap_2()
                .child(
                    text("On this page")
                        .text_xs()
                        .font_weight(FontWeight::SEMIBOLD)
                        .text_color(move || theme().foreground),
                )
                .child(
                    text("Preview")
                        .text_xs()
                        .text_color(move || theme().foreground),
                )
                .child(
                    text("When to use")
                        .text_xs()
                        .text_color(move || theme().muted_foreground),
                )
                .child(
                    text("API reference")
                        .text_xs()
                        .text_color(move || theme().muted_foreground),
                ),
        )
        .child(
            view()
                .p_3p5()
                .rounded(px(12.0))
                .border_1()
                .border_color(hairline)
                .flex_col()
                .gap_1p5()
                .child(
                    text("Native GPU Metrics")
                        .text_xs()
                        .font_weight(FontWeight::SEMIBOLD)
                        .text_color(move || theme().foreground),
                )
                .child(
                    text("0 DOM snapshots")
                        .text_xs()
                        .text_color(move || theme().muted_foreground),
                )
                .child(
                    text("0 texture uploads")
                        .text_xs()
                        .text_color(move || theme().muted_foreground),
                )
                .child(
                    text("304B WGSL uniforms")
                        .text_xs()
                        .text_color(move || theme().muted_foreground),
                )
                .child(
                    text("0% idle GPU polling")
                        .text_xs()
                        .text_color(move || theme().muted_foreground),
                ),
        )
}

/// Root component of the 1:1 replicated Liquid Glass UI website.
#[component]
pub fn App() -> impl IntoElement {
    let initial_slug = Storage::get_item("page")
        .filter(|s| !s.is_empty())
        .unwrap_or_else(|| "button".to_owned());
    let bare = Storage::get_item("bare").as_deref() == Some("1");
    let active_slug = signal(SharedString::from(initial_slug));

    let body =
        move || {
            if bare {
                return view()
                    .flex_1()
                    .bg(stage_bg)
                    .items_center()
                    .justify_center()
                    .child(dynamic(move || render_stage(active_slug.get().as_ref())))
                    .into_element();
            }

            view()
                .flex_1()
                .flex_col()
                .bg(page_bg)
                .child(top_header(active_slug))
                .child(
                    view()
                        .flex_1()
                        .min_h_0()
                        .flex_row()
                        .child(sidebar(active_slug))
                        .child(scroll().flex_1().min_w_0().child(
                            view().p_8().items_center().child(dynamic(move || {
                                let entry = find_entry(active_slug.get().as_ref());
                                doc_article(entry, active_slug).into_element()
                            })),
                        ))
                        .child(right_rail()),
                )
                .into_element()
        };

    app_window()
        .id("main")
        .title("Liquid Glass UI")
        .default_size(if bare {
            size(px(880.0), px(640.0))
        } else {
            size(px(1320.0), px(860.0))
        })
        .restore_bounds(false)
        .content(body)
}
