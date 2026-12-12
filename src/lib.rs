//! Cross-platform 120fps Liquid Glass UI component library for Native Shell (NSH).
//!
//! Built directly on `nsh-core`'s native WGSL shader pipeline (`sample_backdrop`) and
//! `nsh-base`'s headless accessibility primitives with zero platform-specific dependencies.

pub mod cn;
pub mod components;
pub mod icon;
pub mod layer;
pub mod physics;
pub mod shader;
pub mod state;
pub mod tokens;

#[cfg(test)]
mod tests;

use nsh_core::prelude::*;

pub use components::accordion::{
    GlassAccordion, GlassAccordionElement, GlassAccordionEvent, GlassAccordionItemData,
    GlassAccordionProps, GlassAccordionVariant, glass_accordion,
};
pub use components::action_button::{
    GlassActionButton, GlassActionButtonElement, GlassActionButtonEvent, GlassActionButtonProps,
    GlassActionState, glass_action_button,
};
pub use components::badge::{
    GlassBadge, GlassBadgeElement, GlassBadgeProps, glass_badge, glass_badge_with,
};
pub use components::button::{
    GlassButton, GlassButtonElement, GlassButtonEvent, GlassButtonProps, glass_button,
    glass_button_with,
};
pub use components::button_group::{
    GlassButtonGroup, GlassButtonGroupElement, GlassButtonGroupEvent, GlassButtonGroupProps,
    GlassGroupItem, GlassGroupOrientation, glass_button_group,
};
pub use components::card::{GlassCard, GlassCardElement, GlassCardProps, glass_card};
pub use components::carousel::{
    GlassCarousel, GlassCarouselElement, GlassCarouselEvent, GlassCarouselProps,
    GlassCarouselSlide, glass_carousel,
};
pub use components::checkbox::{
    GlassCheckbox, GlassCheckboxElement, GlassCheckboxEvent, GlassCheckboxProps,
    GlassCheckboxShape, glass_checkbox,
};
pub use components::counter::{
    GlassCounter, GlassCounterElement, GlassCounterProps, format_counter, glass_counter,
};
pub use components::date_reel::{
    GlassDateReel, GlassDateReelElement, GlassDateReelEvent, GlassDateReelMode, GlassDateReelProps,
    glass_date_reel,
};
pub use components::dialog::{
    GlassDialog, GlassDialogElement, GlassDialogEvent, GlassDialogProps, glass_dialog,
};
pub use components::dropdown_menu::{
    GlassDropdownEntry, GlassDropdownMenu, GlassDropdownMenuElement, GlassDropdownMenuEvent,
    GlassDropdownMenuProps, glass_dropdown_menu,
};
pub use components::input::{
    GlassInput, GlassInputElement, GlassInputEvent, GlassInputProps, glass_input,
};
pub use components::menu::{
    GlassMenu, GlassMenuElement, GlassMenuEvent, GlassMenuItemData, GlassMenuProps, glass_menu,
};
pub use components::popover::{
    GlassPopover, GlassPopoverElement, GlassPopoverEvent, GlassPopoverProps, glass_popover,
};
pub use components::search::{
    GlassSearch, GlassSearchElement, GlassSearchEvent, GlassSearchItem, GlassSearchProps,
    filter_search_items, glass_search,
};
pub use components::select::{
    GlassSelect, GlassSelectElement, GlassSelectEvent, GlassSelectOption, GlassSelectProps,
    glass_select,
};
pub use components::slide_to_confirm::{
    GlassSlideToConfirm, GlassSlideToConfirmElement, GlassSlideToConfirmEvent,
    GlassSlideToConfirmProps, glass_slide_to_confirm,
};
pub use components::slider::{
    GlassSlider, GlassSliderElement, GlassSliderEvent, GlassSliderProps, glass_slider,
    snap_slider_value,
};
pub use components::sweep::{
    GlassSweep, GlassSweepDirection, GlassSweepElement, GlassSweepEvent, GlassSweepProps,
    glass_sweep,
};
pub use components::switch::{
    GlassSwitch, GlassSwitchElement, GlassSwitchEvent, GlassSwitchProps, glass_switch,
};
pub use components::tabs::{
    GlassTabOption, GlassTabs, GlassTabsElement, GlassTabsEvent, GlassTabsProps, glass_tabs,
};
pub use components::toast::{
    GlassToastItem, GlassToastVariant, GlassToaster, GlassToasterElement, GlassToasterEvent,
    GlassToasterProps, glass_toaster,
};
pub use icon::{GlassIcon, glass_icon, glass_icon_colored};
pub use layer::{
    GlassAnimatedUniforms, GlassDynamicState, GlassLayer, GlassLayerElement, GlassLayerProps,
    GlassSurfaceConfig, glass_layer, glass_surface,
};
pub use physics::{
    PullDisplacement, SpringConfig, SpringState, animate_spring, animate_timing, compute_pull,
    current_glass_tempo, lerp, set_glass_tempo, smoothstep,
};
pub use shader::{
    GATHER_WGSL, LENS_WGSL, SWEEP_WGSL, compile_gather_shader, compile_lens_shader,
    compile_sweep_shader, gather_shader, lens_shader, sweep_shader,
};
pub use state::{Controllable, OpenContext};
pub use tokens::{
    DARK_PALETTE, GlassMaterial, GlassOptics, GlassPalette, GlassSize, GlassTempo, LIGHT_PALETTE,
    accent_blue, current_palette, tempo_orange,
};

/// Registers all Liquid Glass components for TSX and Rust NSH applications.
#[native_module("nsh-liquidglass")]
fn native(registry: &mut Registry) {
    registry.register::<GlassLayer>();
    components::register(registry);
}
