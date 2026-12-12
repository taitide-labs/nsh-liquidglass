//! Analytical damped spring physics, rubber-band pull, and Liquid Glass motion presets.

use std::sync::atomic::{AtomicBool, Ordering};

use nsh_core::{
    animation::Easing,
    element::{AnimatedValue, Spring, reduce_motion},
};

use crate::tokens::GlassTempo;

static QUICK_TEMPO: AtomicBool = AtomicBool::new(false);

/// Sets the global Liquid Glass motion tempo (`Normal` or `Quick`).
pub fn set_glass_tempo(tempo: GlassTempo) {
    QUICK_TEMPO.store(matches!(tempo, GlassTempo::Quick), Ordering::Relaxed);
}

/// Returns the active global Liquid Glass motion tempo.
#[must_use]
pub fn current_glass_tempo() -> GlassTempo {
    if QUICK_TEMPO.load(Ordering::Relaxed) {
        GlassTempo::Quick
    } else {
        GlassTempo::Default
    }
}

/// Spring parameters: natural angular frequency `omega` (rad/s) and damping ratio `zeta`.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct SpringConfig {
    /// Angular frequency in rad/s (higher is faster).
    pub omega: f32,
    /// Damping ratio (`< 1.0` underdamped bounce, `>= 1.0` critically damped).
    pub zeta: f32,
}

impl SpringConfig {
    /// Creates a spring configuration from angular frequency and damping ratio.
    #[must_use]
    pub const fn new(omega: f32, zeta: f32) -> Self {
        Self { omega, zeta }
    }

    /// Returns a spring scaled by the active [`GlassTempo`].
    #[must_use]
    pub fn with_tempo(self, tempo: GlassTempo) -> Self {
        Self {
            omega: self.omega * tempo.speed_scale(),
            zeta: self.zeta,
        }
    }

    /// Converts this analytical spring into a native 120fps NSH UI-thread [`Spring`].
    #[must_use]
    pub fn to_nsh_spring(self, velocity: Option<f32>) -> Spring {
        let scaled = self.with_tempo(current_glass_tempo());
        let omega = scaled.omega.max(0.01);
        let zeta = scaled.zeta.max(0.01);
        Spring {
            stiffness: omega * omega,
            damping: 2.0 * zeta * omega,
            mass: 1.0,
            velocity,
            frame_rate: None,
        }
    }
}

/// Drives an [`AnimatedValue`] with a native UI-thread spring, honoring `reduce_motion` and tempo.
pub fn animate_spring(
    av: &AnimatedValue,
    target: f32,
    config: SpringConfig,
    velocity: Option<f32>,
) {
    if reduce_motion() {
        av.set(target);
    } else {
        let _end = av.spring(target, config.to_nsh_spring(velocity));
    }
}

/// Drives an [`AnimatedValue`] with a native UI-thread timing curve, honoring `reduce_motion` and tempo.
pub fn animate_timing(av: &AnimatedValue, target: f32, ms: f32, easing: Easing) {
    if reduce_motion() {
        av.set(target);
    } else {
        let scaled_ms = ms / current_glass_tempo().speed_scale();
        let _end = av.timing(target, scaled_ms, easing);
    }
}

/// Mutable spring state holding position `x` and velocity `v`.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct SpringState {
    /// Current position.
    pub x: f32,
    /// Current velocity.
    pub v: f32,
}

impl SpringState {
    /// Creates a spring resting at `initial`.
    #[must_use]
    pub const fn settled(initial: f32) -> Self {
        Self { x: initial, v: 0.0 }
    }

    /// Advances the spring analytically by `dt` seconds toward `target`.
    ///
    /// Returns `true` while still moving, `false` once settled at `target`.
    pub fn step(&mut self, target: f32, config: SpringConfig, dt: f32) -> bool {
        if !dt.is_finite() || dt <= 0.0 {
            return (self.x - target).abs() > 5e-4 || self.v.abs() > 0.005;
        }
        let d = self.x - target;
        let omega = config.omega.max(0.01);
        let zeta = config.zeta.max(0.01);

        if zeta > 0.9995 {
            let b = self.v + omega * d;
            let e = (-omega * dt).exp();
            self.x = target + (d + b * dt) * e;
            self.v = (self.v - omega * b * dt) * e;
        } else {
            let wd = omega * (1.0 - zeta * zeta).sqrt();
            let b = (self.v + zeta * omega * d) / wd;
            let e = (-zeta * omega * dt).exp();
            let (sin_w, cos_w) = (wd * dt).sin_cos();
            let x = (d * cos_w + b * sin_w) * e;
            self.x = target + x;
            self.v = e * wd * (b * cos_w - d * sin_w) - zeta * omega * x;
        }

        let scale = target.abs().max(1.0);
        let settled = (self.x - target).abs() < 5e-4 * scale && self.v.abs() < 0.005 * scale;
        if settled {
            self.x = target;
            self.v = 0.0;
        }
        !settled
    }

    /// Snaps immediately to `target` (used when reduced motion is enabled).
    pub fn snap(&mut self, target: f32) {
        self.x = target;
        self.v = 0.0;
    }
}

/// Upstream Liquid Glass spring presets (`SPRINGS` in `engine.ts`).
pub mod springs;

/// Rubber-band drag displacement and area-preserving liquid stretch (`PULL` in `engine.ts`).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct PullDisplacement {
    /// Clamped horizontal translation in points.
    pub tx: f32,
    /// Clamped vertical translation in points.
    pub ty: f32,
    /// Horizontal stretch factor (`>= 0.88`, `<= 1.20`).
    pub sx: f32,
    /// Vertical stretch factor (`>= 0.88`, `<= 1.20`).
    pub sy: f32,
}

impl Default for PullDisplacement {
    fn default() -> Self {
        Self {
            tx: 0.0,
            ty: 0.0,
            sx: 1.0,
            sy: 1.0,
        }
    }
}

/// Computes rubber-band pull offset and area-preserving squash/stretch for a control.
#[must_use]
pub fn compute_pull(dx: f32, dy: f32, width: f32, height: f32) -> PullDisplacement {
    let size = width.min(height).max(1.0);
    let is_small = size <= 72.0;
    let reach = if is_small {
        4.0 + 0.15 * size
    } else {
        (3.0 + 0.04 * size).min(10.0)
    };
    let max_stretch = if is_small { 0.20 } else { 0.12 };

    let dist = dx.hypot(dy);
    if dist < 1e-4 {
        return PullDisplacement::default();
    }

    let resisted = reach * (1.0 - (-dist * 0.55 / reach).exp());
    let dir_x = dx / dist;
    let dir_y = dy / dist;
    let tx = dir_x * resisted;
    let ty = dir_y * resisted;

    let pull_ratio = (resisted / reach).clamp(0.0, 1.0);
    let axis_x = dir_x.abs();
    let axis_y = dir_y.abs();
    let stretch = 1.0 + max_stretch * pull_ratio;
    let inv_stretch = 1.0 / stretch.sqrt();

    let sx = 1.0 + (stretch - 1.0) * axis_x + (inv_stretch - 1.0) * axis_y;
    let sy = 1.0 + (stretch - 1.0) * axis_y + (inv_stretch - 1.0) * axis_x;

    PullDisplacement { tx, ty, sx, sy }
}

/// Linear interpolation.
#[must_use]
pub fn lerp(a: f32, b: f32, t: f32) -> f32 {
    a + (b - a) * t
}

/// Cubic Hermite smoothstep matching GLSL/WGSL `smoothstep(edge0, edge1, x)`.
#[must_use]
pub fn smoothstep(edge0: f32, edge1: f32, x: f32) -> f32 {
    let span = edge1 - edge0;
    if span.abs() < 1e-6 {
        return if x >= edge1 { 1.0 } else { 0.0 };
    }
    let t = ((x - edge0) / span).clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}
