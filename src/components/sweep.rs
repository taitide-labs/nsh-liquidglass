//! `GlassSweep` — transient full-screen liquid sweep transition (`SWEEP_WGSL`).

use nsh_core::prelude::*;

use crate::shader::sweep_shader;

/// Direction of a [`GlassSweep`] transition.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Hash, PropEnum)]
#[non_exhaustive]
pub enum GlassSweepDirection {
    /// Sweeps from top to bottom.
    #[default]
    Top,
    /// Sweeps from bottom to top.
    Bottom,
    /// Sweeps from left to right.
    Left,
    /// Sweeps from right to left.
    Right,
}

impl GlassSweepDirection {
    /// Unit direction vector passed to `SWEEP_WGSL`.
    #[must_use]
    pub const fn vector(self) -> [f32; 2] {
        match self {
            Self::Top => [0.0, 1.0],
            Self::Bottom => [0.0, -1.0],
            Self::Left => [1.0, 0.0],
            Self::Right => [-1.0, 0.0],
        }
    }
}

/// Props for [`GlassSweep`].
#[derive(Clone, PartialEq, Props)]
pub struct GlassSweepProps {
    /// Whether the sweep overlay is currently active (`false` at rest — mounts nothing).
    #[prop(default = false)]
    pub active: Prop<bool>,
    /// Normalized sweep progress (`0.0..=1.0`).
    #[prop(default = 0.0)]
    pub progress: Prop<f32>,
    /// Sweep travel direction.
    #[prop(default)]
    pub direction: Prop<GlassSweepDirection>,
}

/// Full-screen liquid sweep transition. Mounts `screen_effect()` strictly while `active` is `true`.
#[component]
pub fn GlassSweep(props: GlassSweepProps) -> impl IntoElement {
    let active = props.active;
    let progress = props.progress;
    let direction = props.direction;

    when(
        move || active.get(),
        move || {
            sweep_shader()
                .map(|sh| {
                    screen_effect()
                        .source(sh)
                        .uniform("sweep", move || {
                            let d = direction.get().vector();
                            [d[0], d[1], progress.get().clamp(0.0, 1.0), 0.22]
                        })
                        .uniform("palette_a", move || {
                            if dark() {
                                [0.16_f32, 0.22, 0.34, 0.9]
                            } else {
                                [0.84_f32, 0.89, 0.96, 0.9]
                            }
                        })
                        .uniform("palette_b", [0.18_f32, 0.24, 0.30, 0.75])
                        .into_element()
                })
                .unwrap_or_else(|| view().into_element())
        },
    )
}
