# Liquid Glass Design & Architecture

## Optical Engine

`nsh-liquidglass` renders glass optics directly in WGSL on NSH's native GPU pipeline (`wgpu` / Metal / Vulkan / WebGL2):

- **`LENS_WGSL` (288-byte uniform buffer, `animated() == false`)**:
  - Rounded-box SDF with up to 4 smooth-union droplets (`drop0..drop3`) and an optional neck-pinched blob (`blob`, `blob_shape`).
  - Bevel height field `t = pow(-d / bevel, 1 / 1.4)`, `h = sqrt(1 - (1 - t)^2)` and finite-difference surface normal.
  - Three optical modes (`GlassOptics`):
    - `Edge`: edge-bevel refraction (`bend_curve = 1.6`, `edge_band = 0.35`) with RGB chromatic dispersion (`split = dispersion * 0.35`).
    - `Bezel`: curved dome refraction with 7-tap weighted RGB dispersion and diagonal specular rim shine (`bezel_shine`).
    - `Radial`: clamped inward rim pull with 32-tap golden-angle Gaussian frost (`frosted_radial`).
  - sRGB darkening `dim(k) = pow(k, 1 / 2.2)`, top reflection, three-band inner shading, Fresnel (`pow(1 - normal.z, 6)`), studio/cursor rim highlight, luminance-preserving press glow, pointer light, warm bottom caustic, hairline border, and soft dual-offset drop shadow.
- **`GATHER_WGSL`**: Transient page-gather and ripple screen effect mounted only during active toast arrival pulses.
- **`SWEEP_WGSL`**: Transient full-screen cosine-palette sweep transition mounted only while `active == true`.

## Component & Layout Rules

1. **Zero-padding shader host**: The outer `view().relative()` that mounts `glass_shader_backdrop(...)` carries no padding. The shader expands symmetrically by `-overflow` on all four sides (`top/bottom/left/right`) so drop shadows and outer refraction never clip while the SDF glass edge aligns 1:1 with the component's border box. Content padding lives on the inner sibling `view()`.
2. **Behavior via `nsh-base`**: Focus management, keyboard navigation, Escape dismissal, popup placement, and accessibility roles are delegated to `nsh-base` (`button`, `input`, `select`, `popover`, `menu`, `dialog`).
3. **Controlled & uncontrolled parity**: Stateful controls accept optional controlled props (`value`, `checked`, `open`) alongside `default_*` props via `Controllable<T>`.
4. **Transient screen effects**: `screen_effect()` is strictly guarded by `when(move || active.get(), ...)` so resting surfaces never intercept or re-composite the window.

## Testing Trophy

| Layer | Scope | Command |
| --- | --- | --- |
| Static Analysis | `rustfmt`, `clippy -D warnings` (`unsafe_code = "forbid"`), `ast-grep`, `cargo-deny`, `rumdl`, `lychee`, `typos` | `mise run check && mise run audit` |
| Unit & Property | WGSL `naga` validation, uniform bounds, `proptest` spring/pull/smoothstep invariants, SVG & Tailwind class checks | `mise run test` |
| Integration | All 23 components exercised end-to-end on `nsh_testing::Headless` | `mise run test` |
| Performance | Release 120fps benchmark (shader compile, 23-component mount, 120-frame rapid state updates) | `cargo test --release --test perf_benchmark -- --nocapture` |
| Real GPU E2E & Visual | Real macOS Metal window interactions (`Button`, `Card`, `Tabs`, `Switch`, `Slider`, `Select`, `Popover`, `Dialog`) with Light & Dark screenshots | `cd examples/website && nsh test --target macos` |
