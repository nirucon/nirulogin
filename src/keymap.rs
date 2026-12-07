//! NIRULOGIN's keys, for the help overlay (`F1`) and its tests.
//!
//! The greeter is not an ordinary app: every typed character belongs to
//! the username or the password, and the greeter cannot be quit or closed.
//! So of the suite's standard keys only `F1` (show the keys) applies: `?`
//! and `/` type, `Esc` keeps clearing the password (or cancelling an extra
//! PAM prompt), and `Ctrl+Q` and `Ctrl+W` do nothing. The keys below are
//! what the event loop in `main.rs` does; the table only lists them, apart
//! from `F1`, which is looked up here.
use crate::paint::{Fonts, Painter};
use crate::theme::Theme;
use nirukit::keys::{sym, Help, Keymap};
use nirukit::shell::KeyEv;
use winit::keyboard::{Key, NamedKey};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum K {
    Help,
    SignIn,
    Focus,
    Layout,
    Activate,
    Clear,
    Delete,
    Choose,
}

pub fn table() -> Keymap<K> {
    Keymap::new()
        .bind("F1", K::Help, "Show the keys")
        .bind(
            "Enter",
            K::SignIn,
            "Sign in, answer an extra question, or press the focused button",
        )
        .bind(
            "Tab, Shift+Tab",
            K::Focus,
            "Move between username, password, layout, Power off and Restart",
        )
        .bind(
            "F2, Ctrl+Space",
            K::Layout,
            "Switch the keyboard layout (never typed)",
        )
        .bind(
            "Esc",
            K::Clear,
            "Clear the password, cancel an extra question or close a question",
        )
        .bind("Backspace", K::Delete, "Delete the last character")
        .section("Buttons")
        .bind(
            "Space",
            K::Activate,
            "Press the focused layout, Power off or Restart button",
        )
        .bind(
            "Left, Right, ~Up, ~Down",
            K::Choose,
            "In the Power off or Restart question: Cancel or go ahead (also Tab)",
        )
}

/// A winit key as NIRUKIT's key event, for the key table and the overlay.
pub fn kit_key(key: &Key, text: Option<&str>, ctrl: bool, shift: bool) -> KeyEv {
    let named = |n: &NamedKey| -> Option<u32> {
        Some(match n {
            NamedKey::Escape => sym::ESCAPE,
            NamedKey::Enter => sym::RETURN,
            NamedKey::Tab => sym::TAB,
            NamedKey::Space => sym::SPACE,
            NamedKey::Backspace => sym::BACKSPACE,
            NamedKey::Delete => sym::DELETE,
            NamedKey::Home => sym::HOME,
            NamedKey::End => sym::END,
            NamedKey::ArrowLeft => sym::LEFT,
            NamedKey::ArrowRight => sym::RIGHT,
            NamedKey::ArrowUp => sym::UP,
            NamedKey::ArrowDown => sym::DOWN,
            NamedKey::PageUp => sym::PAGE_UP,
            NamedKey::PageDown => sym::PAGE_DOWN,
            NamedKey::F1 => sym::F1,
            NamedKey::F2 => sym::f(2),
            NamedKey::F3 => sym::f(3),
            NamedKey::F4 => sym::f(4),
            NamedKey::F5 => sym::f(5),
            NamedKey::F6 => sym::f(6),
            NamedKey::F7 => sym::f(7),
            NamedKey::F8 => sym::f(8),
            NamedKey::F9 => sym::f(9),
            NamedKey::F10 => sym::f(10),
            NamedKey::F11 => sym::f(11),
            NamedKey::F12 => sym::f(12),
            _ => return None,
        })
    };
    let keysym = |c: char| -> u32 {
        if (c as u32) < 0x100 {
            c as u32
        } else {
            0x0100_0000 + c as u32
        }
    };
    let (s, ch) = match key {
        Key::Named(NamedKey::Space) => (sym::SPACE, Some(' ')),
        Key::Named(n) => (named(n).unwrap_or(0), None),
        Key::Character(c) => {
            let c = c.chars().next();
            (c.map(keysym).unwrap_or(0), c)
        }
        _ => (0, None),
    };
    // What the key types (without Ctrl); else the character of the key.
    let ch = text
        .and_then(|t| t.chars().next())
        .filter(|c| !c.is_control())
        .or(ch);
    let base = match ch {
        Some(c) if !matches!(key, Key::Named(_)) => keysym(c.to_ascii_lowercase()),
        _ => s,
    };
    KeyEv {
        sym: s,
        ctrl,
        shift,
        alt: false,
        logo: false,
        base,
        ch,
    }
}

/// Paint the help overlay over the form monitor's pixels, in the
/// greeter's colours.
pub fn paint_help(
    painter: &mut Painter,
    fonts: &Fonts,
    theme: &Theme,
    help: &mut Help,
    map: &Keymap<K>,
    font_px: f32,
) {
    use nirukit::canvas::{Canvas, Rect};
    let (w, h) = (painter.width() as i32, painter.height() as i32);
    let pixels = painter.pixels_mut();
    let len = pixels.len();
    if len < (w.max(0) * h.max(0)) as usize || w < 1 || h < 1 {
        return;
    }
    let bg = theme.background.pixel();
    let kit = nirukit::theme::Theme {
        name: "nirulogin".into(),
        palette: nirukit::theme::Palette {
            background: bg,
            surface: theme.surface.pixel(),
            panel: theme.surface.pixel(),
            foreground: theme.foreground.pixel(),
            muted: theme.muted.pixel(),
            border: theme.border.pixel(),
            accent: theme.accent.pixel(),
            success: theme.accent.pixel(),
            warning: theme.accent.pixel(),
            error: theme.error.pixel(),
            disabled: theme.muted.pixel(),
            light: nirukit::theme::luminance(bg) > 0.5,
        },
        font_px,
        font_path: None,
    };
    // SAFETY: the canvas draws into the painter's pixels and is dropped at
    // the end of this function, before the painter is used again.
    let mut cv = unsafe { Canvas::from_raw(pixels.as_mut_ptr(), len) };
    let area = Rect::new(0, 0, w, h);
    cv.set_tile(area);
    let mut text = fonts.regular.text();
    let mut f = nirukit::shell::Frame {
        cv: &mut cv,
        text: &mut text,
        theme: &kit,
    };
    help.paint(&mut f, area, "NIRULOGIN keys", map);
}

#[cfg(test)]
mod tests {
    use super::*;
    use winit::keyboard::SmolStr;

    fn ch(c: &str, ctrl: bool, shift: bool) -> KeyEv {
        let text = if ctrl { None } else { Some(c) };
        kit_key(&Key::Character(SmolStr::new(c)), text, ctrl, shift)
    }

    #[test]
    fn the_table_has_no_problems() {
        assert!(table().problems().is_empty(), "{:?}", table().problems());
    }

    #[test]
    fn only_f1_shows_the_help() {
        let m = table();
        let f1 = kit_key(&Key::Named(NamedKey::F1), None, false, false);
        assert_eq!(m.lookup(&f1), Some(K::Help));
        // These type into the field (or do nothing) and never open the help,
        // quit or close the greeter.
        for (c, ctrl, shift) in [
            ("?", false, true),
            ("/", false, false),
            ("q", false, false),
            ("q", true, false),
            ("w", true, false),
            ("f", true, false),
        ] {
            assert_eq!(m.lookup(&ch(c, ctrl, shift)), None, "{c} ctrl={ctrl}");
        }
        let esc = kit_key(&Key::Named(NamedKey::Escape), None, false, false);
        assert_eq!(m.lookup(&esc), Some(K::Clear));
    }

    #[test]
    fn the_layout_keys_match_the_event_loop() {
        let m = table();
        let f2 = kit_key(&Key::Named(NamedKey::F2), None, false, false);
        assert_eq!(m.lookup(&f2), Some(K::Layout));
        let cs = kit_key(&Key::Named(NamedKey::Space), Some(" "), true, false);
        assert_eq!(m.lookup(&cs), Some(K::Layout));
    }

    #[test]
    fn a_typed_character_keeps_its_text() {
        let k = ch("?", false, true);
        assert_eq!(k.ch, Some('?'));
        let k = kit_key(&Key::Character(SmolStr::new("å")), Some("å"), false, false);
        assert_eq!(k.ch, Some('å'));
    }

    #[test]
    fn the_help_lists_f1_first() {
        let help = table().help();
        assert_eq!(help[0].rows[0], ("F1".to_string(), "Show the keys"));
        assert!(help.iter().any(|s| s.name == "Buttons"));
    }
}
