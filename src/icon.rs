//! Embedded monochrome SVG icon primitives rendered via `ImageSrc::svg_markup`.

use nsh_core::element::ImageSrc;
use nsh_core::prelude::*;

/// Named monochrome vector icons used across Liquid Glass components and demos.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PropEnum)]
#[non_exhaustive]
pub enum GlassIcon {
    /// Play triangle.
    Play,
    /// Pause bars.
    Pause,
    /// Right arrow.
    ArrowRight,
    /// Left arrow.
    ArrowLeft,
    /// Up arrow.
    ArrowUp,
    /// Right chevron.
    ChevronRight,
    /// Down chevron.
    ChevronDown,
    /// Left chevron.
    ChevronLeft,
    /// Checkmark.
    Check,
    /// Close cross.
    Close,
    /// Magnifying glass.
    Search,
    /// Light theme sun.
    Sun,
    /// Dark theme moon.
    Moon,
    /// Plus sign.
    Plus,
    /// Minus sign.
    Minus,
    /// Sparkles.
    Sparkles,
    /// Notification bell.
    Bell,
    /// Sliders / tune.
    Sliders,
    /// Calendar.
    Calendar,
    /// Weather cloud.
    Cloud,
    /// Copy clipboard.
    Copy,
    /// External link.
    ExternalLink,
    /// Hamburger menu.
    Menu,
    /// Volume high.
    VolumeHigh,
    /// Volume muted.
    VolumeMute,
    /// Info circle.
    Info,
    /// Warning triangle.
    Warning,
    /// Layers stack.
    Layers,
    /// Heart.
    Heart,
    /// Share arrow.
    Share,
    /// Trash bin.
    Trash,
    /// Pencil edit.
    Edit,
    /// Folder.
    Folder,
    /// Document file.
    File,
    /// Gear settings.
    Settings,
    /// Home.
    Home,
    /// User avatar.
    User,
    /// Star.
    Star,
}

impl GlassIcon {
    /// Returns the SVG inner path markup on a `24x24` viewBox.
    #[must_use]
    pub const fn paths(self) -> &'static str {
        match self {
            Self::Play => {
                r#"<polygon points="7 5 19 12 7 19 7 5" fill="currentColor" stroke="currentColor" stroke-width="1.5" stroke-linejoin="round"/>"#
            }
            Self::Pause => {
                r#"<rect x="6" y="5" width="4" height="14" rx="1" fill="currentColor"/><rect x="14" y="5" width="4" height="14" rx="1" fill="currentColor"/>"#
            }
            Self::ArrowRight => r#"<path d="M5 12h14"/><path d="m13 6 6 6-6 6"/>"#,
            Self::ArrowLeft => r#"<path d="M19 12H5"/><path d="m11 18-6-6 6-6"/>"#,
            Self::ArrowUp => r#"<path d="M12 19V5"/><path d="m6 11 6-6 6 6"/>"#,
            Self::ChevronRight => r#"<path d="m9 6 6 6-6 6"/>"#,
            Self::ChevronDown => r#"<path d="m6 9 6 6 6-6"/>"#,
            Self::ChevronLeft => r#"<path d="m15 18-6-6 6-6"/>"#,
            Self::Check => r#"<path d="M5 12.5 9.5 17 19 7.5"/>"#,
            Self::Close => r#"<path d="M18 6 6 18"/><path d="m6 6 12 12"/>"#,
            Self::Search => r#"<circle cx="11" cy="11" r="7"/><path d="m20 20-3.5-3.5"/>"#,
            Self::Sun => {
                r#"<circle cx="12" cy="12" r="4"/><path d="M12 2v2"/><path d="M12 20v2"/><path d="m4.93 4.93 1.41 1.41"/><path d="m17.66 17.66 1.41 1.41"/><path d="M2 12h2"/><path d="M20 12h2"/><path d="m6.34 17.66-1.41 1.41"/><path d="m19.07 4.93-1.41 1.41"/>"#
            }
            Self::Moon => r#"<path d="M12 3a6 6 0 0 0 9 9 9 9 0 1 1-9-9Z"/>"#,
            Self::Plus => r#"<path d="M12 5v14"/><path d="M5 12h14"/>"#,
            Self::Minus => r#"<path d="M5 12h14"/>"#,
            Self::Sparkles => {
                r#"<path d="m12 3 1.8 5.2L19 10l-5.2 1.8L12 17l-1.8-5.2L5 10l5.2-1.8L12 3Z"/>"#
            }
            Self::Bell => {
                r#"<path d="M6 8a6 6 0 0 1 12 0c0 7 3 9 3 9H3s3-2 3-9"/><path d="M10.3 21a1.94 1.94 0 0 0 3.4 0"/>"#
            }
            Self::Sliders => {
                r#"<path d="M4 21v-7"/><path d="M4 10V3"/><path d="M12 21v-9"/><path d="M12 8V3"/><path d="M20 21v-5"/><path d="M20 12V3"/><path d="M2 14h4"/><path d="M10 8h4"/><path d="M18 16h4"/>"#
            }
            Self::Calendar => {
                r#"<rect x="3" y="4" width="18" height="18" rx="2"/><path d="M16 2v4"/><path d="M8 2v4"/><path d="M3 10h18"/>"#
            }
            Self::Cloud => r#"<path d="M17.5 19H9a7 7 0 1 1 6.71-9h1.79a4.5 4.5 0 1 1 0 9Z"/>"#,
            Self::Copy => {
                r#"<rect x="9" y="9" width="11" height="11" rx="2"/><path d="M5 15H4a2 2 0 0 1-2-2V4a2 2 0 0 1 2-2h9a2 2 0 0 1 2 2v1"/>"#
            }
            Self::ExternalLink => {
                r#"<path d="M15 3h6v6"/><path d="M10 14 21 3"/><path d="M18 13v6a2 2 0 0 1-2 2H5a2 2 0 0 1-2-2V8a2 2 0 0 1 2-2h6"/>"#
            }
            Self::Menu => r#"<path d="M4 6h16"/><path d="M4 12h16"/><path d="M4 18h16"/>"#,
            Self::VolumeHigh => {
                r#"<polygon points="11 5 6 9 2 9 2 15 6 15 11 19 11 5"/><path d="M15.54 8.46a5 5 0 0 1 0 7.07"/><path d="M19.07 4.93a10 10 0 0 1 0 14.14"/>"#
            }
            Self::VolumeMute => {
                r#"<polygon points="11 5 6 9 2 9 2 15 6 15 11 19 11 5"/><path d="m22 9-6 6"/><path d="m16 9 6 6"/>"#
            }
            Self::Info => {
                r#"<circle cx="12" cy="12" r="9"/><path d="M12 16v-4"/><path d="M12 8h.01"/>"#
            }
            Self::Warning => {
                r#"<path d="m12 3 9 16H3L12 3Z"/><path d="M12 10v4"/><path d="M12 17h.01"/>"#
            }
            Self::Layers => {
                r#"<polygon points="12 2 2 7 12 12 22 7 12 2"/><polyline points="2 12 12 17 22 12"/><polyline points="2 17 12 22 22 17"/>"#
            }
            Self::Heart => {
                r#"<path d="M19 14c1.49-1.46 3-3.21 3-5.5A5.5 5.5 0 0 0 16.5 3c-1.76 0-3 .5-4.5 2-1.5-1.5-2.74-2-4.5-2A5.5 5.5 0 0 0 2 8.5c0 2.3 1.5 4.05 3 5.5l7 7Z"/>"#
            }
            Self::Share => {
                r#"<path d="M4 12v8a2 2 0 0 0 2 2h12a2 2 0 0 0 2-2v-8"/><polyline points="16 6 12 2 8 6"/><line x1="12" x2="12" y1="2" y2="15"/>"#
            }
            Self::Trash => {
                r#"<path d="M3 6h18"/><path d="M19 6v14a2 2 0 0 1-2 2H7a2 2 0 0 1-2-2V6"/><path d="M8 6V4a2 2 0 0 1 2-2h4a2 2 0 0 1 2 2v2"/>"#
            }
            Self::Edit => r#"<path d="M17 3a2.85 2.83 0 1 1 4 4L7.5 20.5 2 22l1.5-5.5Z"/>"#,
            Self::Folder => {
                r#"<path d="M4 20h16a2 2 0 0 0 2-2V8a2 2 0 0 0-2-2h-7.93a2 2 0 0 1-1.66-.9l-.82-1.2A2 2 0 0 0 7.93 3H4a2 2 0 0 0-2 2v13c0 1.1.9 2 2 2Z"/>"#
            }
            Self::File => {
                r#"<path d="M14 2H6a2 2 0 0 0-2 2v16a2 2 0 0 0 2 2h12a2 2 0 0 0 2-2V8Z"/><polyline points="14 2 14 8 20 8"/>"#
            }
            Self::Settings => {
                r#"<circle cx="12" cy="12" r="3"/><path d="M19.4 15a1.65 1.65 0 0 0 .33 1.82l.06.06a2 2 0 1 1-2.83 2.83l-.06-.06a1.65 1.65 0 0 0-1.82-.33 1.65 1.65 0 0 0-1 1.51V21a2 2 0 1 1-4 0v-.09A1.65 1.65 0 0 0 9 19.4a1.65 1.65 0 0 0-1.82.33l-.06.06a2 2 0 1 1-2.83-2.83l.06-.06a1.65 1.65 0 0 0 .33-1.82 1.65 1.65 0 0 0-1.51-1H3a2 2 0 1 1 0-4h.09A1.65 1.65 0 0 0 4.6 9a1.65 1.65 0 0 0-.33-1.82l-.06-.06a2 2 0 1 1 2.83-2.83l.06.06a1.65 1.65 0 0 0 1.82.33H9a1.65 1.65 0 0 0 1-1.51V3a2 2 0 1 1 4 0v.09a1.65 1.65 0 0 0 1 1.51 1.65 1.65 0 0 0 1.82-.33l.06-.06a2 2 0 1 1 2.83 2.83l-.06.06a1.65 1.65 0 0 0-.33 1.82V9c.26.6.85 1 1.51 1H21a2 2 0 1 1 0 4h-.09a1.65 1.65 0 0 0-1.51 1Z"/>"#
            }
            Self::Home => {
                r#"<path d="m3 9 9-7 9 7v11a2 2 0 0 1-2 2H5a2 2 0 0 1-2-2z"/><polyline points="9 22 9 12 15 12 15 22"/>"#
            }
            Self::User => {
                r#"<path d="M19 21v-2a4 4 0 0 0-4-4H9a4 4 0 0 0-4 4v2"/><circle cx="12" cy="7" r="4"/>"#
            }
            Self::Star => {
                r#"<polygon points="12 2 15.09 8.26 22 9.27 17 14.14 18.18 21.02 12 17.77 5.82 21.02 7 14.14 2 9.27 8.91 8.26 12 2"/>"#
            }
        }
    }

    /// Builds a complete standalone SVG markup string colored with `stroke_hex`.
    #[must_use]
    pub fn to_svg(self, stroke_hex: &str) -> String {
        format!(
            r#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" fill="none" stroke="{stroke_hex}" stroke-width="1.9" stroke-linecap="round" stroke-linejoin="round" color="{stroke_hex}">{}</svg>"#,
            self.paths()
        )
    }
}

/// Renders an icon at `size_pt` using `ImageSrc::svg_markup` with light/dark adaptive color.
pub fn glass_icon(icon: GlassIcon, size_pt: f32) -> impl IntoElement {
    image(move || {
        let stroke = if dark() { "#f4f4f6" } else { "#18181b" };
        ImageSrc::svg_markup(&icon.to_svg(stroke))
    })
    .w(px(size_pt))
    .h(px(size_pt))
}

/// Renders an icon at `size_pt` using an explicit CSS hex stroke color.
pub fn glass_icon_colored(
    icon: GlassIcon,
    size_pt: f32,
    stroke_hex: &'static str,
) -> impl IntoElement {
    image(ImageSrc::svg_markup(&icon.to_svg(stroke_hex)))
        .w(px(size_pt))
        .h(px(size_pt))
}
