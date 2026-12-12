//! Desktop binary entry point for the Liquid Glass UI interactive showcase website.

#![cfg_attr(target_os = "windows", windows_subsystem = "windows")]

#[cfg(target_os = "linux")]
use nsh_platform_linux as platform;
#[cfg(target_os = "macos")]
use nsh_platform_macos as platform;
#[cfg(target_os = "windows")]
use nsh_platform_windows as platform;

#[cfg(any(target_os = "linux", target_os = "macos", target_os = "windows"))]
fn main() -> impl std::process::Termination {
    platform::run_app(
        platform::AppSource::Rust(platform::Root::of::<nsh_liquidglass_website::App>()),
        platform::AppOptions {
            title: "Liquid Glass UI".to_owned(),
            #[cfg(any(target_os = "linux", target_os = "windows"))]
            app_id: "dev.taitide.liquidglass".to_owned(),
            size: (1320, 860),
            ..Default::default()
        },
    )
}
