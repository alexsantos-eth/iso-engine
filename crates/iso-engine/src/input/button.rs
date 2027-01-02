use macroquad::prelude::{KeyCode, is_key_down, is_key_pressed};

/// One thing a player can press.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub enum Button {
    /// A key of the keyboard.
    Key(KeyCode),
}

/// The keys a player can choose by default: all but those a settings screen, the system or no keyboard needs.
pub const BINDABLE_KEYS: [KeyCode; 90] = [
    KeyCode::Space,
    KeyCode::Apostrophe,
    KeyCode::Comma,
    KeyCode::Minus,
    KeyCode::Period,
    KeyCode::Slash,
    KeyCode::Key0,
    KeyCode::Key1,
    KeyCode::Key2,
    KeyCode::Key3,
    KeyCode::Key4,
    KeyCode::Key5,
    KeyCode::Key6,
    KeyCode::Key7,
    KeyCode::Key8,
    KeyCode::Key9,
    KeyCode::Semicolon,
    KeyCode::Equal,
    KeyCode::A,
    KeyCode::B,
    KeyCode::C,
    KeyCode::D,
    KeyCode::E,
    KeyCode::F,
    KeyCode::G,
    KeyCode::H,
    KeyCode::I,
    KeyCode::J,
    KeyCode::K,
    KeyCode::L,
    KeyCode::M,
    KeyCode::N,
    KeyCode::O,
    KeyCode::P,
    KeyCode::Q,
    KeyCode::R,
    KeyCode::S,
    KeyCode::T,
    KeyCode::U,
    KeyCode::V,
    KeyCode::W,
    KeyCode::X,
    KeyCode::Y,
    KeyCode::Z,
    KeyCode::LeftBracket,
    KeyCode::Backslash,
    KeyCode::RightBracket,
    KeyCode::GraveAccent,
    KeyCode::Enter,
    KeyCode::Tab,
    KeyCode::Insert,
    KeyCode::Delete,
    KeyCode::Right,
    KeyCode::Left,
    KeyCode::Down,
    KeyCode::Up,
    KeyCode::PageUp,
    KeyCode::PageDown,
    KeyCode::Home,
    KeyCode::End,
    KeyCode::F1,
    KeyCode::F2,
    KeyCode::F3,
    KeyCode::F4,
    KeyCode::F5,
    KeyCode::F6,
    KeyCode::F7,
    KeyCode::F8,
    KeyCode::F9,
    KeyCode::F10,
    KeyCode::Kp0,
    KeyCode::Kp1,
    KeyCode::Kp2,
    KeyCode::Kp3,
    KeyCode::Kp4,
    KeyCode::Kp5,
    KeyCode::Kp6,
    KeyCode::Kp7,
    KeyCode::Kp8,
    KeyCode::Kp9,
    KeyCode::KpDecimal,
    KeyCode::KpDivide,
    KeyCode::KpMultiply,
    KeyCode::KpSubtract,
    KeyCode::KpAdd,
    KeyCode::KpEnter,
    KeyCode::LeftShift,
    KeyCode::RightShift,
    KeyCode::LeftControl,
    KeyCode::RightControl,
];

impl Button {
    /// Whether it is held down now.
    pub fn is_down(self) -> bool {
        let Self::Key(key) = self;
        is_key_down(key)
    }

    /// Whether it went down this frame.
    pub fn is_pressed(self) -> bool {
        let Self::Key(key) = self;
        is_key_pressed(key)
    }

    /// The name it is saved under.
    pub fn id(self) -> String {
        let Self::Key(key) = self;
        format!("{key:?}")
    }

    /// The button saved as `id`, if it is one of `keys`.
    pub fn from_id(id: &str, keys: &[KeyCode]) -> Option<Self> {
        keys.iter()
            .map(|key| Self::Key(*key))
            .find(|button| button.id() == id)
    }

    /// The name of a key that has a word printed on it, such as `page_up`; `None` for letters, digits and signs.
    pub const fn word(self) -> Option<&'static str> {
        let Self::Key(key) = self;
        Some(match key {
            KeyCode::Space => "space",
            KeyCode::Enter => "enter",
            KeyCode::Tab => "tab",
            KeyCode::Escape => "escape",
            KeyCode::Backspace => "backspace",
            KeyCode::Insert => "insert",
            KeyCode::Delete => "delete",
            KeyCode::Up => "up",
            KeyCode::Down => "down",
            KeyCode::Left => "left",
            KeyCode::Right => "right",
            KeyCode::PageUp => "page_up",
            KeyCode::PageDown => "page_down",
            KeyCode::Home => "home",
            KeyCode::End => "end",
            KeyCode::LeftShift => "left_shift",
            KeyCode::RightShift => "right_shift",
            KeyCode::LeftControl => "left_control",
            KeyCode::RightControl => "right_control",
            KeyCode::KpEnter => "pad_enter",
            _ => return None,
        })
    }

    /// What is printed on it, with its words in English.
    pub fn label(self) -> String {
        self.label_with(|word| {
            let mut text = word.replace('_', " ");
            text[..1].make_ascii_uppercase();
            text
        })
    }

    /// What is printed on it, with each [`word`](Self::word) in the language of the player.
    pub fn label_with(self, translate: impl Fn(&str) -> String) -> String {
        if let Some(word) = self.word() {
            return translate(word);
        }
        let Self::Key(key) = self;
        let sign = match key {
            KeyCode::Apostrophe => "'",
            KeyCode::Comma => ",",
            KeyCode::Minus => "-",
            KeyCode::Period => ".",
            KeyCode::Slash => "/",
            KeyCode::Semicolon => ";",
            KeyCode::Equal => "=",
            KeyCode::LeftBracket => "[",
            KeyCode::Backslash => "\\",
            KeyCode::RightBracket => "]",
            KeyCode::GraveAccent => "`",
            KeyCode::KpDecimal => "Num .",
            KeyCode::KpDivide => "Num /",
            KeyCode::KpMultiply => "Num *",
            KeyCode::KpSubtract => "Num -",
            KeyCode::KpAdd => "Num +",
            _ => {
                let id = self.id();
                return match (id.strip_prefix("Key"), id.strip_prefix("Kp")) {
                    (Some(digit), _) => digit.to_owned(),
                    (_, Some(digit)) => format!("Num {digit}"),
                    _ => id,
                };
            }
        };
        sign.to_owned()
    }
}

#[cfg(test)]
#[path = "button.test.rs"]
mod tests;
