//! `GlassSweep` — transient full-screen 120fps liquid sweep transition (`SWEEP_WGSL`).

use nsh_core::{
    animation::Easing,
    element::{Timing, reduce_motion},
    prelude::*,
};

use crate::physics::current_glass_tempo;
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
    /// Optional manual progress override (`0.0` runs the native 120fps wave `0.0 -> 1.0`).
    #[prop(default = 0.0)]
    pub progress: Prop<f32>,
    /// Sweep travel direction.
    #[prop(default)]
    pub direction: Prop<GlassSweepDirection>,
    /// Duration of the wave sweep in milliseconds (`850.0` default).
    #[prop(default = 850.0)]
    pub duration_ms: Prop<f32>,
}

/// Events emitted by [`GlassSweep`].
#[derive(Event)]
pub enum GlassSweepEvent {
    /// Emitted once the wave sweep completes `0.0 -> 1.0`.
    Complete,
}

/// Full-screen liquid sweep transition driven natively at 120fps by `AnimatedValue`.
#[component]
pub fn GlassSweep(props: GlassSweepProps, cx: Scope<GlassSweepEvent>) -> impl IntoElement {
    let active = props.active;
    let progress = props.progress;
    let direction = props.direction;
    let duration_ms = props.duration_ms.get_untracked().max(120.0);

    when(
        move || active.get(),
        move || {
            let wave_av = animated_value(0.0);
            if reduce_motion() {
                wave_av.set(1.0);
                cx.emit(GlassSweepEvent::Complete);
            } else {
                let ms = duration_ms / current_glass_tempo().speed_scale();
                let end = wave_av.timing_with(1.0, Timing::new(ms, Easing::EaseInOut));
                spawn(async move {
                    let _ = end.await;
                    cx.emit(GlassSweepEvent::Complete);
                });
            }

            sweep_shader()
                .map(|sh| {
                    screen_effect()
                        .source(sh)
                        .uniform("sweep", move || {
                            let d = direction.get().vector();
                            [d[0], d[1], progress.get().clamp(0.0, 1.0), 0.24]
                        })
                        .uniform("palette_a", move || {
                            if dark() {
                                [0.16_f32, 0.22, 0.34, 0.9]
                            } else {
                                [0.84_f32, 0.89, 0.96, 0.9]
                            }
                        })
                        .uniform("palette_b", [0.18_f32, 0.24, 0.30, 0.78])
                        .uniform("progress", &wave_av)
                        .into_element()
                })
                .unwrap_or_else(|| view().into_element())
        },
    )
}
