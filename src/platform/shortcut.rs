//! Cross-platform keyboard shortcut representation.
//!
//! [`Shortcut`] stores a key code and a modifier-flags bitmask.  The
//! bitmask values are intentionally platform-specific so that comparisons
//! between a parsed hotkey and one synthesised from OS events always use
//! the same bit layout.

// ── macOS modifier flag constants (NSEventModifierFlags) ─────────────────────
#[cfg(target_os = "macos")]
pub(super) mod mods {
    pub const COMMAND: usize = 1 << 20;
    pub const OPTION: usize = 1 << 19;
    pub const CONTROL: usize = 1 << 18;
    pub const SHIFT: usize = 1 << 17;
    pub const CAPS_LOCK: usize = 1 << 16;
    pub const FUNCTION: usize = 1 << 23;
}

// ── Windows modifier constants (MOD_* from winuser.h) ─────────────────────────
#[cfg(target_os = "windows")]
pub(super) mod mods {
    pub const ALT: usize = 0x0001;
    pub const CONTROL: usize = 0x0002;
    pub const SHIFT: usize = 0x0004;
    pub const WIN: usize = 0x0008;
}

// ── Fallback for every other platform (Linux, etc.) ──────────────────────────
#[cfg(not(any(target_os = "macos", target_os = "windows")))]
pub(super) mod mods {
    pub const CONTROL: usize = 0x0002;
    pub const SHIFT: usize = 0x0004;
    pub const ALT: usize = 0x0008;
}

// ─────────────────────────────────────────────────────────────────────────────

/// A platform-independent representation of a keyboard shortcut.
///
/// `key_code` is an OS-level virtual key code (macOS: `CGKeyCode`; Windows:
/// `VIRTUAL_KEY`).  `mods` is a bitmask using the platform's own modifier
/// flag constants (see [`mods`]).
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct Shortcut {
    pub key_code: Option<u16>,
    pub mods: Option<usize>,
}

impl Shortcut {
    pub fn new(key_code: Option<u16>, mods: Option<usize>) -> Self {
        Self { key_code, mods }
    }

    /// Parse a human-readable shortcut string such as `"opt+space"` or
    /// `"cmd+shift+c"` into a [`Shortcut`].
    pub fn parse(s: &str) -> Result<Shortcut, String> {
        let parts: Vec<&str> = s.split('+').map(|p| p.trim()).collect();

        let mut mods: usize = 0;
        let mut key_code: Option<u16> = None;
        let mut has_mods = false;

        for part in &parts {
            match part.to_lowercase().as_str() {
                #[cfg(target_os = "macos")]
                "cmd" | "command" | "super" => {
                    mods |= self::mods::COMMAND;
                    has_mods = true;
                }
                #[cfg(target_os = "macos")]
                "opt" | "option" | "alt" => {
                    mods |= self::mods::OPTION;
                    has_mods = true;
                }
                #[cfg(target_os = "macos")]
                "capslock" | "caps" | "caps lock" => {
                    mods |= self::mods::CAPS_LOCK;
                    has_mods = true;
                }
                #[cfg(target_os = "macos")]
                "ctrl" | "control" => {
                    mods |= self::mods::CONTROL;
                    has_mods = true;
                }
                #[cfg(target_os = "macos")]
                "shift" => {
                    mods |= self::mods::SHIFT;
                    has_mods = true;
                }
                #[cfg(target_os = "macos")]
                "fn" | "function" => {
                    mods |= self::mods::FUNCTION;
                    has_mods = true;
                }

                #[cfg(target_os = "windows")]
                "cmd" | "command" | "super" | "win" | "windows" => {
                    mods |= self::mods::WIN;
                    has_mods = true;
                }
                #[cfg(target_os = "windows")]
                "opt" | "option" | "alt" => {
                    mods |= self::mods::ALT;
                    has_mods = true;
                }
                #[cfg(target_os = "windows")]
                "ctrl" | "control" => {
                    mods |= self::mods::CONTROL;
                    has_mods = true;
                }
                #[cfg(target_os = "windows")]
                "shift" => {
                    mods |= self::mods::SHIFT;
                    has_mods = true;
                }

                #[cfg(not(any(target_os = "macos", target_os = "windows")))]
                "cmd" | "command" | "super" => {
                    // treat super as ctrl on other platforms
                    mods |= self::mods::CONTROL;
                    has_mods = true;
                }
                #[cfg(not(any(target_os = "macos", target_os = "windows")))]
                "opt" | "option" | "alt" => {
                    mods |= self::mods::ALT;
                    has_mods = true;
                }
                #[cfg(not(any(target_os = "macos", target_os = "windows")))]
                "ctrl" | "control" => {
                    mods |= self::mods::CONTROL;
                    has_mods = true;
                }
                #[cfg(not(any(target_os = "macos", target_os = "windows")))]
                "shift" => {
                    mods |= self::mods::SHIFT;
                    has_mods = true;
                }

                key => {
                    if key_code.is_some() {
                        return Err(format!("Multiple keys specified: '{}'", s));
                    }
                    key_code = Some(str_to_keycode(key)?);
                }
            }
        }

        Ok(Shortcut::new(
            key_code,
            if has_mods { Some(mods) } else { None },
        ))
    }
}

fn str_to_keycode(s: &str) -> Result<u16, String> {
    #[cfg(target_os = "macos")]
    let code = macos_keycode(s)?;

    #[cfg(target_os = "windows")]
    let code = windows_keycode(s)?;

    #[cfg(not(any(target_os = "macos", target_os = "windows")))]
    let code = fallback_keycode(s)?;

    Ok(code)
}

// ── macOS CGKeyCode values ────────────────────────────────────────────────────
#[cfg(target_os = "macos")]
fn macos_keycode(s: &str) -> Result<u16, String> {
    let code = match s.to_lowercase().as_str() {
        // Letters
        "a" => 0x00,
        "s" => 0x01,
        "d" => 0x02,
        "f" => 0x03,
        "h" => 0x04,
        "g" => 0x05,
        "z" => 0x06,
        "x" => 0x07,
        "c" => 0x08,
        "v" => 0x09,
        "b" => 0x0b,
        "q" => 0x0c,
        "w" => 0x0d,
        "e" => 0x0e,
        "r" => 0x0f,
        "y" => 0x10,
        "t" => 0x11,
        "o" => 0x1f,
        "u" => 0x20,
        "i" => 0x22,
        "p" => 0x23,
        "l" => 0x25,
        "j" => 0x26,
        "k" => 0x28,
        "n" => 0x2d,
        "m" => 0x2e,

        // Numbers
        "1" => 0x12,
        "2" => 0x13,
        "3" => 0x14,
        "4" => 0x15,
        "5" => 0x17,
        "6" => 0x16,
        "7" => 0x1a,
        "8" => 0x1c,
        "9" => 0x19,
        "0" => 0x1d,

        // Special keys
        "return" | "enter" => 0x24,
        "tab" => 0x30,
        "space" => 0x31,
        "delete" | "backspace" => 0x33,
        "escape" | "esc" => 0x35,
        "left" | "arrowleft" => 0x7b,
        "right" | "arrowright" => 0x7c,
        "down" | "arrowdown" => 0x7d,
        "up" | "arrowup" => 0x7e,
        "home" => 0x73,
        "end" => 0x77,
        "pageup" => 0x74,
        "pagedown" => 0x79,

        // Function keys
        "f1" => 0x7a,
        "f2" => 0x78,
        "f3" => 0x63,
        "f4" => 0x76,
        "f5" => 0x60,
        "f6" => 0x61,
        "f7" => 0x62,
        "f8" => 0x64,
        "f9" => 0x65,
        "f10" => 0x6d,
        "f11" => 0x67,
        "f12" => 0x6f,

        // Symbols
        "-" | "minus" => 0x1b,
        "=" | "equal" => 0x18,
        "[" | "bracketleft" => 0x21,
        "]" | "bracketright" => 0x1e,
        "\\" | "backslash" => 0x2a,
        ";" | "semicolon" => 0x29,
        "'" | "quote" => 0x27,
        "`" | "backquote" | "grave" => 0x32,
        "," | "comma" => 0x2b,
        "." | "period" => 0x2f,
        "/" | "slash" => 0x2c,

        _ => return Err(format!("Unknown key: '{}'", s)),
    };
    Ok(code)
}

// ── Windows Virtual Key codes ─────────────────────────────────────────────────
#[cfg(target_os = "windows")]
fn windows_keycode(s: &str) -> Result<u16, String> {
    let code: u16 = match s.to_lowercase().as_str() {
        // Letters (VK_A–VK_Z = 0x41–0x5A)
        "a" => 0x41,
        "b" => 0x42,
        "c" => 0x43,
        "d" => 0x44,
        "e" => 0x45,
        "f" => 0x46,
        "g" => 0x47,
        "h" => 0x48,
        "i" => 0x49,
        "j" => 0x4A,
        "k" => 0x4B,
        "l" => 0x4C,
        "m" => 0x4D,
        "n" => 0x4E,
        "o" => 0x4F,
        "p" => 0x50,
        "q" => 0x51,
        "r" => 0x52,
        "s" => 0x53,
        "t" => 0x54,
        "u" => 0x55,
        "v" => 0x56,
        "w" => 0x57,
        "x" => 0x58,
        "y" => 0x59,
        "z" => 0x5A,

        // Numbers (VK_0–VK_9 = 0x30–0x39)
        "0" => 0x30,
        "1" => 0x31,
        "2" => 0x32,
        "3" => 0x33,
        "4" => 0x34,
        "5" => 0x35,
        "6" => 0x36,
        "7" => 0x37,
        "8" => 0x38,
        "9" => 0x39,

        // Special keys
        "return" | "enter" => 0x0D,
        "tab" => 0x09,
        "space" => 0x20,
        "delete" | "backspace" => 0x08,
        "escape" | "esc" => 0x1B,
        "left" | "arrowleft" => 0x25,
        "up" | "arrowup" => 0x26,
        "right" | "arrowright" => 0x27,
        "down" | "arrowdown" => 0x28,
        "home" => 0x24,
        "end" => 0x23,
        "pageup" => 0x21,
        "pagedown" => 0x22,

        // Function keys
        "f1" => 0x70,
        "f2" => 0x71,
        "f3" => 0x72,
        "f4" => 0x73,
        "f5" => 0x74,
        "f6" => 0x75,
        "f7" => 0x76,
        "f8" => 0x77,
        "f9" => 0x78,
        "f10" => 0x79,
        "f11" => 0x7A,
        "f12" => 0x7B,

        // Symbols (OEM keys)
        "-" | "minus" => 0xBD,
        "=" | "equal" => 0xBB,
        "[" | "bracketleft" => 0xDB,
        "]" | "bracketright" => 0xDD,
        "\\" | "backslash" => 0xDC,
        ";" | "semicolon" => 0xBA,
        "'" | "quote" => 0xDE,
        "`" | "backquote" | "grave" => 0xC0,
        "," | "comma" => 0xBC,
        "." | "period" => 0xBE,
        "/" | "slash" => 0xBF,

        _ => return Err(format!("Unknown key: '{}'", s)),
    };
    Ok(code)
}

// ── Fallback key codes (generic / Linux) ─────────────────────────────────────
#[cfg(not(any(target_os = "macos", target_os = "windows")))]
fn fallback_keycode(s: &str) -> Result<u16, String> {
    // Use ASCII value for single characters, otherwise error.
    if s.len() == 1 {
        if let Some(c) = s.chars().next() {
            if c.is_ascii() {
                return Ok(c as u16);
            }
        }
    }
    Err(format!("Unknown key: '{}'", s))
}
