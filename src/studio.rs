//! The `studio` look: modern and flat like the NIRUX Studio REAPER theme.
//! Matte tonal layers of the theme, thin one pixel lines, small rounded
//! corners, a large clean clock, the accent as a fill for what is active
//! (the sign-in button, the focus ring) and line icons.
//!
//! On a wide monitor the clock stands on the left and a card with the form
//! on the right, divided by a thin line; on a narrow or portrait monitor
//! the clock stands above the card. A bar along the bottom holds the
//! keyboard layout, Power off and Restart.

use crate::looks::{self, ControlKind, Controls, Dialog, Geom as LookGeom, Skin};
use crate::paint::{Fonts, Painter};
use crate::theme::{readable, Color, Theme};
use crate::{scale_for, Layout, Ui};

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Geom {
    pub s: f32,
    pub card: (f32, f32, f32, f32),
    /// Clock: left edge (or centre when `centred`), baseline and size.
    pub clock: (f32, f32, f32),
    pub centred: bool,
    pub date_y: f32,
    pub mark_y: f32,
    /// The thin divider between clock and card (wide layout only).
    pub divider_x: Option<f32>,
    /// The bottom bar's top line.
    pub bar_y: f32,
    pub header_y: f32,
    pub rule_y: f32,
}

pub fn layout(ui: &Ui, width: u32, height: u32) -> Option<Layout> {
    let (w, h) = (width as f32, height as f32);
    let s = scale_for(height);
    let pad = 28.0 * s;
    let card_w = (400.0 * s).min(w - 32.0);
    if card_w < 260.0 {
        return None;
    }
    let card_h = 376.0 * s;
    let bar_y = (h - 56.0 * s).round();
    let wide = w >= h * 1.25 && w >= 1000.0;
    let (card, clock, centred, date_y, mark_y, divider_x) = if wide {
        let size = 132.0 * s;
        let block_w = 430.0 * s;
        let gap = 120.0 * s;
        let x0 = ((w - (block_w + gap + card_w)) / 2.0).round();
        let card_x = x0 + block_w + gap;
        let card_y = ((bar_y - card_h) / 2.0).round();
        let baseline = card_y + card_h / 2.0 + 40.0 * s;
        (
            (card_x, card_y, card_w, card_h),
            (x0, baseline, size),
            false,
            baseline + 44.0 * s,
            baseline - size * 0.74 - 34.0 * s,
            Some((x0 + block_w + gap / 2.0).round()),
        )
    } else {
        let size = 96.0 * s;
        let head = 20.0 * s + 14.0 * s + size * 0.74 + 40.0 * s + 36.0 * s;
        let top = ((bar_y - head - card_h) / 2.0).max(16.0);
        let mark_y = top + 14.0 * s;
        let baseline = mark_y + 20.0 * s + size * 0.74;
        let date_y = baseline + 36.0 * s;
        let card_y = (date_y + 40.0 * s).round();
        (
            (((w - card_w) / 2.0).round(), card_y, card_w, card_h),
            (w / 2.0, baseline, size),
            true,
            date_y,
            mark_y,
            None,
        )
    };
    if card.1 < 0.0 || card.1 + card.3 > bar_y - 8.0 * s || mark_y < 0.0 {
        return None;
    }
    let (cx, cy, cw, _) = card;
    let header_y = cy + pad + 18.0 * s;
    let rule_y = cy + pad + 58.0 * s;
    let field_h = 44.0 * s;
    let user_label = rule_y + 26.0 * s;
    let user_y = user_label + 10.0 * s;
    let pass_label = user_y + field_h + 24.0 * s;
    let pass_y = pass_label + 10.0 * s;
    let button_y = pass_y + field_h + 26.0 * s;
    let button_h = 44.0 * s;
    let row_h = (36.0 * s) as i32;
    let row_y = (bar_y + (56.0 * s - row_h as f32) / 2.0) as i32;
    let reboot_w = (110.0 * s) as i32;
    let off_w = (120.0 * s) as i32;
    let gap = (8.0 * s) as i32;
    let right = (w - 16.0 * s) as i32;
    let lang_w = ((330.0 * s) as i32).min(right - reboot_w - off_w - 3 * gap - (16.0 * s) as i32);
    let mut l = ui.layout_classic(width, height);
    l.left = cx + pad;
    l.column_w = cw - 2.0 * pad;
    l.field_h = field_h;
    l.user_label = user_label;
    l.user_y = user_y;
    l.pass_label = pass_label;
    l.pass_y = pass_y;
    l.button_y = button_y;
    l.button_h = button_h;
    l.button = (cx + pad, button_y, cw - 2.0 * pad, button_h);
    l.message = (cx + cw / 2.0, button_y + button_h + 28.0 * s);
    l.language = ((16.0 * s) as i32, row_y, lang_w.max(1), row_h);
    l.reboot = (right - reboot_w, row_y, reboot_w, row_h);
    l.power_off = (right - reboot_w - gap - off_w, row_y, off_w, row_h);
    l.banner = None;
    l.look = LookGeom::Studio(Geom {
        s,
        card,
        clock,
        centred,
        date_y,
        mark_y,
        divider_x,
        bar_y,
        header_y,
        rule_y,
    });
    Some(l)
}

/// The tonal layers, after the NIRUX Studio REAPER theme.
#[derive(Clone, Copy, Debug)]
pub struct Tones {
    /// What the clock stands on (tests check the contrast against it).
    #[cfg_attr(not(test), allow(dead_code))]
    pub ground: Color,
    pub panel: Color,
    pub raised: Color,
    pub field: Color,
    pub sep: Color,
    pub text: Color,
    pub dim: Color,
    pub accent: Color,
    pub accent_ink: Color,
    pub focus: Color,
    pub error: Color,
    /// Text that stands on the ground (clock, date, bar labels).
    pub ground_text: Color,
    pub ground_dim: Color,
    /// The bottom bar and the text on it.
    pub bar: Color,
    pub bar_dim: Color,
}

pub fn tones(theme: &Theme, wallpaper: bool) -> Tones {
    let ground = crate::chrome::ground(theme, wallpaper);
    let light = theme.background.is_light();
    let mut panel = theme.surface;
    if crate::theme::contrast(panel, theme.background) < 1.08 {
        panel = panel.shade(if light { 0.45 } else { 0.05 });
    }
    let (raised, field, sep) = if light {
        (
            panel.shade(-0.075),
            panel.mix(Color::WHITE, 0.6),
            panel.shade(-0.16),
        )
    } else {
        (panel.shade(0.075), panel.shade(-0.38), panel.shade(0.12))
    };
    let (accent, accent_ink) = looks::button_fill(theme.accent);
    let bar = if wallpaper {
        panel
    } else {
        theme.background.mix(panel, 0.5)
    };
    Tones {
        ground,
        panel,
        raised,
        field,
        sep,
        text: readable(theme.foreground, panel, 7.0),
        dim: readable(theme.muted, panel, 4.5),
        accent,
        accent_ink,
        focus: readable(theme.accent, field, 3.0),
        error: readable(theme.error, panel, 4.5),
        ground_text: looks::on_ground(theme, wallpaper, ground).0,
        ground_dim: looks::on_ground(theme, wallpaper, ground).1,
        bar,
        bar_dim: if wallpaper {
            readable(theme.muted, bar, 4.5)
        } else {
            looks::on_ground(theme, false, bar).1
        },
    }
}

/// The wordmark: an accent square and NIRUX.
fn wordmark(p: &mut Painter, fonts: &Fonts, x: f32, y: f32, s: f32, t: &Tones, centred: bool) {
    let size = 14.0 * s;
    let spacing = 4.0 * s;
    let text_w = p.text_width(&fonts.bold, size, "NIRUX") + spacing * 4.0;
    let sq = 10.0 * s;
    let total = sq + 10.0 * s + text_w;
    let x = if centred { x - total / 2.0 } else { x };
    p.rounded(x, y - sq, sq, sq, 2.0 * s, t.accent);
    p.text_spaced(
        &fonts.bold,
        size,
        x + sq + 10.0 * s,
        y,
        "NIRUX",
        t.ground_dim,
        spacing,
    );
}

pub fn paint_base(p: &mut Painter, theme: &Theme, fonts: &Fonts, g: &Geom, wallpaper: bool) {
    let t = tones(theme, wallpaper);
    let s = g.s;
    let width = p.width();
    let height = p.height();
    // The bottom bar: a matte layer with a 1 px line on top.
    let bar_h = height.saturating_sub(g.bar_y as u32);
    if wallpaper {
        p.shade_rect(0, g.bar_y as i32, width, bar_h, t.bar, 0.88);
    } else {
        p.fill(0, g.bar_y as i32, width, bar_h, t.bar);
    }
    p.fill(0, g.bar_y as i32, width, 1, t.sep);
    if let Some(x) = g.divider_x {
        let (_, cy, _, ch) = g.card;
        p.fill(
            x as i32,
            (cy + 24.0 * s) as i32,
            1,
            (ch - 48.0 * s) as u32,
            if wallpaper { t.sep } else { theme.border },
        );
    }
    // The card.
    let (cx, cy, cw, ch) = g.card;
    let r = 8.0 * s;
    if wallpaper {
        p.rounded_alpha(cx, cy + 4.0 * s, cw, ch, r, Color::BLACK, 0.25);
    }
    p.rounded(cx, cy, cw, ch, r, t.panel);
    p.rounded_stroke(cx, cy, cw, ch, r, t.sep);
    let pad = 28.0 * s;
    let ix = cx + pad + 8.0 * s;
    looks::user_icon(
        p,
        fonts,
        ix,
        g.header_y - 6.0 * s,
        s * 1.1,
        t.accent_on_panel(),
    );
    {
        p.text(
            &fonts.bold,
            18.0 * s,
            cx + pad + 24.0 * s,
            g.header_y,
            "Sign in",
            t.text,
        );
        p.text(
            &fonts.regular,
            12.0 * s,
            cx + pad,
            g.header_y + 24.0 * s,
            "A minimal X11 desktop",
            t.dim,
        );
        let (mx, _, _) = g.clock;
        wordmark(p, fonts, mx, g.mark_y, s, &t, g.centred);
    }
    p.fill(
        (cx + pad) as i32,
        g.rule_y as i32,
        (cw - 2.0 * pad) as u32,
        1,
        t.sep,
    );
}

impl Tones {
    fn accent_on_panel(&self) -> Color {
        readable(self.accent, self.panel, 3.0)
    }
}

pub fn paint_other(p: &mut Painter, theme: &Theme, fonts: &Fonts, wallpaper: bool) {
    let t = tones(theme, wallpaper);
    let s = scale_for(p.height());
    let (w, h) = (p.width() as f32, p.height() as f32);
    wordmark(p, fonts, w / 2.0, h * 0.48, s * 1.6, &t, true);
}

fn skin(t: &Tones, theme: &Theme) -> Skin {
    Skin {
        label: t.dim,
        caps_labels: false,
        field: t.field,
        line: t.sep,
        focus: t.focus,
        focus_width: 2,
        radius: 5.0,
        text: readable(theme.foreground, t.field, 7.0),
        placeholder: readable(theme.muted.mix(t.field, 0.25), t.field, 3.0),
        button: t.accent,
        button_line: None,
        button_text: t.accent_ink,
        busy: t.raised,
        busy_text: readable(theme.muted, t.raised, 4.5),
        error: t.error,
        notice: t.text,
        detail: t.dim,
        shadow: None,
        icons: Some(readable(theme.muted, t.field, 3.0)),
        lamp: None,
        caps_right: true,
    }
}

pub fn draw(ui: &Ui, p: &mut Painter, fonts: &Fonts, l: &Layout, g: &Geom) {
    let t = tones(&ui.theme, ui.wallpaper);
    let s = g.s;
    let (x, baseline, size) = g.clock;
    if g.centred {
        p.centered_text(&fonts.regular, size, x, baseline, &ui.clock, t.ground_text);
        p.centered_text(
            &fonts.regular,
            18.0 * s,
            x,
            g.date_y,
            &ui.date,
            t.ground_dim,
        );
    } else {
        p.text(
            &fonts.regular,
            size,
            x - 6.0 * s,
            baseline,
            &ui.clock,
            t.ground_text,
        );
        p.text(
            &fonts.regular,
            18.0 * s,
            x,
            g.date_y,
            &ui.date,
            t.ground_dim,
        );
    }
    if ui.preview {
        p.text(
            &fonts.regular,
            11.0 * s,
            16.0 * s,
            24.0 * s,
            "Preview",
            t.ground_dim,
        );
    }
    let mut k = skin(&t, &ui.theme);
    // Scale the corner radius with the screen.
    k.radius = 5.0 * s;
    looks::draw_form(ui, p, fonts, l, &k);
    looks::draw_controls(
        ui,
        p,
        fonts,
        l,
        &Controls {
            kind: ControlKind::Flat,
            text: readable(ui.theme.foreground, t.raised, 4.5),
            dim: t.bar_dim,
            focus: readable(ui.theme.accent, t.raised, 3.0),
            fill: t.raised,
            line: t.sep,
            lamp_on: t.accent,
            lamp_off: t.raised,
        },
    );
    looks::draw_dialog(
        ui,
        p,
        fonts,
        &Dialog {
            panel: t.panel,
            line: t.sep,
            title: t.text,
            hint: t.dim,
            on: t.accent,
            on_text: t.accent_ink,
            off: t.raised,
            off_text: readable(ui.theme.foreground, t.raised, 4.5),
            radius: 8.0 * s,
        },
    );
}

#[cfg(test)]
pub fn pairs(theme: &Theme) -> looks::Pairs {
    let mut out = Vec::new();
    for wallpaper in [false, true] {
        let t = tones(theme, wallpaper);
        let k = skin(&t, theme);
        out.push(("clock", t.ground_text, t.ground, 7.0));
        out.push(("date", t.ground_dim, t.ground, 4.5));
        out.push(("card text", t.text, t.panel, 7.0));
        out.push(("labels", t.dim, t.panel, 4.5));
        out.push(("field text", k.text, k.field, 7.0));
        out.push(("button text", t.accent_ink, t.accent, 4.5));
        out.push(("error", t.error, t.panel, 4.5));
        out.push(("focus ring", t.focus, t.field, 3.0));
        out.push(("bar text", t.bar_dim, t.bar, 4.5));
    }
    looks::Pairs(out)
}
