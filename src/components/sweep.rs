//! `GlassSweep` — transient full-screen 120fps liquid sweep transition (`SWEEP_WGSL`).

use nsh_core::{
    animation::Easing,
    element::{Timing, after_render, reduce_motion},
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
    /// Duration of the wave sweep in milliseconds (`900.0` default).
    #[prop(default = 900.0)]
    pub duration_ms: Prop<f32>,
    /// Use upstream payment green wave palette (`#009646`, `#35ba00`, `#8ceb5a`).
    #[prop(default = false)]
    pub green: Prop<bool>,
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
    let use_green = props.green.get_untracked();
    let wave_av = animated_value(0.0);

    when(
        move || active.get(),
        move || {
            wave_av.set(0.0);
            after_render(move || {
                if !active.get_untracked() {
                    return;
                }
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
            });

            sweep_shader()
                .map(|sh| {
                    screen_effect()
                        .source(sh)
                        .uniform("sweep", move || {
                            let d = direction.get().vector();
                            [d[0], d[1], progress.get().clamp(0.0, 1.0), 0.28]
                        })
                        .uniform("palette_a", move || {
                            if use_green {
                                [0.16_f32, 0.72, 0.24, 1.0]
                            } else if dark() {
                                [0.18_f32, 0.28, 0.48, 1.0]
                            } else {
                                [0.76_f32, 0.86, 0.98, 1.0]
                            }
                        })
                        .uniform("palette_b", move || {
                            if use_green {
                                [0.18_f32, 0.36, 0.14, 0.95]
                            } else {
                                [0.22_f32, 0.30, 0.42, 0.90]
                            }
                        })
                        .uniform("progress", &wave_av)
                        .into_element()
                })
                .unwrap_or_else(|| view().into_element())
        },
    )
}
