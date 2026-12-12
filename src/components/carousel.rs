//! `GlassCarousel` — glass-framed slide carousel with prev/next controls and pill indicators.

use nsh_base::{button, theme};
use nsh_core::prelude::*;

use crate::icon::{GlassIcon, glass_icon};
use crate::layer::{GlassDynamicState, GlassSurfaceConfig, glass_shader_backdrop};

/// Slide descriptor for [`GlassCarousel`].
#[derive(Debug, Clone, Default, PartialEq, Eq, JsObject)]
pub struct GlassCarouselSlide {
    /// Slide heading.
    pub title: SharedString,
    /// Slide subtitle or caption.
    pub subtitle: SharedString,
}

impl GlassCarouselSlide {
    /// Creates a carousel slide.
    pub fn new(title: impl Into<SharedString>, subtitle: impl Into<SharedString>) -> Self {
        Self {
            title: title.into(),
            subtitle: subtitle.into(),
        }
    }
}

/// Props for [`GlassCarousel`].
#[derive(Clone, PartialEq, Props)]
pub struct GlassCarouselProps {
    /// Ordered slides.
    pub slides: Prop<Vec<GlassCarouselSlide>>,
}

/// Events emitted by [`GlassCarousel`].
#[derive(Event)]
pub enum GlassCarouselEvent {
    /// Emitted when the active slide index changes.
    #[args(index)]
    IndexChange(usize),
}

/// Horizontal slide carousel with Liquid Glass navigation controls and indicator pill.
#[component]
pub fn GlassCarousel(props: GlassCarouselProps, cx: Scope<GlassCarouselEvent>) -> impl IntoElement {
    let slides = props.slides.get_untracked();
    let count = slides.len().max(1);
    let active = signal(0_usize);
    let slides_title = slides.clone();
    let slides_sub = slides;

    let card_cfg = GlassSurfaceConfig::frosted_card(24.0, 5.0, 0.80);
    let pill_cfg = GlassSurfaceConfig::clear_pill();

    let go = move |delta: isize| {
        let cur = active.get_untracked() as isize;
        let next = (cur + delta).rem_euclid(count as isize) as usize;
        active.set(next);
        cx.emit(GlassCarouselEvent::IndexChange(next));
    };

    view()
        .flex_col()
        .items_center()
        .gap_3()
        .w(px(360.0))
        .child(
            view()
                .relative()
                .w_full()
                .h(px(164.0))
                .rounded(px(24.0))
                .child(glass_shader_backdrop(card_cfg, GlassDynamicState::default))
                .child(
                    view()
                        .h_full()
                        .p_6()
                        .flex_col()
                        .justify_between()
                        .child(
                            text(move || {
                                slides_title
                                    .get(active.get())
                                    .map(|s| s.title.clone())
                                    .unwrap_or_default()
                            })
                            .text_lg()
                            .font_weight(FontWeight::SEMIBOLD)
                            .text_color(move || theme().foreground),
                        )
                        .child(
                            text(move || {
                                slides_sub
                                    .get(active.get())
                                    .map(|s| s.subtitle.clone())
                                    .unwrap_or_default()
                            })
                            .text_sm()
                            .text_color(move || theme().muted_foreground),
                        ),
                ),
        )
        .child(
            view()
                .flex_row()
                .items_center()
                .gap_3()
                .child(
                    button()
                        .relative()
                        .w(px(34.0))
                        .h(px(34.0))
                        .items_center()
                        .justify_center()
                        .rounded_full()
                        .accessibility_label("Previous slide")
                        .on_press(move || go(-1))
                        .child(glass_shader_backdrop(pill_cfg, GlassDynamicState::default))
                        .child(glass_icon(GlassIcon::ChevronLeft, 15.0)),
                )
                .child(
                    view()
                        .relative()
                        .h(px(28.0))
                        .px_3()
                        .flex_row()
                        .items_center()
                        .gap_1p5()
                        .rounded_full()
                        .child(glass_shader_backdrop(pill_cfg, GlassDynamicState::default))
                        .children((0..count).map(move |idx| {
                            view()
                                .h(px(6.0))
                                .w(move || px(if active.get() == idx { 18.0 } else { 6.0 }))
                                .rounded_full()
                                .bg(move || {
                                    if active.get() == idx {
                                        theme().foreground
                                    } else {
                                        theme().muted_foreground
                                    }
                                })
                        })),
                )
                .child(
                    button()
                        .relative()
                        .w(px(34.0))
                        .h(px(34.0))
                        .items_center()
                        .justify_center()
                        .rounded_full()
                        .accessibility_label("Next slide")
                        .on_press(move || go(1))
                        .child(glass_shader_backdrop(pill_cfg, GlassDynamicState::default))
                        .child(glass_icon(GlassIcon::ChevronRight, 15.0)),
                ),
        )
}
