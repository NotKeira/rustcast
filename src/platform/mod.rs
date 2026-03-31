//! This handles all of the platform specific stuff.
use iced::wgpu::rwh::WindowHandle;

pub mod cross;
pub mod shortcut;
#[cfg(target_os = "macos")]
pub mod macos;
#[cfg(target_os = "windows")]
pub mod windows;

pub use self::shortcut::Shortcut;

// ── default_app_paths ─────────────────────────────────────────────────────────

#[cfg(not(target_os = "windows"))]
pub use self::cross::default_app_paths;

#[cfg(target_os = "windows")]
pub fn default_app_paths() -> Vec<String> {
    self::windows::default_app_paths()
}

// ── Activation policy / window setup ─────────────────────────────────────────

pub fn set_activation_policy_accessory() {
    #[cfg(target_os = "macos")]
    self::macos::set_activation_policy_accessory();
}

pub fn window_config(handle: &WindowHandle) {
    #[cfg(target_os = "macos")]
    self::macos::macos_window_config(handle);

    #[cfg(target_os = "windows")]
    self::windows::window_config(handle);

    #[cfg(not(any(target_os = "macos", target_os = "windows")))]
    let _ = handle;
}

pub fn focus_this_app() {
    #[cfg(target_os = "macos")]
    self::macos::focus_this_app();

    #[cfg(target_os = "windows")]
    self::windows::focus_this_app();
}

pub fn transform_process_to_ui_element() {
    #[cfg(target_os = "macos")]
    {
        self::macos::transform_process_to_ui_element();
    }

    #[cfg(target_os = "windows")]
    self::windows::transform_process_to_ui_element();
}

// ── Haptic feedback ───────────────────────────────────────────────────────────

/// The kinds of haptic patterns that can be performed
#[allow(dead_code)]
#[derive(Copy, Clone, Debug)]
pub enum HapticPattern {
    Generic,
    Alignment,
    LevelChange,
}

#[cfg(target_os = "macos")]
pub fn perform_haptic(pattern: HapticPattern) -> bool {
    self::macos::perform_haptic(pattern)
}

#[cfg(not(target_os = "macos"))]
pub fn perform_haptic(_: HapticPattern) -> bool {
    false
}

// ── Application discovery ─────────────────────────────────────────────────────

#[cfg(target_os = "macos")]
pub fn get_installed_apps(store_icons: bool) -> Vec<crate::app::apps::App> {
    self::macos::get_installed_apps(store_icons)
}

#[cfg(target_os = "windows")]
pub fn get_installed_apps(store_icons: bool) -> Vec<crate::app::apps::App> {
    self::windows::get_installed_apps(store_icons)
}

#[cfg(not(any(target_os = "macos", target_os = "windows")))]
pub fn get_installed_apps(store_icons: bool) -> Vec<crate::app::apps::App> {
    self::cross::get_installed_apps(store_icons)
}

// ── Login items / startup ─────────────────────────────────────────────────────

pub fn start_at_login() {
    #[cfg(target_os = "macos")]
    self::macos::start_at_login();

    #[cfg(target_os = "windows")]
    self::windows::start_at_login();
}

pub fn stop_at_login() {
    #[cfg(target_os = "macos")]
    self::macos::stop_at_login();

    #[cfg(target_os = "windows")]
    self::windows::stop_at_login();
}

pub fn get_autostart_status() -> bool {
    #[cfg(target_os = "macos")]
    return self::macos::get_autostart_status();

    #[cfg(target_os = "windows")]
    return self::windows::get_autostart_status();

    #[allow(unreachable_code)]
    false
}

// ── Global key handler ────────────────────────────────────────────────────────

pub fn global_handler(sender: crate::app::tile::ExtSender) {
    #[cfg(target_os = "macos")]
    self::macos::launching::global_handler(sender);

    #[cfg(target_os = "windows")]
    self::windows::global_handler(sender);

    #[cfg(not(any(target_os = "macos", target_os = "windows")))]
    let _ = sender;
}
