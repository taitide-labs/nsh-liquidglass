//! Semantic optical tokens, surface palettes, and public variant enums.

use nsh_base::theme;
use nsh_core::prelude::*;

/// Glass material mode: clear refracting glass or tinted frosted glass.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Hash, PropEnum)]
#[non_exhaustive]
pub enum GlassMaterial {
    /// Transparent optical glass that refracts the live backdrop behind it.
    #[default]
    Clear,
    /// Tinted translucent glass carrying a foreground tint color.
    Tinted,
}

/// Component size scale aligned with Liquid Glass UI.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Hash, PropEnum)]
#[non_exhaustive]
pub enum GlassSize {
    /// Compact control size (32pt buttons, 28pt tabs, 22pt switch).
    Sm,
    /// Default balanced control size (40pt buttons, 32pt tabs, 28pt switch).
    #[default]
    Md,
    /// Prominent control size (48pt buttons, 40pt tabs, 36pt switch).
    Lg,
    /// Hero control size (64pt buttons, 96pt slide-to-confirm).
    Xl,
}

/// Motion tempo preset for springs and popup transitions.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Hash, PropEnum)]
#[non_exhaustive]
pub enum GlassTempo {
    /// Standard fluid Liquid Glass spring timings.
    #[default]
    Default,
    /// Snappier timings (250ms open / 200ms close) for high-frequency UIs.
    Quick,
}

impl GlassTempo {
    /// Speed multiplier applied to spring frequencies.
    #[must_use]
    pub const fn speed_scale(self) -> f32 {
        match self {
            Self::Default => 1.0,
            Self::Quick => 1.38,
        }
    }
}

/// Optical refraction model used by the WGSL glass lens shader.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Hash, PropEnum)]
#[non_exhaustive]
pub enum GlassOptics {
    /// Edge bevel refraction with RGB chromatic dispersion (buttons, pills, popups).
    #[default]
    Edge,
    /// Curved bezel dome refraction with 7-tap RGB dispersion (sliders, switches, checkboxes).
    Bezel,
    /// Radial inward rim pull with 32-tap golden-angle frost (cards, dialogs, sheets).
    Radial,
}

impl GlassOptics {
    /// Numeric shader mode uniform (`0.0 = Edge`, `1.0 = Bezel`, `2.0 = Radial`).
    #[must_use]
    pub const fn mode_id(self) -> f32 {
        match self {
            Self::Edge => 0.0,
            Self::Bezel => 1.0,
            Self::Radial => 2.0,
        }
    }
}

/// Resolved RGB optical palette for light or dark appearance.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct GlassPalette {
    /// Underlying page surface color (`#dedfe2` light / `#17181c` dark).
    pub surface: [f32; 3],
    /// Frosted glass resting center fill (`#f9fafc` light / `#2a2c31` dark).
    pub frost_center: [f32; 3],
    /// Frosted glass resting edge fill (`#e2e4e9` light / `#1c1d21` dark).
    pub frost_edge: [f32; 3],
    /// Subtle hairline border color (`#ffffff` light / `#ffffff` dark with lower alpha).
    pub border: [f32; 3],
    /// Hairline border opacity.
    pub border_alpha: f32,
    /// Primary interactive accent (`#3291ff`).
    pub accent: [f32; 3],
    /// Drop shadow opacity intensity.
    pub shadow_strength: f32,
    /// Pointer press highlight opacity (`0.30` light / `0.16` dark).
    pub pointer_light: f32,
    /// Default card frost tint cover (`0.85` light / `0.62` dark).
    pub card_tint: f32,
    /// Rim highlight multiplier.
    pub rim_scale: f32,
}

/// Light-mode optical palette matching upstream Liquid Glass UI tokens.
pub const LIGHT_PALETTE: GlassPalette = GlassPalette {
    surface: [0.871, 0.875, 0.886],
    frost_center: [0.976, 0.980, 0.988],
    frost_edge: [0.886, 0.894, 0.914],
    border: [1.0, 1.0, 1.0],
    border_alpha: 0.55,
    accent: [0.196, 0.569, 1.0],
    shadow_strength: 0.14,
    pointer_light: 0.30,
    card_tint: 0.82,
    rim_scale: 1.0,
};

/// Dark-mode optical palette matching upstream Liquid Glass UI tokens.
pub const DARK_PALETTE: GlassPalette = GlassPalette {
    surface: [0.090, 0.094, 0.110],
    frost_center: [0.165, 0.173, 0.192],
    frost_edge: [0.110, 0.114, 0.129],
    border: [1.0, 1.0, 1.0],
    border_alpha: 0.22,
    accent: [0.196, 0.569, 1.0],
    shadow_strength: 0.34,
    pointer_light: 0.16,
    card_tint: 0.58,
    rim_scale: 0.82,
};

/// Returns the optical palette matching the current NSH color scheme.
#[must_use]
pub fn current_palette() -> GlassPalette {
    if dark() { DARK_PALETTE } else { LIGHT_PALETTE }
}

/// Resolves semantic foreground color from the active NSH theme.
#[must_use]
pub fn foreground_color() -> AdaptiveColor {
    theme().foreground
}

/// Resolves muted foreground color from the active NSH theme.
#[must_use]
pub fn muted_foreground_color() -> AdaptiveColor {
    theme().muted_foreground
}

/// Resolves destructive foreground color from the active NSH theme.
#[must_use]
pub fn destructive_color() -> AdaptiveColor {
    theme().destructive
}

/// Accent blue (`#3291FF`) used for active tracks in Slider and Switch.
#[must_use]
pub const fn accent_blue() -> Hsla {
    hsla(212.0 / 360.0, 1.0, 0.60, 1.0)
}

/// Quick tempo toggle orange (`#FF9500`) used in official docs controls.
#[must_use]
pub const fn tempo_orange() -> Hsla {
    hsla(35.0 / 360.0, 1.0, 0.50, 1.0)
}
