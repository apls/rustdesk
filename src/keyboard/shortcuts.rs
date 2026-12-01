//! Keyboard shortcuts for triggering session actions locally.

use std::sync::{Arc, RwLock};

use hbb_common::log;
use serde::{Deserialize, Serialize};

const LOCAL_CONFIG_KEY: &str = "keyboard-shortcuts";

lazy_static::lazy_static! {
    static ref CACHE: RwLock<Arc<Bindings>> = RwLock::new(Arc::new(Bindings::default()));
}

/// Registry of all valid action ids that may appear in `Binding.action`.
#[allow(dead_code)]
pub mod action_id {
    pub const SEND_CTRL_ALT_DEL: &str    = "send_ctrl_alt_del";
    pub const TOGGLE_FULLSCREEN: &str    = "toggle_fullscreen";
    pub const SWITCH_DISPLAY_NEXT: &str  = "switch_display_next";
    pub const SWITCH_DISPLAY_PREV: &str  = "switch_display_prev";
    pub const SWITCH_DISPLAY_ALL: &str   = "switch_display_all";
    pub const SCREENSHOT: &str           = "screenshot";
    pub const INSERT_LOCK: &str          = "insert_lock";
    pub const REFRESH: &str              = "refresh";
    pub const TOGGLE_BLOCK_INPUT: &str   = "toggle_block_input";
    pub const TOGGLE_RECORDING: &str     = "toggle_recording";
    pub const SWITCH_SIDES: &str         = "switch_sides";
    pub const CLOSE_TAB: &str            = "close_tab";
    pub const TOGGLE_TOOLBAR: &str       = "toggle_toolbar";
    pub const RESTART_REMOTE: &str       = "restart_remote";
    pub const RESET_CANVAS: &str         = "reset_canvas";
    pub const TOGGLE_MUTE: &str          = "toggle_mute";
    pub const PIN_TOOLBAR: &str          = "pin_toolbar";
    pub const VIEW_MODE_ORIGINAL: &str   = "view_mode_original";
    pub const VIEW_MODE_ADAPTIVE: &str   = "view_mode_adaptive";
    pub const TOGGLE_CHAT: &str               = "toggle_chat";
    pub const TOGGLE_QUALITY_MONITOR: &str    = "toggle_quality_monitor";
    pub const TOGGLE_SHOW_REMOTE_CURSOR: &str = "toggle_show_remote_cursor";
    pub const TOGGLE_SHOW_MY_CURSOR: &str     = "toggle_show_my_cursor";
    pub const TOGGLE_DISABLE_CLIPBOARD: &str  = "toggle_disable_clipboard";
    pub const PRIVACY_MODE_1: &str            = "privacy_mode_1";
    pub const PRIVACY_MODE_2: &str            = "privacy_mode_2";
    pub const KEYBOARD_MODE_MAP: &str         = "keyboard_mode_map";
    pub const KEYBOARD_MODE_TRANSLATE: &str   = "keyboard_mode_translate";
    pub const KEYBOARD_MODE_LEGACY: &str      = "keyboard_mode_legacy";
    pub const CODEC_AUTO: &str                = "codec_auto";
    pub const CODEC_VP8: &str                 = "codec_vp8";
    pub const CODEC_VP9: &str                 = "codec_vp9";
    pub const CODEC_AV1: &str                 = "codec_av1";
    pub const CODEC_H264: &str                = "codec_h264";
    pub const CODEC_H265: &str                = "codec_h265";
    pub const PLUG_OUT_ALL_VIRTUAL_DISPLAYS: &str = "plug_out_all_virtual_displays";
    pub const TOGGLE_RELATIVE_MOUSE_MODE: &str = "toggle_relative_mouse_mode";
    pub const TOGGLE_FOLLOW_REMOTE_CURSOR: &str = "toggle_follow_remote_cursor";
    pub const TOGGLE_FOLLOW_REMOTE_WINDOW: &str = "toggle_follow_remote_window";
    pub const TOGGLE_ZOOM_CURSOR: &str        = "toggle_zoom_cursor";
    pub const TOGGLE_REVERSE_MOUSE_WHEEL: &str = "toggle_reverse_mouse_wheel";
    pub const TOGGLE_SWAP_LEFT_RIGHT_MOUSE: &str = "toggle_swap_left_right_mouse";
    pub const TOGGLE_LOCK_AFTER_SESSION_END: &str = "toggle_lock_after_session_end";
    pub const TOGGLE_TRUE_COLOR: &str         = "toggle_true_color";
    pub const TOGGLE_SWAP_CTRL_CMD: &str      = "toggle_swap_ctrl_cmd";
    pub const TOGGLE_ENABLE_FILE_COPY_PASTE: &str = "toggle_enable_file_copy_paste";
    pub const VIEW_MODE_CUSTOM: &str          = "view_mode_custom";
    pub const IMAGE_QUALITY_BEST: &str        = "image_quality_best";
    pub const IMAGE_QUALITY_BALANCED: &str    = "image_quality_balanced";
    pub const IMAGE_QUALITY_LOW: &str         = "image_quality_low";
    pub const SEND_CLIPBOARD_KEYSTROKES: &str = "send_clipboard_keystrokes";
    pub const SWITCH_TAB_NEXT: &str           = "switch_tab_next";
    pub const SWITCH_TAB_PREV: &str           = "switch_tab_prev";
    pub const TOGGLE_VOICE_CALL: &str         = "toggle_voice_call";
    pub const TOGGLE_VIEW_ONLY: &str          = "toggle_view_only";
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Modifier {
    Primary,
    Ctrl,
    Alt,
    Shift,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Binding {
    pub action: String,
    pub mods: Vec<Modifier>,
    pub key: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, Default)]
pub struct Bindings {
    #[serde(default)]
    pub enabled: bool,
    /// Persistent companion to `enabled`: when true, the matcher returns early
    /// and every keystroke flows through to the remote (i.e. all bindings are
    /// suspended). Stored alongside `enabled` and `bindings` so a single
    /// reload refreshes both flags.
    #[serde(default)]
    pub pass_through: bool,
    #[serde(default)]
    pub bindings: Vec<Binding>,
}

pub fn default_bindings() -> Vec<Binding> {
    let prefix = || vec![Modifier::Primary, Modifier::Alt, Modifier::Shift];
    // Defaults align with AnyDesk's M/S/I/C/Delete/Arrow/Digit conventions
    // where applicable; "P" for screenshot also matches AnyDesk.
    vec![
        Binding { action: action_id::SEND_CTRL_ALT_DEL.into(),         mods: prefix(), key: "delete".into() },
        Binding { action: action_id::TOGGLE_FULLSCREEN.into(),         mods: prefix(), key: "enter".into() },
        Binding { action: action_id::SWITCH_DISPLAY_NEXT.into(),       mods: prefix(), key: "arrow_right".into() },
        Binding { action: action_id::SWITCH_DISPLAY_PREV.into(),       mods: prefix(), key: "arrow_left".into() },
        Binding { action: action_id::SCREENSHOT.into(),                mods: prefix(), key: "p".into() },
        Binding { action: action_id::TOGGLE_SHOW_REMOTE_CURSOR.into(), mods: prefix(), key: "m".into() },
        Binding { action: action_id::TOGGLE_MUTE.into(),               mods: prefix(), key: "s".into() },
        Binding { action: action_id::TOGGLE_BLOCK_INPUT.into(),        mods: prefix(), key: "i".into() },
        Binding { action: action_id::TOGGLE_CHAT.into(),               mods: prefix(), key: "c".into() },
    ]
}

/// Match a normalized (key, modifiers) pair against the given bindings.
/// Returns the matched action ID, or None when the matcher is off
/// (`enabled == false`), suspended (`pass_through == true`), or no binding
/// fires for this combo.
///
/// Defense-in-depth: bindings with an empty modifier list are skipped here
/// even though the recording dialog refuses to save them. A hand-edited
/// config (or a future writer-side bug) that lets an empty-mods binding
/// through would otherwise turn that key's every press into a swallowed
/// shortcut, breaking normal typing in the remote session — a much worse
/// failure than the binding simply not firing.
pub fn match_normalized<'a>(key: &str, mods: &[Modifier], b: &'a Bindings) -> Option<&'a str> {
    if !b.enabled || b.pass_through {
        return None;
    }
    for binding in &b.bindings {
        if binding.mods.is_empty() {
            continue;
        }
        if binding.key == key && mods_equal(&binding.mods, mods) {
            return Some(binding.action.as_str());
        }
    }
    None
}

pub fn normalize_modifiers(alt: bool, ctrl: bool, shift: bool, _command: bool) -> Vec<Modifier> {
    let mut v = Vec::new();
    if ctrl    { v.push(Modifier::Primary); }
    if alt     { v.push(Modifier::Alt); }
    if shift   { v.push(Modifier::Shift); }
    v
}

/// Map an rdev::Event to a string key name, matching the storage schema.
/// Returns None for events we don't intercept (modifier-only presses, releases, etc.).
pub fn event_to_key_name(event: &rdev::Event) -> Option<String> {
    use rdev::{EventType, Key};
    let key = match event.event_type {
        EventType::KeyPress(k) => k,
        _ => return None,
    };
    Some(match key {
        Key::Delete => "delete".into(),
        Key::Backspace => "backspace".into(),
        Key::Tab => "tab".into(),
        Key::Space => "space".into(),
        Key::Home => "home".into(),
        Key::End => "end".into(),
        Key::PageUp => "page_up".into(),
        Key::PageDown => "page_down".into(),
        Key::Insert => "insert".into(),
        // Numpad Enter (`KpReturn`) shares the "enter" name with the main
        // Return key — matches the Web matcher (`NumpadEnter` -> "enter") and
        // matches user expectation that the two physical Enters are
        // interchangeable for shortcuts.
        Key::Return | Key::KpReturn => "enter".into(),
        Key::LeftArrow => "arrow_left".into(),
        Key::RightArrow => "arrow_right".into(),
        Key::UpArrow => "arrow_up".into(),
        Key::DownArrow => "arrow_down".into(),
        Key::KeyA => "a".into(),
        Key::KeyB => "b".into(),
        Key::KeyC => "c".into(),
        Key::KeyD => "d".into(),
        Key::KeyE => "e".into(),
        Key::KeyF => "f".into(),
        Key::KeyG => "g".into(),
        Key::KeyH => "h".into(),
        Key::KeyI => "i".into(),
        Key::KeyJ => "j".into(),
        Key::KeyK => "k".into(),
        Key::KeyL => "l".into(),
        Key::KeyM => "m".into(),
        Key::KeyN => "n".into(),
        Key::KeyO => "o".into(),
        Key::KeyP => "p".into(),
        Key::KeyQ => "q".into(),
        Key::KeyR => "r".into(),
        Key::KeyS => "s".into(),
        Key::KeyT => "t".into(),
        Key::KeyU => "u".into(),
        Key::KeyV => "v".into(),
        Key::KeyW => "w".into(),
        Key::KeyX => "x".into(),
        Key::KeyY => "y".into(),
        Key::KeyZ => "z".into(),
        Key::Num0 => "digit0".into(),
        Key::Num1 => "digit1".into(),
        Key::Num2 => "digit2".into(),
        Key::Num3 => "digit3".into(),
        Key::Num4 => "digit4".into(),
        Key::Num5 => "digit5".into(),
        Key::Num6 => "digit6".into(),
        Key::Num7 => "digit7".into(),
        Key::Num8 => "digit8".into(),
        Key::Num9 => "digit9".into(),
        Key::F1 => "f1".into(),
        Key::F2 => "f2".into(),
        Key::F3 => "f3".into(),
        Key::F4 => "f4".into(),
        Key::F5 => "f5".into(),
        Key::F6 => "f6".into(),
        Key::F7 => "f7".into(),
        Key::F8 => "f8".into(),
        Key::F9 => "f9".into(),
        Key::F10 => "f10".into(),
        Key::F11 => "f11".into(),
        Key::F12 => "f12".into(),
        _ => return None,
    })
}

/// Read keyboard-shortcut bindings from `LocalConfig` and refresh the cache.
///
/// Empty or invalid JSON falls back to `Bindings::default()` (disabled, no
/// bindings). Call this once at startup and again whenever the config is
/// written.
pub fn reload_from_config() {
    let raw = hbb_common::config::LocalConfig::get_option(LOCAL_CONFIG_KEY);
    #[cfg(target_os = "linux")]
    let is_wayland = crate::platform::linux::current_is_wayland();
    #[cfg(not(target_os = "linux"))]
    let is_wayland = false;
    reload_from_raw(&raw, std::env::consts::OS, is_wayland);
}

fn reload_from_raw(raw: &str, platform: &str, is_wayland: bool) {
    let mut parsed: Bindings = if raw.is_empty() {
        Bindings::default()
    } else {
        match serde_json::from_str(&raw) {
            Ok(parsed) => parsed,
            Err(e) => {
                log::warn!("Failed to parse keyboard shortcut config: {}", e);
                Bindings::default()
            }
        }
    };
    // Match the controller capabilities in ShortcutModel, preserving storage
    // for a later return to another platform or display server.
    parsed.bindings.retain(|b| action_available_on_platform(&b.action, platform, is_wayland));
    match CACHE.write() {
        Ok(mut w) => {
            *w = Arc::new(parsed);
        }
        Err(poison) => {
            log::error!("Keyboard shortcut cache write lock is poisoned");
            *poison.into_inner() = Arc::new(parsed);
        }
    }
}

fn action_available_on_platform(action: &str, platform: &str, is_wayland: bool) -> bool {
    let mobile = matches!(platform, "android" | "ios");
    match action {
        action_id::TOGGLE_RELATIVE_MOUSE_MODE => !mobile && !is_wayland,
        action_id::TOGGLE_FULLSCREEN | action_id::SCREENSHOT | action_id::SWITCH_TAB_NEXT
        | action_id::SWITCH_TAB_PREV | action_id::CLOSE_TAB | action_id::SWITCH_SIDES
        | action_id::TOGGLE_TOOLBAR | action_id::PIN_TOOLBAR | action_id::SWITCH_DISPLAY_ALL
        | action_id::TOGGLE_ENABLE_FILE_COPY_PASTE | action_id::KEYBOARD_MODE_MAP
        | action_id::KEYBOARD_MODE_TRANSLATE | action_id::KEYBOARD_MODE_LEGACY
        | action_id::TOGGLE_SHOW_MY_CURSOR | action_id::TOGGLE_ZOOM_CURSOR => !mobile,
        action_id::RESET_CANVAS => mobile,
        action_id::TOGGLE_RECORDING | action_id::TOGGLE_VOICE_CALL => platform != "ios",
        _ => true,
    }
}

/// Snapshot of the currently cached bindings. Cheap (one atomic increment) —
/// safe to call on every keystroke.
pub fn current() -> Arc<Bindings> {
    match CACHE.read() {
        Ok(b) => Arc::clone(&b),
        Err(poison) => {
            log::error!("Keyboard shortcut cache read lock is poisoned");
            Arc::clone(&poison.into_inner())
        }
    }
}

/// Match an `rdev::Event` against the cached bindings. Returns the matched
/// action id, or `None` if no binding fires.
///
/// A bound chord belongs to RustDesk: it is consumed even when the action is
/// unavailable in the current session (e.g. screenshot on a peer that does not
/// support it), and the Flutter side then does nothing. It is never forwarded
/// to the remote, so what a chord does depends on the binding alone, not on
/// session state the user cannot see.
pub fn match_event(event: &rdev::Event) -> Option<String> {
    let bindings = current();
    if !bindings.enabled || bindings.pass_through {
        return None;
    }
    // Note: `match_normalized` re-checks both flags below — this short-circuit
    // is just to avoid the `event_to_key_name` + `get_modifiers_state` work
    // in the common bypass case.
    let key_name = event_to_key_name(event)?;
    let (alt, ctrl, shift, command) =
        crate::keyboard::client::get_modifiers_state(false, false, false, false);
    let mods = normalize_modifiers(alt, ctrl, shift, command);
    let action = match_normalized(&key_name, &mods, &bindings)?;
    // AltGraph is text input, not the ordinary Alt recorded in a shortcut.
    // Keep the shared modifier snapshot unchanged for remote key encoding.
    #[cfg(target_os = "windows")]
    if unsafe { super::IS_0X021D_DOWN }
        && super::MODIFIERS_STATE.lock().unwrap().get(&rdev::Key::AltGr) == Some(&true)
    {
        return None;
    }
    #[cfg(target_os = "linux")]
    if super::MODIFIERS_STATE.lock().unwrap().get(&rdev::Key::AltGr) == Some(&true) {
        match crate::platform::linux::right_alt_is_level3_shift() {
            Ok(true) => return None,
            Ok(false) => {}
            Err(err) => {
                hbb_common::throttled_log!(std::time::Duration::from_secs(5), warn,
                    "Cannot identify AltGraph for keyboard shortcuts: {}", err);
                return None;
            }
        }
    }
    Some(action.to_owned())
}


/// Actions that move keyboard focus to another session or a dialog. They run when the
/// key that fired them is released, not when it is pressed, so the matcher
/// that consumed the press also sees its repeats and its release.
const RELEASE_ACTION_IDS: &[&str] = &[
    action_id::CLOSE_TAB,
    action_id::SWITCH_TAB_NEXT,
    action_id::SWITCH_TAB_PREV,
    action_id::RESTART_REMOTE,
    action_id::SWITCH_SIDES,
    action_id::TOGGLE_CHAT,
];

pub fn runs_on_release(action_id: &str) -> bool {
    // A clipboard consent dialog can consume the trigger release. Web keeps
    // this action on key-down for browser clipboard user activation.
    action_id == action_id::SEND_CLIPBOARD_KEYSTROKES || RELEASE_ACTION_IDS.contains(&action_id)
}

// Actions that move focus, stop input or change its mode must release ordinary
// keys too: their physical key-up may no longer balance the original key-down.

/// Release the remote modifiers before an action, preserving unrelated held keys.
///
/// Unlike `keyboard::release_remote_keys` this keeps the local modifier state:
/// the user is still physically holding the modifiers, and the next key of
/// the chord (or an auto repeat) must still see them. It also sends through
/// `send` instead of the globally current session.


fn mods_bits(m: &[Modifier]) -> u8 {
    let mut bits = 0u8;
    for x in m {
        bits |= match x {
            Modifier::Primary => 1,
            Modifier::Alt     => 2,
            Modifier::Shift   => 4,
            // macOS users can bind shortcuts that use Control independently
            // of Command. On Win/Linux this variant should never appear in a
            // saved binding (`normalize_modifiers` collapses Ctrl into
            // Primary), but we still give it a distinct bit so a hand-edited
            // config can't accidentally collide with another modifier.
            Modifier::Ctrl    => 8,
        };
    }
    bits
}

fn mods_equal(a: &[Modifier], b: &[Modifier]) -> bool {
    mods_bits(a) == mods_bits(b)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn make_press(k: rdev::Key) -> rdev::Event {
        let mut event = rdev::Event {
            time: std::time::SystemTime::now(),
            unicode: None,
            platform_code: 0,
            position_code: 0,
            event_type: rdev::EventType::KeyPress(k),
            usb_hid: 0,
            #[cfg(windows)]
            extra_data: 0,
        };
        #[cfg(target_os = "windows")]
        {
            event.platform_code = rdev::win_code_from_key(k).unwrap_or_default();
            event.position_code = rdev::win_scancode_from_key(k).unwrap_or_default();
        }
        #[cfg(target_os = "linux")]
        {
            event.position_code = rdev::linux_keycode_from_key(k).unwrap_or_default();
            event.platform_code = event.position_code;
        }
        event
    }

    /// Cross-language parity for default bindings. The fixture file is the
    /// shared source of truth.
    #[test]
    fn default_bindings_match_fixture_json() {
        let fixture: serde_json::Value = serde_json::from_str(include_str!(
            "../../flutter/test/fixtures/default_keyboard_shortcuts.json"
        ))
        .expect("fixture is valid JSON");
        let actual: serde_json::Value =
            serde_json::to_value(default_bindings()).expect("serialize defaults");
        assert_eq!(
            fixture, actual,
            "default_bindings() drifted from \
             flutter/test/fixtures/default_keyboard_shortcuts.json — update \
             shortcuts.rs, the fixture, and Dart kDefaultShortcutBindings together"
        );
    }

    #[test]
    fn match_returns_none_when_pass_through() {
        let bindings = Bindings {
            enabled: true,
            pass_through: true,
            bindings: default_bindings(),
        };
        let result = match_normalized(
            "p",
            &[Modifier::Primary, Modifier::Alt, Modifier::Shift],
            &bindings,
        );
        assert_eq!(result, None);
    }

    #[test]
    fn match_returns_none_when_disabled() {
        let bindings = Bindings { enabled: false, pass_through: false, bindings: default_bindings() };
        let result = match_normalized("p", &[Modifier::Primary, Modifier::Alt, Modifier::Shift], &bindings);
        assert_eq!(result, None);
    }

    #[test]
    fn match_screenshot_when_enabled() {
        let bindings = Bindings { enabled: true, pass_through: false, bindings: default_bindings() };
        let result = match_normalized("p", &[Modifier::Primary, Modifier::Alt, Modifier::Shift], &bindings);
        assert_eq!(result, Some(action_id::SCREENSHOT));
    }

    #[test]
    fn match_returns_none_when_modifiers_partial() {
        let bindings = Bindings { enabled: true, pass_through: false, bindings: default_bindings() };
        // missing Shift
        let result = match_normalized("p", &[Modifier::Primary, Modifier::Alt], &bindings);
        assert_eq!(result, None);
    }

    #[test]
    fn match_does_not_fire_on_extra_unbound_keys() {
        let bindings = Bindings { enabled: true, pass_through: false, bindings: default_bindings() };
        let result = match_normalized("z", &[Modifier::Primary, Modifier::Alt, Modifier::Shift], &bindings);
        assert_eq!(result, None);
    }

    #[test]
    fn match_handles_duplicate_modifiers_in_input() {
        // A user-edited config could contain duplicate modifiers; the matcher must
        // treat the modifier list as a set, not a multiset.
        let bindings = Bindings {
            enabled: true,
            pass_through: false,
            bindings: vec![Binding {
                action: "x".into(),
                mods: vec![Modifier::Primary, Modifier::Alt],
                key: "a".into(),
            }],
        };
        // Caller passes Primary twice — must not match a binding with Primary+Alt.
        assert_eq!(
            match_normalized("a", &[Modifier::Primary, Modifier::Primary], &bindings),
            None,
        );
        // Caller passes Primary+Alt with one duplicate — should still match.
        assert_eq!(
            match_normalized("a", &[Modifier::Primary, Modifier::Alt, Modifier::Alt], &bindings),
            Some("x"),
        );
    }

    #[test]
    fn modifier_normalization_primary_resolves_per_os() {
        // On Win/Linux: pressing Ctrl satisfies Primary
        let mods = normalize_modifiers(/*alt=*/true, /*ctrl=*/true, /*shift=*/true, /*command=*/false);
        assert!(mods.contains(&Modifier::Primary));
        assert!(mods.contains(&Modifier::Alt));
        assert!(mods.contains(&Modifier::Shift));
    }

    #[test]
    fn modifier_normalization_command_is_not_primary() {
        let mods = normalize_modifiers(true, false, true, /*command=*/true);
        assert!(!mods.contains(&Modifier::Primary));
    }

    #[test]
    fn match_refuses_zero_modifier_bindings() {
        // Defense-in-depth: a hand-edited config with empty `mods` must NOT
        // turn every plain "P" press into a screenshot shortcut, which would
        // swallow all typing in the remote session. The recording dialog
        // already refuses to save such bindings, but the matcher must hold
        // the line independently.
        let bindings = Bindings {
            enabled: true,
            pass_through: false,
            bindings: vec![Binding {
                action: "screenshot".into(),
                mods: vec![],
                key: "p".into(),
            }],
        };
        assert_eq!(match_normalized("p", &[], &bindings), None);
        // Even with extra modifiers held by the user, a zero-mod binding
        // still doesn't match (no shape of held modifiers can equal the
        // empty saved set after the empty-check skips the entry).
        assert_eq!(
            match_normalized("p", &[Modifier::Primary], &bindings),
            None,
        );
    }

    /// The native Flutter path turns a key into a name through its USB HID
    /// usage (`rdev::usb_hid_key_from_code` -> `event_to_key_name`); the Dart
    /// recorder does the same through `physicalKeyName`. Both are checked
    /// against the same fixture, so a binding recorded on any keyboard layout
    /// matches the key that was pressed.
    #[test]
    fn usb_hid_keys_match_fixture() {
        let pairs: Vec<(String, u32)> = serde_json::from_str(include_str!(
            "../../flutter/test/fixtures/shortcut_key_usb_hid.json"
        ))
        .expect("parse fixture");
        for (name, usage) in pairs {
            let key = rdev::usb_hid_key_from_code(usage);
            assert_eq!(
                event_to_key_name(&make_press(key)).as_deref(),
                Some(name.as_str()),
                "USB HID {usage:#04x}"
            );
        }
    }

    /// Serializes the tests that write the global `CACHE`.
    static CACHE_TEST_LOCK: std::sync::Mutex<()> = std::sync::Mutex::new(());

    #[test]
    fn reload_handles_missing_and_invalid_json() {
        let _guard = CACHE_TEST_LOCK.lock().unwrap_or_else(|e| e.into_inner());
        // empty (no value set) → defaults
        reload_from_raw("", "windows", false);
        let b = current();
        assert!(!b.enabled);
        assert!(b.bindings.is_empty());

        // invalid JSON → defaults (no panic)
        reload_from_raw("not json", "windows", false);
        let b = current();
        assert!(!b.enabled);
    }

    #[test]
    fn wayland_binding_is_inactive_and_returns_on_x11() {
        let _guard = CACHE_TEST_LOCK.lock().unwrap_or_else(|e| e.into_inner());
        let raw = r#"{
            "enabled": true, "pass_through": false, "bindings": [
                {"action":"toggle_relative_mouse_mode","mods":["primary"],"key":"r"},
                {"action":"toggle_mute","mods":["primary"],"key":"m"}
            ]
        }"#;
        reload_from_raw(raw, "linux", false);
        let original = current();
        for is_wayland in [true, false] {
            reload_from_raw(raw, "linux", is_wayland);
            let active = current();
            assert!(active.enabled);
            assert!(!active.pass_through);
            assert_eq!(
                match_normalized("r", &[Modifier::Primary], &active),
                if is_wayland { None } else { Some(action_id::TOGGLE_RELATIVE_MOUSE_MODE) },
            );
            assert_eq!(match_normalized("m", &[Modifier::Primary], &active), Some(action_id::TOGGLE_MUTE));
        }
        assert_eq!(match_normalized("r", &[Modifier::Primary], &original), Some(action_id::TOGGLE_RELATIVE_MOUSE_MODE));
    }

    #[test]
    fn active_cache_omits_platform_hidden_saved_actions() {
        let _guard = CACHE_TEST_LOCK.lock().unwrap_or_else(|e| e.into_inner());
        let actions = [action_id::SWITCH_DISPLAY_ALL, action_id::KEYBOARD_MODE_MAP,
            action_id::TOGGLE_SHOW_MY_CURSOR, action_id::TOGGLE_ZOOM_CURSOR,
            action_id::TOGGLE_RECORDING, action_id::TOGGLE_VOICE_CALL,
            action_id::RESET_CANVAS, action_id::TOGGLE_MUTE, action_id::SEND_CTRL_ALT_DEL];
        let saved = Bindings { enabled: true, pass_through: false,
            bindings: actions.iter().map(|action| Binding {
                action: (*action).into(), mods: vec![Modifier::Primary], key: "m".into(),
            }).collect() };
        let raw = serde_json::to_string(&saved).unwrap();
        for (platform, expected) in [
            ("android", vec![action_id::TOGGLE_RECORDING, action_id::TOGGLE_VOICE_CALL,
                action_id::RESET_CANVAS, action_id::TOGGLE_MUTE, action_id::SEND_CTRL_ALT_DEL]),
            ("ios", vec![action_id::RESET_CANVAS, action_id::TOGGLE_MUTE, action_id::SEND_CTRL_ALT_DEL]),
            ("macos", actions.iter().copied().filter(|a| *a != action_id::RESET_CANVAS).collect()),
        ] {
            reload_from_raw(&raw, platform, false);
            let active = current();
            assert_eq!(active.bindings.iter().map(|b| b.action.as_str()).collect::<Vec<_>>(), expected, "{platform}");
        }
        assert_eq!(serde_json::from_str::<Bindings>(&raw).unwrap(), saved);
    }


    /// Holding the chord modifiers and pressing two bound keys must fire both
    /// actions once each: releasing the modifiers on the remote must not clear
    /// them locally, and overlapping fired keys each own their repeats and
    /// release.

    /// A fired key stays owned until its release even after the modifiers go.

    /// Close tab is itself a shortcut: the session that fired the key is gone
    /// before the key is released, and the session that receives the rest of
    /// the key's events still owns them.














    /// The Dart matcher keeps the same list (`kShortcutActionsRunOnKeyUp`);
    /// the fixture is the shared source of truth.
    #[test]
    fn key_up_actions_match_fixture() {
        use std::collections::BTreeSet;

        let fixture: Vec<String> = serde_json::from_str(include_str!(
            "../../flutter/test/fixtures/key_up_shortcut_actions.json"
        ))
        .expect("parse fixture");
        let expected: BTreeSet<&str> = fixture.iter().map(String::as_str).collect();
        let actual: BTreeSet<&str> = RELEASE_ACTION_IDS.iter().copied().collect();
        assert_eq!(
            actual, expected,
            "runs_on_release drifted from key_up_shortcut_actions.json — update \
             shortcuts.rs, the fixture, and Dart kShortcutActionsRunOnKeyUp together"
        );
        for id in &fixture {
            assert!(runs_on_release(id));
        }
        assert!(!runs_on_release(action_id::SCREENSHOT));
    }

    /// Close tab and tab switching move focus away before the key is
    /// released; they run on the release so the same matcher sees the whole
    /// press.






}
