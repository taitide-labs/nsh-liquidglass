//! `GlassTabs` — segmented pill control with a frosted-to-clear traveling glass lens.

use nsh_base::{button, theme};
use nsh_core::prelude::*;

use crate::layer::{GlassDynamicState, GlassSurfaceConfig, glass_shader_backdrop};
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

fn tab_height(size: GlassSize) -> (f32, f32, f32) {
    match size {
        GlassSize::Sm => (28.0, 12.0, 12.0),
        GlassSize::Md => (34.0, 16.0, 13.5),
        GlassSize::Lg | GlassSize::Xl => (40.0, 20.0, 14.5),
    }
}

/// Segmented control whose active indicator is a frosted Liquid Glass lens.
#[component]
pub fn GlassTabs(props: GlassTabsProps, cx: Scope<GlassTabsEvent>) -> impl IntoElement {
    let opts = props.options.get_untracked();
    let fallback = props
        .default_value
        .get_untracked()
        .or_else(|| opts.first().map(|o| o.value.clone()))
        .unwrap_or_default();
    let active = Controllable::new(props.value, fallback);
    let (h, pad_x, font_sz) = tab_height(props.size.get_untracked());

    let mut lens_cfg = GlassSurfaceConfig::clear_pill();
    lens_cfg.frost_cover = 0.92;
    lens_cfg.bevel = 12.0;
    lens_cfg.refract = 11.0;
    lens_cfg.shadow_soft = 7.0;
    lens_cfg.shadow_offset = 2.5;
    lens_cfg.overflow = 10.0;

    view()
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
        .children(opts.into_iter().map(move |opt| {
            let opt_val = opt.value.clone();
            let opt_val_click = opt.value.clone();
            let opt_val_sel = opt.value.clone();
            let opt_val_text = opt.value.clone();
            let pressing = signal(false);

            let dynamic = move || GlassDynamicState {
                frost_override: Some(if pressing.get() { 0.18 } else { 0.92 }),
                ..GlassDynamicState::default()
            };

            button()
                .relative()
                .h(px(h))
                .items_center()
                .justify_center()
                .rounded_full()
                .role(AccessibilityRole::Tab)
                .selected(move || active.get() == opt_val_sel)
                .on_press_down(move || pressing.set(true))
                .on_press_up(move || pressing.set(false))
                .on_press(move || {
                    pressing.set(false);
                    let next = active.set(opt_val_click.clone());
                    cx.emit(GlassTabsEvent::ValueChange(next));
                })
                .child(when(
                    move || active.get() == opt_val,
                    move || glass_shader_backdrop(lens_cfg, dynamic),
                ))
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
