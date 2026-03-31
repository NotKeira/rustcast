//! Windows-specific platform implementations.

use std::path::PathBuf;

use crate::{
    app::apps::{App, AppCommand},
    commands::Function,
};

// ── Application discovery ─────────────────────────────────────────────────────

/// Returns the default paths to search for installed applications on Windows.
pub fn default_app_paths() -> Vec<String> {
    let mut paths = vec![
        r"C:\Program Files".to_string(),
        r"C:\Program Files (x86)".to_string(),
    ];

    if let Ok(appdata) = std::env::var("APPDATA") {
        paths.push(format!(
            r"{}\Microsoft\Windows\Start Menu\Programs",
            appdata
        ));
    }

    paths
}

/// Discover installed applications in the default Windows program directories.
pub fn get_installed_apps(_store_icons: bool) -> Vec<App> {
    default_app_paths()
        .iter()
        .flat_map(|path| discover_apps(path))
        .collect()
}

fn discover_apps(dir: &str) -> Vec<App> {
    let entries = match std::fs::read_dir(dir) {
        Ok(e) => e,
        Err(_) => return vec![],
    };

    entries
        .filter_map(|entry| {
            let entry = entry.ok()?;
            let file_type = entry.file_type().ok()?;
            let file_name_os = entry.file_name();
            let file_name = file_name_os.to_str()?;

            // Accept .exe files and descend into .lnk shortcut names
            let is_exe = file_name.ends_with(".exe");
            let is_dir = file_type.is_dir();

            if is_dir {
                // Recurse one level for Start-Menu sub-folders
                return Some(discover_apps(entry.path().to_str()?));
            }

            if !is_exe {
                return None;
            }

            let name = file_name.strip_suffix(".exe").unwrap_or(file_name);
            let path_str = entry.path().to_str()?.to_string();

            Some(vec![App {
                ranking: 0,
                open_command: AppCommand::Function(Function::OpenApp(path_str)),
                desc: "Application".to_string(),
                icons: None,
                search_name: name.to_lowercase(),
                display_name: name.to_string(),
            }])
        })
        .flatten()
        .collect()
}

// ── Startup (login items) ─────────────────────────────────────────────────────

/// Add the current executable to the Windows startup folder.
///
/// NOTE: This uses a `.bat` launcher as a simple stub. A production
/// implementation should instead write to the `HKCU\Software\Microsoft\Windows\
/// CurrentVersion\Run` registry key, which is the standard Windows mechanism for
/// per-user startup entries and avoids the console window that `.bat` launchers
/// create.
pub fn start_at_login() {
    if let Some(startup_path) = startup_shortcut_path() {
        let exe = std::env::current_exe().unwrap_or(PathBuf::new());
        // Create a simple .bat launcher as a stub; a proper implementation
        // would create a .lnk via Windows Shell API or write to the registry.
        let _ = std::fs::write(
            &startup_path,
            format!("@echo off\nstart \"\" \"{}\"\n", exe.display()),
        );
    }
}

/// Remove the current executable from the Windows startup folder.
pub fn stop_at_login() {
    if let Some(startup_path) = startup_shortcut_path() {
        let _ = std::fs::remove_file(startup_path);
    }
}

/// Return `true` if a startup entry exists for this executable.
pub fn get_autostart_status() -> bool {
    startup_shortcut_path()
        .map(|p| p.exists())
        .unwrap_or(false)
}

fn startup_shortcut_path() -> Option<PathBuf> {
    let appdata = std::env::var("APPDATA").ok()?;
    Some(PathBuf::from(format!(
        r"{}\Microsoft\Windows\Start Menu\Programs\Startup\rustcast.bat",
        appdata
    )))
}

// ── URL / app launching ───────────────────────────────────────────────────────

/// Open a URL in the default browser on Windows.
pub fn open_url(url: &str) {
    let url = url.to_owned();
    std::thread::spawn(move || {
        std::process::Command::new("cmd")
            .args(["/c", "start", "", &url])
            .spawn()
            .ok();
    });
}

/// Open an application or file path on Windows.
pub fn open_app(path: &str) {
    let path = path.to_owned();
    std::thread::spawn(move || {
        std::process::Command::new(&path).spawn().ok();
    });
}

// ── Window configuration ──────────────────────────────────────────────────────

/// Configure the window for Windows (always-on-top, no taskbar icon).
///
/// Currently a no-op; a full implementation would use the Win32
/// `SetWindowPos` API with `HWND_TOPMOST`.
pub fn window_config(_handle: &iced::wgpu::rwh::WindowHandle) {}

// ── Focus / process helpers ───────────────────────────────────────────────────

/// Bring RustCast's window to the foreground on Windows.
///
/// Currently a no-op; a full implementation would call `SetForegroundWindow`.
pub fn focus_this_app() {}

/// No-op on Windows — the macOS-specific process transformation is not needed.
pub fn transform_process_to_ui_element() {}

// ── Global key event handler ──────────────────────────────────────────────────

/// Register a global key event handler.
///
/// Currently a no-op on Windows; hotkeys configured in the config will not
/// fire until a proper low-level keyboard hook is implemented.
pub fn global_handler(_sender: crate::app::tile::ExtSender) {}
