//! The `deck` look: a hi-fi front panel in the style of the NIRUX AUDIO
//! plug-ins and NIRUAMP. A brushed chassis with screws, a badge, a
//! recessed dot-matrix LCD that shows the clock and the date, recessed
//! slots for the username and password, a lamp button to sign in, and a
//! row of lamp buttons for the keyboard layout, Power off and Restart.
//!
//! The palette follows the NIRUX AUDIO kit: a graphite chassis on dark
//! themes and a light silver one on light themes, the accent for lamps and
//! the LCD (the NIRUX amber when the accent is grey). The panel is opaque,
//! so a wallpaper only shows around it.

use crate::looks::{self, ControlKind, Controls, Dialog, Geom as LookGeom, Skin};
use crate::paint::{Fonts, Painter};
use crate::theme::{readable, Color, Theme};
use crate::{scale_for, Layout, Ui};

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Geom {
    pub s: f32,
    /// The panel: x, y, width, height.
    pub panel: (f32, f32, f32, f32),
    pub pad: f32,
    /// The LCD window: x, y, width, height.
    pub lcd: (f32, f32, f32, f32),
    pub clock_px: f32,
    /// The engraved line above the bottom row of lamp buttons.
    pub sep_y: f32,
}

pub fn layout(ui: &Ui, width: u32, height: u32) -> Option<Layout> {
    let (w, h) = (width as f32, height as f32);
    let s = scale_for(height);
    let pw = (760.0 * s).min(w - 48.0).round();
    if pw < 440.0 {
        return None;
    }
    let pad = 28.0 * s;
    let inner = pw - 2.0 * pad;
    let ph = (508.0 * s).round();
    let px = ((w - pw) / 2.0).round();
    let py = ((h - ph) * 0.46).round();
    if py < 8.0 {
        return None;
    }
    let lcd = (px + pad, py + pad + 58.0 * s, inner, 150.0 * s);
    let form_top = lcd.1 + lcd.3 + 24.0 * s;
    let field_h = 40.0 * s;
    let btn_w = (210.0 * s).min(inner * 0.4);
    let fields_w = inner - btn_w - 20.0 * s;
    let user_y = form_top + 16.0 * s;
    let pass_y = user_y + field_h + 30.0 * s;
    let sep_y = pass_y + field_h + 52.0 * s;
    let row_y = sep_y + 14.0 * s;
    let row_h = 34.0 * s;
    let reboot_w = 120.0 * s;
    let off_w = 132.0 * s;
    let gap = 10.0 * s;
    let right = px + pw - pad;
    let reboot_x = right - reboot_w;
    let off_x = reboot_x - gap - off_w;
    let lang_w = off_x - gap * 2.0 - (px + pad);
    let rect = |x: f32, w: f32| (x as i32, row_y as i32, w as i32, row_h as i32);
    let mut l = ui.layout_classic(width, height);
    l.left = px + pad;
    l.column_w = fields_w;
    l.field_h = field_h;
    l.user_label = user_y - 6.0 * s;
    l.user_y = user_y;
    l.pass_label = pass_y - 6.0 * s;
    l.pass_y = pass_y;
    l.button_y = user_y;
    l.button_h = pass_y + field_h - user_y;
    l.button = (px + pad + fields_w + 20.0 * s, user_y, btn_w, l.button_h);
    l.message = (px + pw / 2.0, pass_y + field_h + 30.0 * s);
    l.language = rect(px + pad, lang_w.max(1.0));
    l.power_off = rect(off_x, off_w);
    l.reboot = rect(reboot_x, reboot_w);
    l.banner = None;
    l.look = LookGeom::Deck(Geom {
        s,
        panel: (px, py, pw, ph),
        pad,
        lcd,
        clock_px: (lcd.3 * 0.42 / 7.0).floor().max(3.0),
        sep_y,
    });
    Some(l)
}

/// The deck's colours, after the NIRUX AUDIO kit.
#[derive(Clone, Copy, Debug)]
pub struct Pal {
    pub light: bool,
    pub chassis: Color,
    pub chassis_hi: Color,
    pub chassis_lo: Color,
    pub inset: Color,
    pub text: Color,
    pub label: Color,
    pub accent: Color,
    pub lcd_bg: Color,
    pub lcd_on: Color,
    pub lcd_dim: Color,
    pub led_off: Color,
    pub error: Color,
}

pub fn palette(theme: &Theme) -> Pal {
    let light = theme.background.is_light();
    let mut accent = looks::colourful(theme.accent);
    if !light && accent.luminance() < 0.2 {
        accent = accent.mix(Color::WHITE, 0.3);
    }
    let graphite = Color::new(30, 31, 34);
    let chassis = if light {
        theme
            .background
            .mix(Color::WHITE, 0.25)
            .mix(Color::new(200, 196, 188), 0.25)
    } else {
        graphite.mix(theme.background, 0.45)
    };
    let text = if light {
        theme.foreground
    } else {
        theme.foreground.mix(Color::WHITE, 0.15)
    };
    let text = readable(text, chassis, 7.0);
    let inset = chassis.shade(if light { -0.10 } else { -0.48 });
    let lcd_bg = Color::new(8, 10, 9).mix(accent, 0.07);
    let lcd_on = readable(
        accent.mix(Color::WHITE, if light { 0.15 } else { 0.25 }),
        lcd_bg,
        7.0,
    );
    Pal {
        light,
        chassis,
        chassis_hi: chassis.shade(if light { 0.35 } else { 0.10 }),
        chassis_lo: chassis.shade(if light { -0.12 } else { -0.30 }),
        inset,
        text,
        label: readable(
            theme.muted.mix(text, if light { 0.25 } else { 0.15 }),
            chassis,
            4.5,
        ),
        accent: if light { accent.shade(-0.1) } else { accent },
        lcd_bg,
        lcd_on,
        lcd_dim: lcd_bg.mix(lcd_on, 0.13),
        led_off: chassis.shade(-0.35).mix(accent, 0.12),
        error: readable(theme.error, chassis, 4.5),
    }
}

fn hash(a: i32, b: i32) -> u32 {
    let mut h = (a as u32).wrapping_mul(0x9e37_79b1) ^ (b as u32).wrapping_mul(0x85eb_ca77);
    h ^= h >> 15;
    h = h.wrapping_mul(0x2c1b_3c6d);
    h ^ (h >> 12)
}

/// Brushed metal: fine horizontal streaks and a soft top to bottom light.
fn brushed(p: &mut Painter, x: i32, y: i32, w: i32, h: i32, base: Color, light: bool) {
    let (pw, ph) = (p.width() as i32, p.height() as i32);
    let amount = if light { 0.05 } else { 0.07 };
    let stride = p.width() as usize;
    let pixels = p.pixels_mut();
    for row in y.max(0)..(y + h).min(ph) {
        let v = row - y;
        let light_t = 0.06 * (1.0 - v as f32 / h.max(1) as f32);
        let streak = ((hash(row, 7) % 1000) as f32 / 1000.0 - 0.5) * amount;
        let row_base = base.shade(light_t + streak);
        for col in x.max(0)..(x + w).min(pw) {
            // Long streaks: the noise changes slowly along the row.
            let n = ((hash(row, col / 23) % 1000) as f32 / 1000.0 - 0.5) * amount * 0.6
                + ((hash(row, col) % 1000) as f32 / 1000.0 - 0.5) * amount * 0.4;
            pixels[row as usize * stride + col as usize] = row_base.shade(n).pixel();
        }
    }
}

fn screw(p: &mut Painter, cx: f32, cy: f32, s: f32, pal: &Pal) {
    p.disc(cx, cy, 5.5 * s, pal.chassis_lo.shade(-0.3));
    p.disc(cx, cy, 4.5 * s, pal.chassis_hi);
    p.disc(
        cx + 0.6 * s,
        cy + 0.6 * s,
        3.6 * s,
        pal.chassis.shade(-0.05),
    );
    p.line(
        cx - 3.0 * s,
        cy + 1.5 * s,
        cx + 3.0 * s,
        cy - 1.5 * s,
        (1.2 * s).max(1.0),
        pal.chassis_lo.shade(-0.4),
    );
}

/// A recessed rectangle: dark upper and left edge, light lower and right.
fn recess(p: &mut Painter, r: (f32, f32, f32, f32), fill: Color, pal: &Pal) {
    let (x, y, w, h) = (r.0 as i32, r.1 as i32, r.2 as u32, r.3 as u32);
    p.fill(x, y, w, h, fill);
    p.fill(x, y, w, 1, pal.chassis_lo.shade(-0.35));
    p.fill(x, y, 1, h, pal.chassis_lo.shade(-0.2));
    p.fill(x, y + h as i32 - 1, w, 1, pal.chassis_hi);
    p.fill(x + w as i32 - 1, y, 1, h, pal.chassis_hi.shade(-0.05));
}

fn clock_cells() -> &'static str {
    "88:88"
}

pub fn paint_base(p: &mut Painter, theme: &Theme, g: &Geom, _wallpaper: bool) {
    let pal = palette(theme);
    let s = g.s;
    let (px, py, pw, ph) = g.panel;
    // A soft shadow under the device.
    for i in (1..=10).rev() {
        let grow = i as f32 * 2.0 * s;
        p.rounded_alpha(
            px - grow,
            py - grow + 8.0 * s,
            pw + 2.0 * grow,
            ph + 2.0 * grow,
            6.0 * s + grow,
            Color::BLACK,
            0.035,
        );
    }
    brushed(
        p,
        px as i32,
        py as i32,
        pw as i32,
        ph as i32,
        pal.chassis,
        pal.light,
    );
    let (x, y, w, h) = (px as i32, py as i32, pw as u32, ph as u32);
    p.fill(x, y, w, 1, pal.chassis_hi.shade(0.2));
    p.fill(x, y + 1, w, 1, pal.chassis_hi);
    p.fill(x, y + h as i32 - 1, w, 1, pal.chassis_lo.shade(-0.4));
    p.fill(x, y, 1, h, pal.chassis_hi);
    p.fill(x + w as i32 - 1, y, 1, h, pal.chassis_lo);
    let inset = 12.0 * s;
    for (cx, cy) in [
        (px + inset, py + inset),
        (px + pw - inset, py + inset),
        (px + inset, py + ph - inset),
        (px + pw - inset, py + ph - inset),
    ] {
        screw(p, cx, cy, s, &pal);
    }
    // The badge: NIRUX, three amber bars and the model line.
    let bx = px + g.pad + 6.0 * s;
    let by = py + g.pad + 4.0 * s;
    p.retro(
        bx + 1.0,
        by + 1.0,
        3.0 * s,
        1.0,
        pal.chassis_lo.shade(-0.3),
        None,
        "NIRUX",
    );
    p.retro(bx, by, 3.0 * s, 1.0, pal.text, None, "NIRUX");
    let line_y = by + 27.0 * s;
    for i in 0..3 {
        p.fill(
            (bx + i as f32 * 9.0 * s) as i32,
            line_y as i32,
            (7.0 * s) as u32,
            (3.0 * s).max(2.0) as u32,
            pal.accent.shade(-0.12 * i as f32),
        );
    }
    let mx = bx + 30.0 * s;
    p.retro(
        mx,
        line_y - 1.0 * s,
        1.0 * s.max(1.0),
        1.0,
        pal.label,
        None,
        "LOGIN DECK",
    );
    // The LCD, recessed into the chassis.
    let (lx, ly, lw, lh) = g.lcd;
    let bezel = 6.0 * s;
    recess(
        p,
        (lx - bezel, ly - bezel, lw + 2.0 * bezel, lh + 2.0 * bezel),
        pal.chassis_lo.shade(-0.5),
        &pal,
    );
    for row in 0..lh as i32 {
        let t = row as f32 / lh;
        p.fill(
            lx as i32,
            ly as i32 + row,
            lw as u32,
            1,
            pal.lcd_bg.shade(0.05 * (1.0 - t) - 0.02),
        );
    }
    // Every dot of the clock, unlit: a dot-matrix display shows its grid.
    let cpx = g.clock_px;
    let cw = Painter::retro_width(cpx, clock_cells());
    let cx = lx + (lw - cw) / 2.0;
    let cy = ly + lh * 0.18;
    p.retro(cx, cy, cpx, 0.82, pal.lcd_dim, Some(pal.lcd_dim), "     ");
    // Glass: a faint reflection across the top.
    p.shade_rect(
        lx as i32,
        ly as i32,
        lw as u32,
        (lh * 0.35) as u32,
        Color::WHITE,
        0.025,
    );
    // The engraved line above the lamp row.
    p.fill(
        (px + g.pad) as i32,
        g.sep_y as i32,
        (pw - 2.0 * g.pad) as u32,
        1,
        pal.chassis_lo.shade(-0.25),
    );
    p.fill(
        (px + g.pad) as i32,
        g.sep_y as i32 + 1,
        (pw - 2.0 * g.pad) as u32,
        1,
        pal.chassis_hi,
    );
}

/// Another monitor: the background with a small engraved badge.
pub fn paint_other(p: &mut Painter, theme: &Theme, _fonts: &Fonts, _wallpaper: bool) {
    let pal = palette(theme);
    let s = scale_for(p.height());
    let px = 4.0 * s;
    let w = Painter::retro_width(px, "NIRUX");
    let x = (p.width() as f32 - w) / 2.0;
    let y = p.height() as f32 * 0.46;
    let c = readable(theme.muted, theme.background, 1.6).mix(theme.background, 0.35);
    p.retro(x, y, px, 1.0, c, None, "NIRUX");
    p.disc(x - 12.0 * s, y + 3.5 * px, 3.5 * s, pal.accent);
}

fn skin(theme: &Theme, pal: &Pal) -> Skin {
    let button = pal.chassis.shade(if pal.light { -0.06 } else { 0.06 });
    Skin {
        label: pal.label,
        caps_labels: true,
        field: pal.inset,
        line: pal.chassis_lo.shade(-0.3),
        focus: readable(pal.accent, pal.inset, 3.0),
        focus_width: 2,
        radius: 3.0,
        text: readable(theme.foreground.mix(Color::WHITE, 0.1), pal.inset, 7.0),
        placeholder: readable(pal.label.mix(pal.inset, 0.3), pal.inset, 3.0),
        button,
        button_line: Some(pal.chassis_lo.shade(-0.3)),
        button_text: readable(pal.text, button, 4.5),
        busy: pal.inset,
        busy_text: readable(pal.label, pal.inset, 4.5),
        error: pal.error,
        notice: pal.text,
        detail: pal.label,
        shadow: None,
        icons: None,
        lamp: Some((pal.accent.shade(0.2), pal.led_off)),
        caps_right: true,
    }
}

pub fn draw(ui: &Ui, p: &mut Painter, fonts: &Fonts, l: &Layout, g: &Geom) {
    let pal = palette(&ui.theme);
    let s = g.s;
    let (lx, ly, lw, lh) = g.lcd;
    // The clock: lit dots with a soft glow under them.
    let cpx = g.clock_px;
    let cw = Painter::retro_width(cpx, clock_cells());
    let cx = lx + (lw - cw) / 2.0;
    let cy = ly + lh * 0.18;
    let clock = format!("{:>5}", ui.clock);
    p.retro(
        cx,
        cy,
        cpx,
        1.0,
        pal.lcd_on.mix(pal.lcd_bg, 0.75),
        None,
        &clock,
    );
    p.retro(cx, cy, cpx, 0.82, pal.lcd_on, None, &clock);
    let date = ui.date.to_uppercase();
    let dpx = (2.0 * s).round().max(2.0);
    let dw = Painter::retro_width(dpx, &date);
    p.retro(
        lx + (lw - dw) / 2.0,
        cy + 7.0 * cpx + 14.0 * s,
        dpx,
        0.85,
        pal.lcd_on.mix(pal.lcd_bg, 0.2),
        None,
        &date,
    );
    // Annunciators in the LCD corners.
    let apx = (1.5 * s).max(1.0);
    let lit = pal.lcd_on;
    let dim = pal.lcd_dim.shade(0.08);
    let busy = ui.signing || ui.powering.is_some();
    let status = if ui.powering.is_some() {
        "POWER"
    } else if busy {
        "BUSY"
    } else {
        "READY"
    };
    p.retro(lx + 10.0 * s, ly + 10.0 * s, apx, 0.85, lit, None, status);
    let kbd = format!("KBD {}", ui.layout.to_uppercase());
    let ay = ly + lh - 10.0 * s - 7.0 * apx;
    p.retro(lx + 10.0 * s, ay, apx, 0.85, lit, None, &kbd);
    let caps_w = Painter::retro_width(apx, "CAPS");
    p.retro(
        lx + lw - 10.0 * s - caps_w,
        ay,
        apx,
        0.85,
        if ui.caps_lock { lit } else { dim },
        None,
        "CAPS",
    );
    let pv = if ui.preview { "PREVIEW" } else { "NIRUX" };
    let pw = Painter::retro_width(apx, pv);
    p.retro(
        lx + lw - 10.0 * s - pw,
        ly + 10.0 * s,
        apx,
        0.85,
        dim,
        None,
        pv,
    );
    // The power lamp next to the badge.
    let (px, py, pw_, _) = g.panel;
    let lamp_x = px + pw_ - g.pad - 10.0 * s;
    let lamp_y = py + g.pad + 11.0 * s;
    p.disc(lamp_x, lamp_y, 5.0 * s, pal.chassis_lo.shade(-0.4));
    p.disc(
        lamp_x,
        lamp_y,
        3.8 * s,
        if busy { pal.led_off } else { pal.accent },
    );
    let on_w = p.text_width(&fonts.bold, 9.0 * s, "ON") + 1.0 * s;
    p.text_spaced(
        &fonts.bold,
        9.0 * s,
        lamp_x - 12.0 * s - on_w,
        lamp_y + 3.5 * s,
        "ON",
        pal.label,
        1.0 * s,
    );
    let k = skin(&ui.theme, &pal);
    looks::draw_form(ui, p, fonts, l, &k);
    let lamp_button = pal.chassis.shade(if pal.light { -0.04 } else { 0.05 });
    looks::draw_controls(
        ui,
        p,
        fonts,
        l,
        &Controls {
            kind: ControlKind::Lamp,
            text: readable(pal.text, lamp_button, 4.5),
            dim: readable(pal.label, lamp_button, 4.5),
            focus: k.focus,
            fill: lamp_button,
            line: pal.chassis_lo.shade(-0.3),
            lamp_on: pal.accent.shade(0.2),
            lamp_off: pal.led_off,
        },
    );
    looks::draw_dialog(
        ui,
        p,
        fonts,
        &Dialog {
            panel: pal.chassis,
            line: pal.chassis_lo.shade(-0.4),
            title: pal.text,
            hint: pal.label,
            on: looks::button_fill(pal.accent).0,
            on_text: looks::button_fill(pal.accent).1,
            off: pal.inset,
            off_text: readable(pal.label, pal.inset, 4.5),
            radius: 4.0 * s,
        },
    );
}

#[cfg(test)]
pub fn pairs(theme: &Theme) -> looks::Pairs {
    let pal = palette(theme);
    let k = skin(theme, &pal);
    let lamp_button = pal.chassis.shade(if pal.light { -0.04 } else { 0.05 });
    looks::Pairs(vec![
        ("badge and notices", pal.text, pal.chassis, 7.0),
        ("labels", pal.label, pal.chassis, 4.5),
        ("lcd", pal.lcd_on, pal.lcd_bg, 7.0),
        ("field text", k.text, k.field, 7.0),
        ("placeholder", k.placeholder, k.field, 3.0),
        ("button text", k.button_text, k.button, 4.5),
        (
            "lamp button text",
            readable(pal.label, lamp_button, 4.5),
            lamp_button,
            4.5,
        ),
        ("error", k.error, pal.chassis, 4.5),
        ("focus", k.focus, k.field, 3.0),
    ])
}
