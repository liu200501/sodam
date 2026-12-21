//! 系统级全局快捷键：应用失焦或在后台时也能控制播放。
//!
//! 与 `shortcuts.rs` 的应用内键位分开存储，默认不启用；开启后向系统注册
//! （Windows RegisterHotKey / macOS Carbon / Linux X11）。事件由 `main.rs`
//! 的 100ms 心跳排空，再走与托盘、媒体键相同的 `Root` 动作分发路径。
//! 注册失败、平台不支持（如纯 Wayland）都只返回状态，不 panic。

use std::collections::{HashMap, HashSet};

use global_hotkey::hotkey::{Code, HotKey, Modifiers};
use global_hotkey::{GlobalHotKeyEvent, GlobalHotKeyManager, HotKeyState};
use gpui::{App, Global};
use sodam_core::log_outlet::{log_event, LogLevel, LogTopic};
use sodam_core::Settings;

use crate::shortcuts::{self, Slot};

/// 全局快捷键的当前状态，设置页据此显示说明。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Status {
    /// 总开关关闭。
    #[default]
    Disabled,
    /// 已开启但还没录任何键。
    NoBindings,
    /// 全部注册成功。
    Active,
    /// 部分键注册失败（多为被别的程序占用）。
    Partial,
    /// 全部注册失败。
    Failed,
    /// 当前平台/桌面无法初始化全局热键（如纯 Wayland）。
    Unsupported,
}

struct Service {
    /// 保留 manager 即保持热键注册；替换/丢弃时旧热键随之注销。
    _manager: Option<GlobalHotKeyManager>,
    ids: HashMap<u32, Slot>,
}

impl Global for Service {}

impl Service {
    fn empty() -> Self {
        Self {
            _manager: None,
            ids: HashMap::new(),
        }
    }
}

/// 把应用内规范存储串（如 `ctrl-alt-m`）解析成系统热键。
///
/// 要求至少一个 Ctrl/Alt/Command 修饰键，避免把裸字母或 F 键注册成全局热键。
pub fn parse_hotkey(source: &str) -> Option<HotKey> {
    let source = source.trim();
    if source.is_empty() {
        return None;
    }
    let mut control = false;
    let mut alt = false;
    let mut shift = false;
    let mut meta = false;
    let mut key: Option<String> = None;
    for part in source.split('-') {
        let part = part.trim().to_ascii_lowercase();
        if part.is_empty() {
            return None;
        }
        match part.as_str() {
            "ctrl" | "control" => control = true,
            "alt" | "option" => alt = true,
            "shift" => shift = true,
            "cmd" | "command" | "super" | "win" | "meta" => meta = true,
            "secondary" => {
                if cfg!(target_os = "macos") {
                    meta = true;
                } else {
                    control = true;
                }
            }
            // 全局热键不支持 Fn 修饰键，宁可不注册也别绑成错误的键。
            "fn" | "function" => return None,
            _ => {
                if key.is_some() {
                    return None;
                }
                key = Some(part);
            }
        }
    }
    let key = key?;
    if !(control || alt || meta) {
        return None;
    }
    let code = code_from_token(&key)?;
    let mut mods = Modifiers::empty();
    if control {
        mods |= Modifiers::CONTROL;
    }
    if alt {
        mods |= Modifiers::ALT;
    }
    if shift {
        mods |= Modifiers::SHIFT;
    }
    if meta {
        mods |= Modifiers::META;
    }
    Some(HotKey::new(Some(mods), code))
}

/// 应用内键名 → 系统物理键。只覆盖常用键与标点，认不出就拒绝绑定。
fn code_from_token(token: &str) -> Option<Code> {
    if token.chars().count() == 1 {
        return match token.as_bytes()[0] {
            b'a' => Some(Code::KeyA),
            b'b' => Some(Code::KeyB),
            b'c' => Some(Code::KeyC),
            b'd' => Some(Code::KeyD),
            b'e' => Some(Code::KeyE),
            b'f' => Some(Code::KeyF),
            b'g' => Some(Code::KeyG),
            b'h' => Some(Code::KeyH),
            b'i' => Some(Code::KeyI),
            b'j' => Some(Code::KeyJ),
            b'k' => Some(Code::KeyK),
            b'l' => Some(Code::KeyL),
            b'm' => Some(Code::KeyM),
            b'n' => Some(Code::KeyN),
            b'o' => Some(Code::KeyO),
            b'p' => Some(Code::KeyP),
            b'q' => Some(Code::KeyQ),
            b'r' => Some(Code::KeyR),
            b's' => Some(Code::KeyS),
            b't' => Some(Code::KeyT),
            b'u' => Some(Code::KeyU),
            b'v' => Some(Code::KeyV),
            b'w' => Some(Code::KeyW),
            b'x' => Some(Code::KeyX),
            b'y' => Some(Code::KeyY),
            b'z' => Some(Code::KeyZ),
            b'0' => Some(Code::Digit0),
            b'1' => Some(Code::Digit1),
            b'2' => Some(Code::Digit2),
            b'3' => Some(Code::Digit3),
            b'4' => Some(Code::Digit4),
            b'5' => Some(Code::Digit5),
            b'6' => Some(Code::Digit6),
            b'7' => Some(Code::Digit7),
            b'8' => Some(Code::Digit8),
            b'9' => Some(Code::Digit9),
            b',' => Some(Code::Comma),
            b'.' => Some(Code::Period),
            b'/' => Some(Code::Slash),
            b';' => Some(Code::Semicolon),
            b'\'' => Some(Code::Quote),
            b'[' => Some(Code::BracketLeft),
            b']' => Some(Code::BracketRight),
            b'\\' => Some(Code::Backslash),
            b'-' => Some(Code::Minus),
            b'=' => Some(Code::Equal),
            b'`' => Some(Code::Backquote),
            _ => None,
        };
    }
    Some(match token {
        "space" => Code::Space,
        "enter" | "return" => Code::Enter,
        "escape" => Code::Escape,
        "tab" => Code::Tab,
        "backspace" => Code::Backspace,
        "delete" | "del" => Code::Delete,
        "insert" | "ins" => Code::Insert,
        "home" => Code::Home,
        "end" => Code::End,
        "pageup" | "pgup" | "prior" => Code::PageUp,
        "pagedown" | "pgdn" | "next" => Code::PageDown,
        "left" | "arrowleft" => Code::ArrowLeft,
        "right" | "arrowright" => Code::ArrowRight,
        "up" | "arrowup" => Code::ArrowUp,
        "down" | "arrowdown" => Code::ArrowDown,
        "comma" => Code::Comma,
        "period" => Code::Period,
        "slash" => Code::Slash,
        "semicolon" => Code::Semicolon,
        "quote" => Code::Quote,
        "minus" => Code::Minus,
        "equal" => Code::Equal,
        "backquote" | "grave" => Code::Backquote,
        "backslash" => Code::Backslash,
        "bracketleft" | "leftbracket" => Code::BracketLeft,
        "bracketright" | "rightbracket" => Code::BracketRight,
        "f1" => Code::F1,
        "f2" => Code::F2,
        "f3" => Code::F3,
        "f4" => Code::F4,
        "f5" => Code::F5,
        "f6" => Code::F6,
        "f7" => Code::F7,
        "f8" => Code::F8,
        "f9" => Code::F9,
        "f10" => Code::F10,
        "f11" => Code::F11,
        "f12" => Code::F12,
        "f13" => Code::F13,
        "f14" => Code::F14,
        "f15" => Code::F15,
        "f16" => Code::F16,
        "f17" => Code::F17,
        "f18" => Code::F18,
        "f19" => Code::F19,
        "f20" => Code::F20,
        "f21" => Code::F21,
        "f22" => Code::F22,
        "f23" => Code::F23,
        "f24" => Code::F24,
        _ => return None,
    })
}

fn log_register_failure(slot: Slot, detail: &str) {
    log_event(
        LogLevel::Warn,
        LogTopic::App,
        "global_hotkey_register_failed",
        &[("slot", slot.element_id()), ("detail", detail)],
    );
}

/// 按配置重新注册全部全局快捷键；返回给设置页展示的状态。
pub fn apply(cx: &mut App, settings: &Settings) -> Status {
    // 先替换成空服务：旧 manager 在这里被丢弃并注销旧热键。
    cx.set_global(Service::empty());
    if !settings.global_shortcuts_enabled {
        return Status::Disabled;
    }

    let mut wanted: Vec<(Slot, HotKey)> = Vec::new();
    let mut seen = HashSet::new();
    for slot in Slot::ALL {
        let source = shortcuts::global_keystroke_of(settings, slot);
        if source.is_empty() {
            continue;
        }
        let Some(hotkey) = parse_hotkey(source) else {
            log_register_failure(slot, "unparseable");
            continue;
        };
        // 同键只保留靠前的槽位（UI 已拦，防手改配置）。
        if seen.insert(hotkey.id()) {
            wanted.push((slot, hotkey));
        }
    }
    if wanted.is_empty() {
        return Status::NoBindings;
    }

    let manager = match GlobalHotKeyManager::new() {
        Ok(manager) => manager,
        Err(error) => {
            log_event(
                LogLevel::Warn,
                LogTopic::App,
                "global_hotkey_manager_failed",
                &[("detail", &format!("{error:#}"))],
            );
            return Status::Unsupported;
        }
    };
    let mut ids = HashMap::new();
    let mut failed = 0usize;
    for (slot, hotkey) in wanted {
        match manager.register(hotkey) {
            Ok(()) => {
                ids.insert(hotkey.id(), slot);
            }
            Err(error) => {
                failed += 1;
                log_register_failure(slot, &format!("{error:#}"));
            }
        }
    }
    let status = if ids.is_empty() {
        Status::Failed
    } else if failed > 0 {
        Status::Partial
    } else {
        Status::Active
    };
    cx.set_global(Service {
        _manager: Some(manager),
        ids,
    });
    status
}

/// 排空系统热键事件，把按下的键翻译成对应的动作槽位。
pub fn drain_events(cx: &mut App) -> Vec<Slot> {
    let Some(service) = cx.try_global::<Service>() else {
        return Vec::new();
    };
    let mut actions = Vec::new();
    while let Ok(event) = GlobalHotKeyEvent::receiver().try_recv() {
        if event.state() != HotKeyState::Pressed {
            continue;
        }
        if let Some(slot) = service.ids.get(&event.id()) {
            actions.push(*slot);
        }
    }
    actions
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_common_shortcuts_with_required_modifier() {
        let hotkey = parse_hotkey("ctrl-alt-space").expect("应能解析");
        assert_eq!(hotkey.key, Code::Space);
        assert!(hotkey.mods.contains(Modifiers::CONTROL));
        assert!(hotkey.mods.contains(Modifiers::ALT));

        let hotkey = parse_hotkey("secondary-shift-left").expect("应能解析");
        assert_eq!(hotkey.key, Code::ArrowLeft);
        assert!(hotkey.mods.contains(Modifiers::SHIFT));
        if cfg!(target_os = "macos") {
            assert!(hotkey.mods.contains(Modifiers::META));
        } else {
            assert!(hotkey.mods.contains(Modifiers::CONTROL));
        }
    }

    #[test]
    fn rejects_bare_keys_and_shift_only_shortcuts() {
        assert!(parse_hotkey("space").is_none());
        assert!(parse_hotkey("shift-a").is_none());
        assert!(parse_hotkey("ctrl-shift").is_none());
        assert!(parse_hotkey("ctrl-fn-k").is_none());
        assert!(parse_hotkey("ctrl-notakey").is_none());
    }

    #[test]
    fn parses_function_and_punctuation_keys() {
        assert_eq!(parse_hotkey("alt-f24").unwrap().key, Code::F24);
        assert_eq!(parse_hotkey("ctrl-alt-comma").unwrap().key, Code::Comma);
        assert_eq!(parse_hotkey("cmd-period").unwrap().key, Code::Period);
    }
}
