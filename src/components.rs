//! All 22 Liquid Glass UI components and module registration.

pub mod accordion;
pub mod action_button;
pub mod badge;
pub mod button;
pub mod button_group;
pub mod card;
pub mod carousel;
pub mod checkbox;
pub mod counter;
pub mod date_reel;
pub mod dialog;
pub mod dropdown_menu;
pub mod input;
pub mod menu;
pub mod popover;
pub mod search;
pub mod select;
pub mod slide_to_confirm;
pub mod slider;
pub mod sweep;
pub mod switch;
pub mod tabs;
pub mod toast;

use nsh_core::prelude::*;

/// Registers every Liquid Glass component in the NSH native module registry.
pub(crate) fn register(registry: &mut Registry) {
    registry.register::<accordion::GlassAccordion>();
    registry.register::<action_button::GlassActionButton>();
    registry.register::<badge::GlassBadge>();
    registry.register::<button::GlassButton>();
    registry.register::<button_group::GlassButtonGroup>();
    registry.register::<card::GlassCard>();
    registry.register::<carousel::GlassCarousel>();
    registry.register::<checkbox::GlassCheckbox>();
    registry.register::<counter::GlassCounter>();
    registry.register::<date_reel::GlassDateReel>();
    registry.register::<dialog::GlassDialog>();
    registry.register::<dropdown_menu::GlassDropdownMenu>();
    registry.register::<input::GlassInput>();
    registry.register::<menu::GlassMenu>();
    registry.register::<popover::GlassPopover>();
    registry.register::<search::GlassSearch>();
    registry.register::<select::GlassSelect>();
    registry.register::<slide_to_confirm::GlassSlideToConfirm>();
    registry.register::<slider::GlassSlider>();
    registry.register::<sweep::GlassSweep>();
    registry.register::<switch::GlassSwitch>();
    registry.register::<tabs::GlassTabs>();
    registry.register::<toast::GlassToaster>();
}
