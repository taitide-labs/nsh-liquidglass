# nsh-liquidglass

Cross-platform 120fps Liquid Glass UI component library for [Native Shell (NSH)](https://nsh.dev), built natively in Rust with WGSL GPU shaders and `nsh-base` accessibility primitives.

- **Direct GPU backdrop refraction**: Samples the live framebuffer via NSH's `sample_backdrop(uv)` — zero DOM snapshots, zero CPU-to-GPU texture uploads, and zero extra WebGL contexts.
- **Zero idle GPU polling**: All optical shaders (`LENS_WGSL`, `GATHER_WGSL`, `SWEEP_WGSL`) compile once through `naga` with `animated() == false` and a 288-byte uniform buffer.
- **Dual Rust & TSX support**: Every component is exported via `#[native_module("nsh-liquidglass")]` with `#[derive(JsObject)]` data types and `#[non_exhaustive]` `PropEnum` variants.
- **Cross-platform**: Zero OS-specific crate dependencies; runs on macOS, iOS, Android, Linux, Windows, and Web.

## Quick Start

Add `nsh-liquidglass` to a Rust NSH project:

```toml
[dependencies]
nsh-liquidglass = "0.1"
```

```rust
use nsh_core::prelude::*;
use nsh_liquidglass::{GlassIcon, glass_button_with, glass_card};

#[component]
pub fn PlayerCard() -> impl IntoElement {
    glass_card().radius(24.0).blur(3.5).child(
        glass_button_with("Play")
            .icon(GlassIcon::Play)
            .clear()
            .lg()
            .on_press(|| {}),
    )
}
```

Run the interactive showcase locally:

```sh
mise run website
```

## Components

| Category | Components |
| --- | --- |
| Core & Surfaces | `GlassLayer`, `GlassButton`, `GlassCard`, `GlassBadge`, `GlassCounter` |
| Controls | `GlassTabs`, `GlassSwitch`, `GlassSlider`, `GlassCheckbox`, `GlassSlideToConfirm` |
| Droplets & Inputs | `GlassActionButton`, `GlassButtonGroup`, `GlassInput`, `GlassSearch` |
| Popups & Menus | `GlassSelect`, `GlassDropdownMenu`, `GlassPopover`, `GlassMenu` |
| Overlays & Motion | `GlassDialog`, `GlassAccordion`, `GlassToaster`, `GlassDateReel`, `GlassCarousel`, `GlassSweep` |

## Verification

```sh
mise run check
mise run test
mise run audit
```

See [DESIGN.md](DESIGN.md) for the optical architecture, shader uniform contract, and Testing Trophy verification workflow.
