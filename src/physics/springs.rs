//! Upstream Liquid Glass spring presets (`SPRINGS` in `engine.ts`).

use super::SpringConfig;

/// Press scale spring (`omega = 16, zeta = 0.6`).
pub const PRESS: SpringConfig = SpringConfig::new(16.0, 0.6);
/// Horizontal hover wobble (`omega = 17, zeta = 0.42`, out-of-phase with Y).
pub const HOVER_X: SpringConfig = SpringConfig::new(17.0, 0.42);
/// Vertical hover wobble (`omega = 12, zeta = 0.34`, out-of-phase with X).
pub const HOVER_Y: SpringConfig = SpringConfig::new(12.0, 0.34);
/// Droplet separation spring (`omega = 5, zeta = 0.72`).
pub const DROPLET_OUT: SpringConfig = SpringConfig::new(5.0, 0.72);
/// Droplet merge spring (`omega = 13, zeta = 0.7`).
pub const DROPLET_IN: SpringConfig = SpringConfig::new(13.0, 0.7);
/// Chain bud body recoil (`omega = 9, zeta = 0.6`).
pub const BUD_BODY: SpringConfig = SpringConfig::new(9.0, 0.6);
/// Chain bud separation (`omega = 10.8, zeta = 0.75`).
pub const BUD_OUT: SpringConfig = SpringConfig::new(10.8, 0.75);
/// Chain bud collapse (`omega = 31.46, zeta = 1.0`).
pub const BUD_IN: SpringConfig = SpringConfig::new(31.46, 1.0);
/// Tab lens slide (`omega = 14, zeta = 0.75`).
pub const SLIDE: SpringConfig = SpringConfig::new(14.0, 0.75);
/// Active drag tracking (`omega = 40, zeta = 0.999`).
pub const DRAG: SpringConfig = SpringConfig::new(40.0, 0.999);
/// Popup stretch snap (`omega = 5.6, zeta = 0.78`).
pub const GOOEY_SNAP: SpringConfig = SpringConfig::new(5.6, 0.78);
/// Morph popup primary axis (`omega = 30, zeta = 1.0`).
pub const MORPH_OPEN: SpringConfig = SpringConfig::new(30.0, 1.0);
/// Morph popup cross axis (`omega = 16, zeta = 0.58`).
pub const MORPH_CROSS: SpringConfig = SpringConfig::new(16.0, 0.58);
/// Toast arrival spring (`omega = 16, zeta = 0.6`, matching stiffness 256 / damping 19.2).
pub const TOAST_ARRIVE: SpringConfig = SpringConfig::new(16.0, 0.6);
