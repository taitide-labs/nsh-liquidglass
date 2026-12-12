//! `GlassTabs` — segmented pill control with a single spring-gliding frosted-to-clear glass lens.

use nsh_base::{button, theme};
use nsh_core::{
    animation::Easing,
    element::{Animation, Timing, reduce_motion},
    prelude::*,
};

use crate::layer::{
    GlassAnimatedUniforms, GlassDynamicState, GlassSurfaceConfig, glass_shader_backdrop_animated,
};
use crate::physics::{animate_spring, springs};
use crate::state::Controllable;
use crate::tokens::GlassSize;

/// Single selectable option in [`GlassTabs`].
#[derive(Debug, Clone, Default, PartialEq, Eq, JsObject)]
pub struct GlassTabOption {
    /// Stable option value emitted on selection.
    pub value: SharedString,
    /// Visible tab label.
    pub label: SharedString,
}

impl GlassTabOption {
    /// Creates a tab option with `value` and `label`.
    pub fn new(value: impl Into<SharedString>, label: impl Into<SharedString>) -> Self {
        Self {
            value: value.into(),
            label: label.into(),
        }
    }
}

/// Props for [`GlassTabs`].
#[derive(Clone, PartialEq, Props)]
pub struct GlassTabsProps {
    /// Ordered list of tab options.
    pub options: Prop<Vec<GlassTabOption>>,
    /// Controlled selected value.
    pub value: Prop<Option<SharedString>>,
    /// Initial selected value when uncontrolled.
    pub default_value: Prop<Option<SharedString>>,
    /// Control height scale (`sm`, `md`, `lg`).
    #[prop(default)]
    pub size: Prop<GlassSize>,
}

/// Events emitted by [`GlassTabs`].
#[derive(Event)]
pub enum GlassTabsEvent {
    /// Emitted when the user picks a different tab.
    #[args(value)]
    ValueChange(SharedString),
}

fn tab_metrics(size: GlassSize) -> (f32, f32, f32) {
    match size {
        GlassSize::Sm => (28.0, 12.0, 12.0),
        GlassSize::Md => (34.0, 16.0, 13.5),
        GlassSize::Lg | GlassSize::Xl => (40.0, 20.0, 14.5),
    }
}

/// Segmented control whose active indicator is a traveling Liquid Glass lens that clears while gliding.
#[component]
pub fn GlassTabs(props: GlassTabsProps, cx: Scope<GlassTabsEvent>) -> impl IntoElement {
    let opts = props.options.get_untracked();
    let count = opts.len().max(1);
    let fallback = props
        .default_value
        .get_untracked()
        .or_else(|| opts.first().map(|o| o.value.clone()))
        .unwrap_or_default();
    let active = Controllable::new(props.value, fallback);
    let (h, pad_x, font_sz) = tab_metrics(props.size.get_untracked());

    let slot_bounds = signal(vec![(0.0_f32, 84.0_f32); count]);
    let lens_w = signal(84.0_f32);
    let initialized = signal(false);

    let lens_x = animated_value(0.0);
    let lens_clear = animated_value(0.0);
    let lens_scale = animated_value(1.0);

    let clear_pulse = Animation::sequence([
        Animation::timing(&lens_clear, 1.0, Timing::new(90.0, Easing::EaseOut)),
        Animation::timing(&lens_clear, 0.0, Timing::new(260.0, Easing::EaseInOut)),
    ]);
    let scale_pulse = Animation::sequence([
        Animation::timing(&lens_scale, 1.07, Timing::new(95.0, Easing::EaseOut)),
        Animation::spring(&lens_scale, 1.0, springs::SLIDE.to_nsh_spring(None)),
    ]);

    let mut lens_cfg = GlassSurfaceConfig::clear_pill();
    lens_cfg.frost_cover = 0.90;
    lens_cfg.bevel = 36.0;
    lens_cfg.refract = 12.0;
    lens_cfg.shadow_soft = 7.0;
    lens_cfg.shadow_offset = 2.5;
    lens_cfg.overflow = 12.0;

    view()
        .relative()
        .flex_row()
        .items_center()
        .gap_1()
        .p_1()
        .rounded_full()
        .bg(move || {
            if dark() {
                hsla(0.0, 0.0, 1.0, 0.10)
            } else {
                hsla(0.0, 0.0, 0.0, 0.06)
            }
        })
        .role(AccessibilityRole::Tablist)
        .child(
            view()
                .absolute()
                .top(px(4.0))
                .left(px(0.0))
                .h(px(h))
                .w(move || px(lens_w.get().max(24.0)))
                .rounded_full()
                .pointer_events(PointerEvents::None)
                .bind_translate_x(&lens_x)
                .bind_scale(&lens_scale)
                .child(glass_shader_backdrop_animated(
                    lens_cfg,
                    GlassDynamicState::default,
                    GlassAnimatedUniforms {
                        clear: Some(lens_clear),
                        ..GlassAnimatedUniforms::default()
                    },
                )),
        )
        .children(opts.into_iter().enumerate().map(move |(idx, opt)| {
            let opt_val_layout = opt.value.clone();
            let opt_val_click = opt.value.clone();
            let opt_val_sel = opt.value.clone();
            let opt_val_text = opt.value.clone();
            let clear_p = clear_pulse.clone();
            let scale_p = scale_pulse.clone();

            button()
                .relative()
                .h(px(h))
                .items_center()
                .justify_center()
                .rounded_full()
                .role(AccessibilityRole::Tab)
                .focus_visible(|s| {
                    s.outline(px(2.0))
                        .outline_offset(px(2.0))
                        .outline_color(move || theme().ring)
                })
                .selected(move || active.get() == opt_val_sel)
                .on_layout(move |bounds: &Bounds<Points>| {
                    let x = bounds.origin.x.0;
                    let w = bounds.size.width.0;
                    slot_bounds.update(|slots| {
                        if let Some(slot) = slots.get_mut(idx) {
                            *slot = (x, w);
                        }
                    });
                    if active.get_untracked() == opt_val_layout {
                        lens_w.set(w);
                        if !initialized.get_untracked() {
                            lens_x.set(x);
                            initialized.set(true);
                        } else {
                            animate_spring(&lens_x, x, springs::SLIDE, None);
                        }
                    }
                })
                .on_press_down(move || {
                    if !reduce_motion() {
                        animate_spring(&lens_clear, 0.85, springs::PRESS, None);
                        animate_spring(&lens_scale, 1.05, springs::PRESS, None);
                    }
                })
                .on_press_up(move || {
                    if !reduce_motion() {
                        animate_spring(&lens_clear, 0.0, springs::SLIDE, None);
                        animate_spring(&lens_scale, 1.0, springs::SLIDE, None);
                    }
                })
                .on_press(move || {
                    let next = active.set(opt_val_click.clone());
                    let target = slot_bounds.with_untracked(|slots| slots.get(idx).copied());
                    if let Some((tx, tw)) = target {
                        lens_w.set(tw);
                        animate_spring(&lens_x, tx, springs::SLIDE, None);
                    }
                    if !reduce_motion() {
                        drop(clear_p.start());
                        drop(scale_p.start());
                    }
                    cx.emit(GlassTabsEvent::ValueChange(next));
                })
                .child(
                    view().px(px(pad_x)).items_center().justify_center().child(
                        text(opt.label)
                            .text_size(px(font_sz))
                            .font_weight(FontWeight::MEDIUM)
                            .text_color(move || {
                                if active.get() == opt_val_text {
                                    theme().foreground
                                } else {
                                    theme().muted_foreground
                                }
                            }),
                    ),
                )
        }))
}
