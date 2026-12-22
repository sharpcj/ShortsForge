//! 全局键盘监听：把按键事件翻译成高层快捷键消息。
//!
//! 监听器不消费事件（widget 仍可正常输入文本）；具体是否响应由 `update` 根据
//! 当前模态、焦点与输入框状态决定。

use iced::event::{self, Event};
use iced::keyboard::{self, Key, key::Named};
use iced::window;
use iced::Subscription;

use crate::message::Message;

pub fn subscription() -> Subscription<Message> {
    event::listen_with(listen)
}

fn listen(event: Event, status: event::Status, _window: window::Id) -> Option<Message> {
    let Event::Keyboard(keyboard::Event::KeyPressed {
        key,
        modifiers,
        repeat,
        ..
    }) = event
    else {
        return None;
    };

    let is_command = modifiers.command() && !modifiers.alt();

    // 事件已被焦点控件消费（文本输入、文本域编辑、IME 组字提交、按钮激活等）时，
    // 不再触发全局单键快捷键（⌘ 组合键仍保留，由 update 结合文本焦点状态判断）。
    if !is_command && status == event::Status::Captured {
        return None;
    }

    // 主修饰键：macOS 为 ⌘，其他平台为 Ctrl
    if is_command {
        if repeat {
            return None;
        }
        if let Key::Named(Named::Enter) = key {
            return Some(Message::KeyModEnter);
        }
        if let Key::Character(c) = &key {
            let ch = c.chars().next()?.to_ascii_lowercase();
            if ch.is_ascii_digit() {
                let d = ch.to_digit(10)? as u8;
                return Some(Message::KeyDigit(d));
            }
            if matches!(ch, 'k' | 'b' | 'n' | 'a' | 's') {
                return Some(Message::KeyMod(ch));
            }
        }
        return None;
    }

    // Alt + ←/→：移动当前焦点的参考图顺序（不涉及文本输入）
    if modifiers.alt() && !modifiers.command() && !modifiers.control() && !modifiers.logo() {
        return match &key {
            Key::Named(Named::ArrowLeft) => Some(Message::KeyRefMove(-1)),
            Key::Named(Named::ArrowRight) => Some(Message::KeyRefMove(1)),
            _ => None,
        };
    }

    // 含 Ctrl / Alt 的其他非主修饰组合交给输入控件或忽略
    if modifiers.control() || modifiers.alt() || modifiers.logo() {
        return None;
    }

    match &key {
        Key::Named(Named::Escape) => Some(Message::KeyEscape),
        Key::Named(Named::Tab) => Some(Message::KeyTab(modifiers.shift())),
        Key::Named(Named::Enter) => {
            if repeat {
                None
            } else {
                Some(Message::KeyActivate)
            }
        }
        Key::Named(Named::Space) => Some(Message::KeySpace),
        Key::Named(Named::Delete) | Key::Named(Named::Backspace) => Some(Message::KeyDelete),
        Key::Named(Named::ArrowLeft) => Some(Message::KeyArrow(-1)),
        Key::Named(Named::ArrowUp) => Some(Message::KeyArrow(-1)),
        Key::Named(Named::ArrowRight) => Some(Message::KeyArrow(1)),
        Key::Named(Named::ArrowDown) => Some(Message::KeyArrow(1)),
        Key::Character(c) => {
            let s = c.as_str();
            if s.eq_ignore_ascii_case("b") {
                Some(Message::KeyFavorite)
            } else if s == "?" {
                Some(Message::KeyHelp)
            } else {
                None
            }
        }
        _ => None,
    }
}
