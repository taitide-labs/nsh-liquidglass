//! `GlassButtonGroup` — shared single Liquid Glass toolbar body for grouped actions.

use nsh_base::{button, theme};
use nsh_core::prelude::*;

use crate::icon::{GlassIcon, glass_icon};
use crate::layer::{GlassDynamicState, GlassSurfaceConfig, glass_shader_backdrop};
use crate::tokens::{GlassMaterial, GlassSize};

/// Layout orientation for [`GlassButtonGroup`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Hash, PropEnum)]
#[non_exhaustive]
pub enum GlassGroupOrientation {
    /// Side-by-side horizontal toolbar.
    #[default]
    Horizontal,
    /// Stacked vertical toolbar.
    Vertical,
}

/// Single action item inside [`GlassButtonGroup`].
#[derive(Debug, Clone, Default, PartialEq, Eq, JsObject)]
pub struct GlassGroupItem {
    /// Stable identifier emitted on press.
    pub id: SharedString,
    /// Visible label text.
    pub label: SharedString,
    /// Optional icon.
    pub icon: Option<GlassIcon>,
}

impl GlassGroupItem {
    /// Creates a labeled toolbar item.
    pub fn new(id: impl Into<SharedString>, label: impl Into<SharedString>) -> Self {
        Self {
            id: id.into(),
            label: label.into(),
            icon: None,
        }
    }

    /// Attaches an icon to this item.
    #[must_use]
    pub const fn with_icon(mut self, icon: GlassIcon) -> Self {
        self.icon = Some(icon);
        self
    }
}

/// Props for [`GlassButtonGroup`].
#[derive(Clone, PartialEq, Props)]
pub struct GlassButtonGroupProps {
    /// Grouped items sharing one optical glass body.
    pub items: Prop<Vec<GlassGroupItem>>,
    /// Layout orientation (`horizontal` or `vertical`).
    #[prop(default)]
    pub orientation: Prop<GlassGroupOrientation>,
    /// Material (`tinted` by default per upstream).
    #[prop(default = GlassMaterial::Tinted)]
    pub material: Prop<GlassMaterial>,
    /// Control size (`sm`, `md`, `lg`).
    #[prop(default)]
    pub size: Prop<GlassSize>,
    /// Tint opacity (`0.6` default).
    #[prop(default = 0.6)]
    pub tint: Prop<f32>,
}

/// Events emitted by [`GlassButtonGroup`].
#[derive(Event)]
pub enum GlassButtonGroupEvent {
    /// Emitted when a grouped item is pressed.
    #[args(id)]
    ItemPress(SharedString),
}

fn group_item_height(size: GlassSize) -> f32 {
    match size {
        GlassSize::Sm => 32.0,
        GlassSize::Md => 40.0,
        GlassSize::Lg | GlassSize::Xl => 48.0,
    }
}

/// Toolbar sharing one continuous Liquid Glass body across multiple actions.
#[component]
pub fn GlassButtonGroup(
    props: GlassButtonGroupProps,
    cx: Scope<GlassButtonGroupEvent>,
) -> impl IntoElement {
    let items = props.items.get_untracked();
    let orient = props.orientation.get_untracked();
    let item_h = group_item_height(props.size.get_untracked());
    let material = props.material.get_untracked();
    let tint = props.tint.get_untracked();
    let pressed = signal(false);

    let cfg = match material {
        GlassMaterial::Clear => GlassSurfaceConfig::clear_pill(),
        GlassMaterial::Tinted => GlassSurfaceConfig::tinted_pill(tint),
    };
    let dynamic = move || GlassDynamicState {
        glow: if pressed.get() {
            [0.0, 0.0, item_h * 1.8, 1.5]
        } else {
            [0.0; 4]
        },
        ..GlassDynamicState::default()
    };

    let container = match orient {
        GlassGroupOrientation::Horizontal => view().flex_row().items_center(),
        GlassGroupOrientation::Vertical => view().flex_col().items_stretch(),
    };

    container
        .relative()
        .p_1()
        .gap_0p5()
        .rounded_full()
        .child(glass_shader_backdrop(cfg, dynamic))
        .children(items.into_iter().map(move |item| {
            let item_id = item.id.clone();
            let icon = item.icon;
            button()
                .h(px(item_h - 6.0))
                .px_3p5()
                .flex_row()
                .items_center()
                .justify_center()
                .gap_2()
                .rounded_full()
                .hover(|s| {
                    s.bg(move || {
                        if dark() {
                            hsla(0.0, 0.0, 1.0, 0.10)
                        } else {
                            hsla(0.0, 0.0, 0.0, 0.05)
                        }
                    })
                })
                .on_press_down(move || pressed.set(true))
                .on_press_up(move || pressed.set(false))
                .on_press(move || {
                    pressed.set(false);
                    cx.emit(GlassButtonGroupEvent::ItemPress(item_id.clone()));
                })
                .child(icon.map(|ic| glass_icon(ic, 15.0)))
                .child(
                    text(item.label)
                        .text_sm()
                        .font_weight(FontWeight::MEDIUM)
                        .text_color(move || theme().foreground),
                )
        }))
}
