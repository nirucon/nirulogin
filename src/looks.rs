//! The looks added in NIRULOGIN 0.4: `chrome`, `deck` and `studio`.
//!
//! A look only changes how the screen is drawn. Every look has the same
//! controls in the same Tab order (username, password with the layout
//! placeholder, the layout switch, Power off and Restart behind their
//! confirmation), the same keys, the same Caps Lock warning and the same
//! messages; `main.rs` handles input exactly as for `ascii` and `classic`.
//!
//! Each look is drawn in two layers:
//! - a static base, painted once per monitor layout: background or
//!   wallpaper, raster bars and logo, the panel, the card;
//! - the live parts, painted on every redraw: clock, fields, caret,
//!   button, messages and controls.
//!
//! So after an intro only the clock and the caret change. Only `chrome`
//! animates (a short reveal, then a rare glint), and only inside its logo.
//!
//! Safety net: a look that does not fit the monitor is not used (`fits`),
//! and a look that panics while painting is replaced by `ascii` (see
//! `guarded`), so the login screen is never blank.

use crate::display::Rect;
use crate::paint::{Fonts, Painter};
use crate::power::PowerAction;
use crate::theme::{contrast, readable, Color, Style, Theme};
use crate::{chrome, deck, draw_power_icon, haxx, studio, Choice, Field, Layout, Ui};
use nirukit::icons as nf;
use std::panic::{catch_unwind, AssertUnwindSafe};
use zeroize::Zeroizing;

/// Where a look's own parts sit on the form monitor.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Geom {
    Plain,
    Chrome(chrome::Geom),
    Deck(deck::Geom),
    Studio(studio::Geom),
    Haxx(haxx::Geom),
}

/// True for the looks this module draws.
pub fn is_new(style: Style) -> bool {
    matches!(
        style,
        Style::Chrome | Style::Deck | Style::Studio | Style::HaxxrainCalm
    )
}

/// The layout of a new look, or `None` when it does not fit.
pub fn layout(ui: &Ui, style: Style, width: u32, height: u32) -> Option<Layout> {
    let l = match style {
        Style::Chrome => chrome::layout(ui, width, height),
        Style::Deck => deck::layout(ui, width, height),
        Style::Studio => studio::layout(ui, width, height),
        Style::HaxxrainCalm => haxx::layout(ui, width, height),
        _ => None,
    }?;
    fits(&l, width, height).then_some(l)
}

/// The style to use on a `width` x `height` form monitor: the requested
/// one, or `ascii` when a new look would not fit there.
pub fn effective(ui: &Ui, requested: Style, width: u32, height: u32) -> Style {
    if is_new(requested) && layout(ui, requested, width, height).is_none() {
        Style::Ascii
    } else {
        requested
    }
}

/// Every control is on the monitor and the form parts do not overlap the
/// bottom controls.
pub fn fits(l: &Layout, width: u32, height: u32) -> bool {
    let (w, h) = (width as f32, height as f32);
    let inside = |r: (f32, f32, f32, f32)| {
        r.0 >= 0.0 && r.1 >= 0.0 && r.0 + r.2 <= w && r.1 + r.3 <= h && r.2 > 0.0 && r.3 > 0.0
    };
    let fr = |r: (i32, i32, i32, i32)| (r.0 as f32, r.1 as f32, r.2 as f32, r.3 as f32);
    let user = (l.left, l.user_y, l.column_w, l.field_h);
    let pass = (l.left, l.pass_y, l.column_w, l.field_h);
    let parts = [
        user,
        pass,
        l.button,
        fr(l.language),
        fr(l.power_off),
        fr(l.reboot),
    ];
    if !parts.iter().all(|r| inside(*r)) {
        return false;
    }
    let overlap = |a: (f32, f32, f32, f32), b: (f32, f32, f32, f32)| {
        a.0 < b.0 + b.2 && b.0 < a.0 + a.2 && a.1 < b.1 + b.3 && b.1 < a.1 + a.3
    };
    for a in [user, pass, l.button] {
        for b in [fr(l.language), fr(l.power_off), fr(l.reboot)] {
            if overlap(a, b) {
                return false;
            }
        }
    }
    !overlap(fr(l.power_off), fr(l.reboot))
        && !overlap(fr(l.language), fr(l.power_off))
        && !overlap(user, pass)
        && !overlap(pass, l.button)
}

/// Run `f`; a panic in it is caught and reported as `None`, so a broken
/// look can be replaced by `ascii` instead of taking the greeter down.
pub fn guarded<T>(what: &str, f: impl FnOnce() -> T) -> Option<T> {
    match catch_unwind(AssertUnwindSafe(f)) {
        Ok(value) => Some(value),
        Err(_) => {
            eprintln!("nirulogin: the {what} look failed; showing the ascii look");
            None
        }
    }
}

/// Paint a new look's static base for the form monitor over `backdrop`
/// (the darkened wallpaper) or the background colour.
pub fn paint_base(
    ui: &Ui,
    style: Style,
    form: Rect,
    backdrop: Option<&[u32]>,
    fonts: &Fonts,
    anim: &mut chrome::Anim,
    rain: &mut haxx::Anim,
) -> Vec<u32> {
    let mut p = Painter::new(form.w, form.h);
    p.clear_with(backdrop, ui.theme.background);
    let l = ui.layout(form.w, form.h);
    let wallpaper = backdrop.is_some();
    match (style, l.look) {
        (Style::Chrome, Geom::Chrome(g)) => {
            chrome::paint_base(&mut p, &ui.theme, &g, wallpaper, anim)
        }
        (Style::Deck, Geom::Deck(g)) => deck::paint_base(&mut p, &ui.theme, &g, wallpaper),
        (Style::Studio, Geom::Studio(g)) => {
            studio::paint_base(&mut p, &ui.theme, fonts, &g, wallpaper)
        }
        (Style::HaxxrainCalm, Geom::Haxx(g)) => {
            haxx::paint_base(&mut p, &ui.theme, &g, &ui.clock, rain)
        }
        _ => {}
    }
    p.into_pixels()
}

/// Paint a monitor without the form (already holding its background).
pub fn paint_other(ui: &Ui, style: Style, p: &mut Painter, fonts: &Fonts, wallpaper: bool) {
    match style {
        Style::Chrome => chrome::paint_other(p, &ui.theme, wallpaper),
        Style::Deck => deck::paint_other(p, &ui.theme, fonts, wallpaper),
        Style::Studio => studio::paint_other(p, &ui.theme, fonts, wallpaper),
        Style::HaxxrainCalm => haxx::paint_other(p, &ui.theme),
        _ => {}
    }
}

/// Draw the live parts of a new look over its base.
pub fn draw(ui: &Ui, p: &mut Painter, fonts: &Fonts, l: &Layout) {
    match l.look {
        Geom::Chrome(g) => chrome::draw(ui, p, fonts, l, &g),
        Geom::Deck(g) => deck::draw(ui, p, fonts, l, &g),
        Geom::Studio(g) => studio::draw(ui, p, fonts, l, &g),
        Geom::Haxx(_) => haxx::draw(ui, p, fonts, l),
        Geom::Plain => {}
    }
}

/// How a look draws the form: labels, fields, button and messages.
#[derive(Clone, Copy, Debug)]
pub struct Skin {
    pub label: Color,
    /// Labels in capitals with a little letter spacing (engraved).
    pub caps_labels: bool,
    pub field: Color,
    pub line: Color,
    pub focus: Color,
    pub focus_width: u32,
    pub radius: f32,
    pub text: Color,
    pub placeholder: Color,
    pub button: Color,
    pub button_line: Option<Color>,
    pub button_text: Color,
    pub busy: Color,
    pub busy_text: Color,
    pub error: Color,
    pub notice: Color,
    pub detail: Color,
    /// A hard drop shadow under fields and button: colour and offset.
    pub shadow: Option<(Color, i32)>,
    /// Line icons in the fields (user, lock), in this colour.
    pub icons: Option<Color>,
    /// A lamp on the button: lit and unlit colour.
    pub lamp: Option<(Color, Color)>,
    /// "Caps Lock is on" at the right end of the password label row
    /// instead of under the field.
    pub caps_right: bool,
}

fn label_text(text: &str, caps: bool) -> String {
    if caps {
        text.to_uppercase()
    } else {
        text.to_string()
    }
}

#[allow(clippy::too_many_arguments)]
fn field_box(p: &mut Painter, k: &Skin, x: f32, y: f32, w: f32, h: f32, focused: bool, scale: f32) {
    if let Some((shadow, off)) = k.shadow {
        let off = (off as f32 * scale).round().max(1.0);
        p.fill(
            (x + off) as i32,
            (y + off) as i32,
            w as u32,
            h as u32,
            shadow,
        );
    }
    let line = if focused { k.focus } else { k.line };
    if k.radius > 0.0 {
        p.rounded(x, y, w, h, k.radius, k.field);
        p.rounded_stroke(x, y, w, h, k.radius, line);
        if focused && k.focus_width > 1 {
            p.rounded_stroke(
                x + 1.0,
                y + 1.0,
                w - 2.0,
                h - 2.0,
                (k.radius - 1.0).max(0.0),
                line,
            );
        }
    } else {
        p.fill(x as i32, y as i32, w as u32, h as u32, k.field);
        p.border(x as i32, y as i32, w as u32, h as u32, line);
        if focused {
            for i in 1..k.focus_width as i32 {
                p.border(
                    x as i32 + i,
                    y as i32 + i,
                    (w as i32 - 2 * i).max(1) as u32,
                    (h as i32 - 2 * i).max(1) as u32,
                    line,
                );
            }
        }
    }
}

/// The size of a Nirufont icon standing in for a line icon at scale `s`.
pub fn icon_px(s: f32) -> f32 {
    24.0 * s
}

/// A line icon of a person (head and shoulders); Nirufont's `user` when the
/// greeter's font is Nirufont Sans.
pub fn user_icon(p: &mut Painter, fonts: &Fonts, cx: f32, cy: f32, s: f32, c: Color) {
    if p.icon(&fonts.regular, nf::USER, cx, cy, icon_px(s), c) {
        return;
    }
    let t = (1.4 * s).max(1.0);
    p.ring(cx, cy - 3.0 * s, 3.0 * s, t, 0.0, 0.0, c);
    let r = 6.0 * s;
    // Shoulders: the top half of a ring below the head.
    p.ring(cx, cy + 8.0 * s, r, t, std::f32::consts::PI, 1.75, c);
}

/// A line icon of a padlock; Nirufont's `lock` when the greeter's font is
/// Nirufont Sans.
pub fn lock_icon(p: &mut Painter, fonts: &Fonts, cx: f32, cy: f32, s: f32, c: Color) {
    if p.icon(&fonts.regular, nf::LOCK, cx, cy + 2.0 * s, icon_px(s), c) {
        return;
    }
    let t = (1.4 * s).max(1.0);
    p.ring(cx, cy - 2.5 * s, 3.5 * s, t, std::f32::consts::PI, 1.6, c);
    p.line(cx - 3.5 * s, cy - 2.5 * s, cx - 3.5 * s, cy, t, c);
    p.line(cx + 3.5 * s, cy - 2.5 * s, cx + 3.5 * s, cy, t, c);
    p.rounded_stroke(cx - 6.0 * s, cy, 12.0 * s, 9.0 * s, 1.5 * s, c);
    if s > 1.2 {
        p.rounded_stroke(
            cx - 6.0 * s + 1.0,
            cy + 1.0,
            12.0 * s - 2.0,
            9.0 * s - 2.0,
            1.5 * s,
            c,
        );
    }
    p.disc(cx, cy + 4.5 * s, 1.2 * s, c);
}

/// A line icon of a keyboard; Nirufont's `keyboard` when the greeter's font
/// is Nirufont Sans.
pub fn keyboard_icon(p: &mut Painter, fonts: &Fonts, cx: f32, cy: f32, s: f32, c: Color) {
    if p.icon(&fonts.regular, nf::KEYBOARD, cx, cy, icon_px(s), c) {
        return;
    }
    p.rounded_stroke(cx - 8.0 * s, cy - 5.0 * s, 16.0 * s, 10.0 * s, 1.5 * s, c);
    for row in 0..2 {
        for col in 0..4 {
            p.fill(
                (cx - 5.5 * s + col as f32 * 3.4 * s) as i32,
                (cy - 2.5 * s + row as f32 * 2.6 * s) as i32,
                (1.4 * s).max(1.0) as u32,
                (1.2 * s).max(1.0) as u32,
                c,
            );
        }
    }
    p.fill(
        (cx - 4.0 * s) as i32,
        (cy + 2.6 * s) as i32,
        (8.0 * s) as u32,
        (1.2 * s).max(1.0) as u32,
        c,
    );
}

/// The form: labels, both fields with their text and caret, Caps Lock,
/// the sign-in button and the messages. The same strings as `classic`.
pub fn draw_form(ui: &Ui, p: &mut Painter, fonts: &Fonts, l: &Layout, k: &Skin) {
    let s = l.scale;
    let text_size = 15.0 * s;
    let label_size = if k.caps_labels { 11.0 * s } else { 12.0 * s };
    let spacing = if k.caps_labels { 1.6 * s } else { 0.0 };
    let pad = 14.0 * s;
    let icon_w = if k.icons.is_some() { 26.0 * s } else { 0.0 };

    for (field, label_y, y) in [
        (Field::Username, l.user_label, l.user_y),
        (Field::Password, l.pass_label, l.pass_y),
    ] {
        let label = match field {
            Field::Username => "Username",
            _ if ui.pam_prompt.is_some() => "Password / response",
            _ => "Password",
        };
        p.text_spaced(
            &fonts.regular,
            label_size,
            l.left,
            label_y,
            &label_text(label, k.caps_labels),
            k.label,
            spacing,
        );
        let focused = ui.focus == field;
        field_box(p, k, l.left, y, l.column_w, l.field_h, focused, s);
        if let Some(icon) = k.icons {
            let c = if focused { k.focus } else { icon };
            let (cx, cy) = (l.left + pad + 6.0 * s, y + l.field_h / 2.0);
            match field {
                Field::Username => user_icon(p, fonts, cx, cy, s, c),
                _ => lock_icon(p, fonts, cx, cy - 2.0 * s, s, c),
            }
        }
        let tx = l.left + pad + icon_w;
        let baseline = y + (l.field_h / 2.0).floor() + ((15.0 * s) as i32 / 3) as f32;
        let shown: Zeroizing<String> = match field {
            Field::Username => Zeroizing::new(ui.username.clone()),
            _ => {
                let visible = ui.pam_prompt.as_ref().map(|q| !q.secret).unwrap_or(false);
                // A visible PAM prompt is shown as typed; the copy is wiped.
                Zeroizing::new(if visible {
                    ui.password.as_str().to_owned()
                } else {
                    "•".repeat(ui.password.chars().count().min(64))
                })
            }
        };
        if field == Field::Password && ui.password.is_empty() {
            p.text(
                &fonts.regular,
                text_size,
                tx + 2.0,
                baseline,
                &ui.password_placeholder(),
                k.placeholder,
            );
        } else {
            p.text(&fonts.regular, text_size, tx, baseline, &shown, k.text);
        }
        if focused && ui.caret_on {
            let caret_x = tx + p.text_width(&fonts.regular, text_size, &shown);
            p.fill(
                caret_x as i32,
                (y + 10.0 * s) as i32,
                1,
                (l.field_h - 20.0 * s) as u32,
                k.text,
            );
        }
    }
    if ui.caps_lock {
        let size = 11.0 * s;
        // With Nirufont, the solid caps-lock icon leads the warning.
        let icon = nf::solid(nf::CAPS_LOCK);
        let text = if fonts.regular.text().covers(icon) {
            format!("{icon} Caps Lock is on")
        } else {
            "Caps Lock is on".to_string()
        };
        let text = text.as_str();
        if k.caps_right {
            let w = p.text_width(&fonts.regular, size, text);
            p.text(
                &fonts.regular,
                size,
                l.left + l.column_w - w,
                l.pass_label,
                text,
                k.error,
            );
        } else {
            p.text(
                &fonts.regular,
                size,
                l.left,
                l.pass_y + l.field_h + 19.0 * s,
                text,
                k.error,
            );
        }
    }

    // The sign-in button.
    let (bx, by, bw, bh) = l.button;
    let busy = ui.signing && ui.pam_prompt.is_none();
    if let Some((shadow, off)) = k.shadow {
        let off = (off as f32 * s).round().max(1.0);
        p.fill(
            (bx + off) as i32,
            (by + off) as i32,
            bw as u32,
            bh as u32,
            shadow,
        );
    }
    let fill = if busy { k.busy } else { k.button };
    if k.radius > 0.0 {
        p.rounded(bx, by, bw, bh, k.radius, fill);
        if let Some(line) = k.button_line {
            p.rounded_stroke(bx, by, bw, bh, k.radius, line);
        }
    } else {
        p.fill(bx as i32, by as i32, bw as u32, bh as u32, fill);
        if let Some(line) = k.button_line {
            p.border(bx as i32, by as i32, bw as u32, bh as u32, line);
        }
    }
    let label = if busy {
        "Signing in…"
    } else {
        "Press Enter to sign in"
    };
    let colour = if busy { k.busy_text } else { k.button_text };
    let size = 15.0 * s;
    let cy = by + bh / 2.0;
    if let Some((on, off)) = k.lamp {
        // A lamp button: the lamp above the label, lit while ready.
        let lamp_y = cy - 12.0 * s;
        p.disc(bx + bw / 2.0, lamp_y, 7.0 * s, Color::BLACK.mix(off, 0.5));
        p.disc(bx + bw / 2.0, lamp_y, 5.5 * s, if busy { off } else { on });
        if !busy {
            p.disc(
                bx + bw / 2.0 - 1.5 * s,
                lamp_y - 1.5 * s,
                1.8 * s,
                on.shade(0.6),
            );
        }
        p.centered_text(
            &fonts.bold,
            13.0 * s,
            bx + bw / 2.0,
            cy + 14.0 * s,
            label,
            colour,
        );
    } else {
        p.centered_text(
            &fonts.bold,
            size,
            bx + bw / 2.0,
            (by as i32 + bh as i32 / 2 + 5) as f32,
            label,
            colour,
        );
    }
    draw_messages(ui, p, fonts, l, k);
}

fn draw_messages(ui: &Ui, p: &mut Painter, fonts: &Fonts, l: &Layout, k: &Skin) {
    let s = l.scale;
    let (cx, y) = l.message;
    if !ui.error.is_empty() {
        p.centered_text(&fonts.regular, 12.0 * s, cx, y, &ui.error, k.error);
        if !ui.detail.is_empty() {
            p.centered_text(
                &fonts.regular,
                12.0 * s,
                cx,
                y + 20.0 * s,
                &ui.detail,
                k.detail,
            );
        }
    } else if !ui.notice.is_empty() {
        p.centered_text(&fonts.regular, 12.0 * s, cx, y, &ui.notice, k.notice);
    }
}

/// How the bottom controls (layout switch, Power off, Restart) look.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ControlKind {
    /// Text and icon; a 1 px frame on focus (classic, chrome).
    Plain,
    /// Lamp buttons on a panel (deck).
    Lamp,
    /// Flat rounded buttons with line icons (studio).
    Flat,
}

#[derive(Clone, Copy, Debug)]
pub struct Controls {
    pub kind: ControlKind,
    pub text: Color,
    pub dim: Color,
    pub focus: Color,
    pub fill: Color,
    pub line: Color,
    pub lamp_on: Color,
    pub lamp_off: Color,
}

pub fn draw_controls(ui: &Ui, p: &mut Painter, fonts: &Fonts, l: &Layout, k: &Controls) {
    let s = l.scale;
    let size = 12.0 * s;
    let label = ui.language_label();
    type Item = (Option<PowerAction>, Field, (i32, i32, i32, i32), String);
    let mut items: Vec<Item> = Vec::new();
    if ui.layouts.len() > 1 || k.kind != ControlKind::Plain {
        items.push((None, Field::Layout, l.language, label.clone()));
    }
    items.push((
        Some(PowerAction::PowerOff),
        Field::PowerOff,
        l.power_off,
        "Power off".into(),
    ));
    items.push((
        Some(PowerAction::Reboot),
        Field::Reboot,
        l.reboot,
        "Restart".into(),
    ));
    if k.kind == ControlKind::Plain && ui.layouts.len() <= 1 {
        let (x, y, _, h) = l.language;
        p.text(
            &fonts.regular,
            size,
            x as f32 + 12.0 * s,
            y as f32 + h as f32 / 2.0 + 4.0 * s,
            &label,
            k.dim,
        );
    }
    for (action, field, (x, y, w, h), text) in items {
        let focused = ui.focus == field;
        let (fx, fy, fw, fh) = (x as f32, y as f32, w as f32, h as f32);
        let colour = if focused { k.text } else { k.dim };
        let baseline = fy + fh / 2.0 + 4.0 * s;
        match k.kind {
            ControlKind::Plain => {
                if focused || (action.is_none() && ui.layouts.len() > 1) {
                    p.border(
                        x,
                        y,
                        w.max(1) as u32,
                        h.max(1) as u32,
                        if focused { k.focus } else { k.line },
                    );
                }
            }
            ControlKind::Flat => {
                if focused {
                    p.rounded(fx, fy, fw, fh, 5.0 * s, k.fill);
                    p.rounded_stroke(fx, fy, fw, fh, 5.0 * s, k.focus);
                }
            }
            ControlKind::Lamp => {
                p.fill(x, y, w.max(1) as u32, h.max(1) as u32, k.fill);
                p.border(
                    x,
                    y,
                    w.max(1) as u32,
                    h.max(1) as u32,
                    if focused { k.focus } else { k.line },
                );
                if focused {
                    p.border(
                        x + 1,
                        y + 1,
                        (w - 2).max(1) as u32,
                        (h - 2).max(1) as u32,
                        k.focus,
                    );
                }
                // The top edge catches the light.
                p.fill(x + 1, y + 1, (w - 2).max(1) as u32, 1, k.fill.shade(0.12));
                let lamp_x = fx + 12.0 * s;
                let lamp_y = fy + fh / 2.0;
                p.disc(lamp_x, lamp_y, 4.0 * s, Color::BLACK.mix(k.lamp_off, 0.4));
                p.disc(
                    lamp_x,
                    lamp_y,
                    3.0 * s,
                    if focused { k.lamp_on } else { k.lamp_off },
                );
                let room = fw - 30.0 * s;
                let measure = |p: &Painter, t: &str| {
                    p.text_width(&fonts.bold, 11.0 * s, &t.to_uppercase())
                        + 0.8 * s * t.chars().count() as f32
                };
                // A long layout label is shortened to fit its button.
                let text = if measure(p, &text) > room && action.is_none() {
                    format!("Keyboard: {} · F2", ui.layout.to_uppercase())
                } else {
                    text
                };
                let text = if measure(p, &text) > room && action.is_none() {
                    format!("Keyboard: {}", ui.layout.to_uppercase())
                } else {
                    text
                };
                let tw = measure(p, &text);
                let tx = (lamp_x + 10.0 * s).max(fx + (fw - tw) / 2.0 + 8.0 * s);
                p.text_spaced(
                    &fonts.bold,
                    11.0 * s,
                    tx,
                    baseline,
                    &text.to_uppercase(),
                    colour,
                    0.8 * s,
                );
                continue;
            }
        }
        let icon_cx = fx + 14.0 * s;
        let icon_cy = fy + fh / 2.0;
        match action {
            Some(action) => draw_power_icon(p, fonts, action, icon_cx, icon_cy, s, colour),
            None if k.kind == ControlKind::Flat => {
                keyboard_icon(p, fonts, icon_cx, icon_cy, s, colour)
            }
            None => {}
        }
        let tx = match (action, k.kind) {
            (None, ControlKind::Plain) => fx + 12.0 * s,
            _ => fx + 28.0 * s,
        };
        p.text(&fonts.regular, size, tx, baseline, &text, colour);
    }
}

/// How the power confirmation looks.
#[derive(Clone, Copy, Debug)]
pub struct Dialog {
    pub panel: Color,
    pub line: Color,
    pub title: Color,
    pub hint: Color,
    pub on: Color,
    pub on_text: Color,
    pub off: Color,
    pub off_text: Color,
    pub radius: f32,
}

pub fn draw_dialog(ui: &Ui, p: &mut Painter, fonts: &Fonts, k: &Dialog) {
    let Some(action) = ui.pending_power else {
        return;
    };
    let (w, h) = (p.width(), p.height());
    let s = crate::scale_for(h);
    let center = w as f32 / 2.0;
    let (px, py, pw, ph) = ui.dialog_rect(w, h);
    let (fx, fy, fw, fh) = (px as f32, py as f32, pw as f32, ph as f32);
    if k.radius > 0.0 {
        p.rounded(fx, fy, fw, fh, k.radius, k.panel);
        p.rounded_stroke(fx, fy, fw, fh, k.radius, k.line);
    } else {
        p.fill(px, py, pw as u32, ph as u32, k.panel);
        p.border(px, py, pw as u32, ph as u32, k.line);
    }
    let label = match action {
        PowerAction::PowerOff => "Power off?",
        PowerAction::Reboot => "Restart?",
    };
    p.centered_text(&fonts.bold, 22.0 * s, center, fy + 40.0 * s, label, k.title);
    p.centered_text(
        &fonts.regular,
        12.0 * s,
        center,
        fy + 64.0 * s,
        "Tab to choose · Enter to select · Esc to cancel",
        k.hint,
    );
    for choice in [Choice::Cancel, Choice::Confirm] {
        let (bx, by, bw, bh) = ui.dialog_button(w, h, choice);
        let focused = ui.choice == choice;
        let (fill, text) = if focused {
            (k.on, k.on_text)
        } else {
            (k.off, k.off_text)
        };
        if k.radius > 0.0 {
            p.rounded(
                bx as f32,
                by as f32,
                bw as f32,
                bh as f32,
                k.radius * 0.6,
                fill,
            );
            p.rounded_stroke(
                bx as f32,
                by as f32,
                bw as f32,
                bh as f32,
                k.radius * 0.6,
                if focused { k.on } else { k.line },
            );
        } else {
            p.fill(bx, by, bw as u32, bh as u32, fill);
            p.border(
                bx,
                by,
                bw as u32,
                bh as u32,
                if focused { k.title } else { k.line },
            );
        }
        let label = match (choice, action) {
            (Choice::Cancel, _) => "Cancel",
            (Choice::Confirm, PowerAction::PowerOff) => "Power off",
            (Choice::Confirm, PowerAction::Reboot) => "Restart",
        };
        p.centered_text(
            &fonts.regular,
            13.0 * s,
            bx as f32 + bw as f32 / 2.0,
            by as f32 + bh as f32 / 2.0 + 4.5 * s,
            label,
            text,
        );
    }
}

/// Text that reads on a filled colour: near black or near white.
pub fn ink_on(fill: Color) -> Color {
    if contrast(Color::new(22, 20, 18), fill) >= contrast(Color::new(250, 248, 244), fill) {
        Color::new(22, 20, 18)
    } else {
        Color::new(250, 248, 244)
    }
}

/// A fill for a button in the accent and the text on it, with at least
/// 4.5:1 contrast: the accent is darkened or lightened when needed.
pub fn button_fill(accent: Color) -> (Color, Color) {
    for step in 0..=20 {
        for dir in [-1.0f32, 1.0] {
            let fill = accent.shade(dir * step as f32 * 0.04);
            let ink = ink_on(fill);
            if contrast(ink, fill) >= 4.5 {
                return (fill, ink);
            }
        }
    }
    (Color::new(40, 40, 40), Color::WHITE)
}

/// Text and dim text for the ground a look stands on. Over a darkened
/// wallpaper a light theme's dark text would vanish, so its paper colour
/// is used instead.
pub fn on_ground(theme: &Theme, wallpaper: bool, ground: Color) -> (Color, Color) {
    let (text, dim) = if wallpaper && !theme.foreground.is_light() {
        (theme.background, theme.background.mix(theme.muted, 0.35))
    } else {
        (theme.foreground, theme.muted)
    };
    (readable(text, ground, 7.0), readable(dim, ground, 4.5))
}

/// An accent that has some colour: a grey accent (Niru Noir) becomes the
/// NIRUX amber, as in the NIRUX AUDIO kit.
pub fn colourful(accent: Color) -> Color {
    if accent.saturation() < 0.18 {
        Color::new(232, 168, 72)
    } else {
        accent
    }
}

/// The colours that must read in every look, for the contrast tests.
#[cfg(test)]
pub struct Pairs(pub Vec<(&'static str, Color, Color, f32)>);

#[cfg(test)]
pub fn pairs(style: Style, theme: &Theme) -> Pairs {
    match style {
        Style::Chrome => chrome::pairs(theme),
        Style::Deck => deck::pairs(theme),
        Style::Studio => studio::pairs(theme),
        Style::HaxxrainCalm => haxx::pairs(theme),
        _ => Pairs(Vec::new()),
    }
}
