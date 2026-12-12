//! Cross-platform 120fps Liquid Glass UI component library for Native Shell (NSH).
//!
//! Built directly on `nsh-core`'s native WGSL shader pipeline (`sample_backdrop`) and
//! `nsh-base`'s headless accessibility primitives with zero platform-specific dependencies.

pub mod cn;
pub mod icon;
pub mod layer;
pub mod physics;
pub mod shader;
pub mod state;
pub mod tokens;

#[cfg(test)]
mod tests;

use nsh_core::prelude::*;

pub use icon::{GlassIcon, glass_icon, glass_icon_colored};
pub use layer::{
    GlassDynamicState, GlassLayer, GlassLayerElement, GlassLayerProps, GlassSurfaceConfig,
    glass_layer, glass_surface,
};
pub use physics::{PullDisplacement, SpringConfig, SpringState, compute_pull, lerp, smoothstep};
pub use shader::{
    GATHER_WGSL, LENS_WGSL, SWEEP_WGSL, compile_gather_shader, compile_lens_shader,
    compile_sweep_shader,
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
}
