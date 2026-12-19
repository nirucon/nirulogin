//! The `chrome` look: the NIRUX logo in shaded chrome letters with a bevel,
//! an outline and a drop shadow, over raster bars, like the title screens
//! of the NIRUX games (NIRUX III, NIRUX IV). No hero, no scroller.
//!
//! Colours come from the theme: the upper half of the letters is neutral
//! polished metal, the lower half and the raster bars are ramps of the
//! accent (the NIRUX amber when the accent is grey, as in NIRUX AUDIO).
//!
//! The logo is pixel art: a grid of 4 x 6 logical pixels per letter cell,
//! each logical pixel an `s` x `s` block. It appears once with a short
//! C64 style loading flicker and a left to right reveal with a bright
//! edge, then stands still; every 20 seconds a glint sweeps across it.
//! Only the logo's rectangle is redrawn for that, at 25 frames a second
//! for the intro (1.3 s) and 20 for the glint (0.9 s).

use crate::display::Rect;
use crate::looks::{self, ControlKind, Controls, Dialog, Geom as LookGeom, Skin};
use crate::paint::{Fonts, Painter};
use crate::theme::{readable, Color, Theme};
use crate::{scale_for, Layout, Ui};
use std::time::{Duration, Instant};

/// The NIRUX letters on a grid (from the NIRUX IV logo).
pub const LOGO: [&str; 7] = [
    "###...###..#####..########...###...###..###...###",
    "####..###...###...###...###..###...###...###.###.",
    "#####.###...###...###...###..###...###....#####..",
    "###.#####...###...########...###...###.....###...",
    "###..####...###...###.###....###...###....#####..",
    "###...###...###...###..###...###...###...###.###.",
    "###...###..#####..###...###...#######...###...###",
];
const CELL_W: i32 = 4;
const CELL_H: i32 = 6;
/// The logo in logical pixels.
pub const LOGO_W: i32 = 49 * CELL_W;
pub const LOGO_H: i32 = 7 * CELL_H;
/// Outline and drop shadow reach this far past the letters.
const SHADOW: i32 = 3;

const LOAD: Duration = Duration::from_millis(450);
const REVEAL: Duration = Duration::from_millis(850);
const GLINT: Duration = Duration::from_millis(900);
const PERIOD: Duration = Duration::from_secs(20);
const INTRO_FRAME: Duration = Duration::from_millis(40);
const GLINT_FRAME: Duration = Duration::from_millis(50);

pub const TAGLINE: &str = "A MINIMAL X11 DESKTOP";

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Geom {
    /// Size of a logical pixel.
    pub s: i32,
    pub logo_x: i32,
    pub logo_y: i32,
    pub tag_y: f32,
    pub tag_px: f32,
    pub clock_y: f32,
    pub clock_px: f32,
    pub date_y: f32,
    pub date_px: f32,
    /// The two thin lines above the bottom controls.
    pub lines_y: i32,
}

impl Geom {
    /// Everything the logo, its outline and shadow cover (monitor local).
    pub fn logo_rect(&self) -> Rect {
        Rect {
            x: self.logo_x - self.s,
            y: self.logo_y - self.s,
            w: ((LOGO_W + SHADOW + 2) * self.s) as u32,
            h: ((LOGO_H + SHADOW + 2) * self.s) as u32,
        }
    }
}

fn filled(r: i32, c: i32) -> bool {
    r >= 0
        && c >= 0
        && (r as usize) < LOGO.len()
        && (c as usize) < LOGO[0].len()
        && LOGO[r as usize].as_bytes()[c as usize] == b'#'
}

/// Whether logical pixel (`lx`, `ly`) of the logo is part of a letter.
pub fn lit(lx: i32, ly: i32) -> bool {
    lx >= 0 && ly >= 0 && filled(ly / CELL_H, lx / CELL_W)
}

/// The logical pixel size for a monitor.
pub fn pixel_size(width: u32, height: u32) -> i32 {
    let by_w = (width as f32 * 0.62 / (LOGO_W + SHADOW + 2) as f32).floor() as i32;
    let by_h = (height as f32 * 0.2 / (LOGO_H + SHADOW + 2) as f32).floor() as i32;
    by_w.min(by_h).clamp(1, 8)
}

pub fn layout(ui: &Ui, width: u32, height: u32) -> Option<Layout> {
    let (w, h) = (width as f32, height as f32);
    let scale = scale_for(height);
    let s = pixel_size(width, height);
    if s < 2 {
        return None;
    }
    let logo_w = (LOGO_W * s) as f32;
    let logo_h = ((LOGO_H + SHADOW) * s) as f32;
    let tag_px = ((s as f32) * 0.75).round().max(2.0);
    let clock_px = (6.0 * scale).round().max(3.0);
    let date_px = (2.0 * scale).round().max(2.0);
    let column_w = (420.0 * scale).min(w - 64.0).max(280.0);
    let field_h = 44.0 * scale;
    let form_h = (12.0 + 10.0 + 44.0 + 22.0 + 10.0 + 44.0 + 30.0 + 46.0 + 50.0) * scale;
    let head_h = logo_h
        + 4.0 * s as f32
        + 7.0 * tag_px
        + 26.0 * scale
        + 7.0 * clock_px
        + 14.0 * scale
        + 7.0 * date_px
        + 30.0 * scale;
    let bottom = h - 70.0 * scale;
    let top = ((bottom - head_h - form_h) / 2.0).max(24.0 * scale);
    let logo_x = ((w - logo_w) / 2.0).round() as i32;
    let logo_y = top.round() as i32 + s;
    let tag_y = logo_y as f32 + logo_h + 4.0 * s as f32;
    let clock_y = tag_y + 7.0 * tag_px + 26.0 * scale;
    let date_y = clock_y + 7.0 * clock_px + 14.0 * scale;
    let form_top = date_y + 7.0 * date_px + 30.0 * scale;
    let left = ((w - column_w) / 2.0).round();
    let user_label = form_top + 12.0 * scale;
    let user_y = user_label + 10.0 * scale;
    let pass_label = user_y + field_h + 22.0 * scale;
    let pass_y = pass_label + 10.0 * scale;
    let button_y = pass_y + field_h + 30.0 * scale;
    let button_h = 46.0 * scale;
    if button_y + button_h + 40.0 * scale > bottom
        || Painter::retro_width(tag_px, TAGLINE) > w - 16.0
        || logo_w > w
    {
        return None;
    }
    let mut l = ui.layout_classic(width, height);
    l.left = left;
    l.column_w = column_w;
    l.field_h = field_h;
    l.user_label = user_label;
    l.user_y = user_y;
    l.pass_label = pass_label;
    l.pass_y = pass_y;
    l.button_y = button_y;
    l.button_h = button_h;
    l.button = (left, button_y, column_w, button_h);
    l.message = (w / 2.0, button_y + button_h + 28.0 * scale);
    l.banner = None;
    l.look = LookGeom::Chrome(Geom {
        s,
        logo_x,
        logo_y,
        tag_y,
        tag_px,
        clock_y,
        clock_px,
        date_y,
        date_px,
        lines_y: (h - 66.0 * scale) as i32,
    });
    Some(l)
}

/// The colours of the look.
#[derive(Clone, Debug)]
pub struct Pal {
    pub ramp: [Color; LOGO_H as usize],
    pub edge_light: Color,
    pub edge_dark: Color,
    pub outline: Color,
    pub shadow: Color,
    pub bars: [[Color; 7]; 3],
    pub star: Option<Color>,
    /// What the text stands on (the background, or a darkened wallpaper).
    pub ground: Color,
    pub tag: Color,
    pub clock: Color,
    pub date: Color,
    pub accent: Color,
    /// The drop shadow under text.
    pub text_shadow: Color,
}

fn bar(c: Color) -> [Color; 7] {
    [
        c.shade(-0.65),
        c.shade(-0.35),
        c,
        c.shade(0.55),
        c,
        c.shade(-0.35),
        c.shade(-0.65),
    ]
}

/// What text stands on: the background, or about the darkened wallpaper.
pub fn ground(theme: &Theme, wallpaper: bool) -> Color {
    if wallpaper {
        Color::new(34, 34, 36)
    } else {
        theme.background
    }
}

pub fn palette(theme: &Theme, wallpaper: bool) -> Pal {
    let ground = ground(theme, wallpaper);
    let light = ground.is_light();
    let accent = looks::colourful(theme.accent);
    let tint = |v: u8| Color::new(v, v, v).mix(accent, 0.06);
    let (w, l, g, d) = (tint(246), tint(196), tint(146), tint(96));
    let outline = if light {
        theme.foreground.shade(-0.55)
    } else {
        ground.shade(-0.8)
    };
    let brown = accent.shade(-0.55);
    let red = accent.shade(-0.2);
    let orange = accent;
    let yellow = accent.shade(0.45);
    let lred = accent.shade(0.2);
    let purple = accent.shade(-0.4).mix(outline, 0.4);
    let ramp = [
        w, w, w, l, l, l, g, g, g, l, l, w, w, l, g, d, g, l, w, w, outline, brown, red, red,
        orange, orange, yellow, yellow, orange, red, red, red, brown, brown, red, lred, lred, red,
        brown, brown, purple, purple,
    ];
    let neutral = if light {
        theme.muted
    } else {
        theme.foreground.mix(theme.muted, 0.5)
    };
    let (clock, date) = looks::on_ground(theme, wallpaper, ground);
    Pal {
        text_shadow: if light { theme.border } else { outline },
        ramp,
        edge_light: Color::WHITE.mix(accent, 0.04),
        edge_dark: brown,
        outline,
        shadow: accent.shade(-0.7).mix(Color::new(60, 40, 120), 0.35),
        bars: [bar(accent), bar(neutral), bar(accent.shade(-0.15))],
        star: (!light && !wallpaper).then(|| theme.muted.mix(ground, 0.3)),
        ground,
        tag: readable(accent.shade(0.15), ground, 4.5),
        clock,
        date,
        accent,
    }
}

fn hash(a: i32, b: i32) -> u32 {
    let mut h = (a as u32).wrapping_mul(0x9e37_79b1) ^ (b as u32).wrapping_mul(0x85eb_ca77);
    h ^= h >> 15;
    h = h.wrapping_mul(0x2c1b_3c6d);
    h ^ (h >> 12)
}

/// The three raster bars behind the logo, across the whole monitor.
fn raster_bars(p: &mut Painter, pal: &Pal, logo_y: i32, s: i32, wallpaper: bool) {
    let width = p.width();
    for (i, row) in [1, 16, 31].into_iter().enumerate() {
        for (k, colour) in pal.bars[i].iter().enumerate() {
            let y = logo_y + (row + k as i32) * s;
            if wallpaper {
                p.shade_rect(0, y, width, s as u32, *colour, 0.85);
            } else {
                p.fill(0, y, width, s as u32, *colour);
            }
        }
    }
}

fn stars(p: &mut Painter, pal: &Pal, s: i32) {
    let Some(star) = pal.star else {
        return;
    };
    let (w, h) = (p.width() as i32, p.height() as i32);
    let n = (w * h / 9000).min(600);
    for i in 0..n {
        let x = (hash(i, 1) % w as u32) as i32;
        let y = (hash(i, 2) % h as u32) as i32;
        let size = if hash(i, 3) % 7 == 0 {
            s.max(2) / 2 + 1
        } else {
            1
        };
        let c = if hash(i, 4) % 3 == 0 {
            star.mix(pal.ground, 0.5)
        } else {
            star
        };
        p.fill(x, y, size as u32, size as u32, c);
    }
}

/// Draw the logo with its top left letter pixel at (`x0`, `y0`): only
/// columns before `cutoff` (logical), a bright edge at the cutoff while
/// revealing, and a glint band at logical column `glint`.
pub fn render_logo(
    p: &mut Painter,
    pal: &Pal,
    x0: i32,
    y0: i32,
    s: i32,
    cutoff: i32,
    glint: Option<i32>,
) {
    let su = s as u32;
    let visible = |lx: i32, ly: i32| lx < cutoff && lit(lx, ly);
    for ly in 0..LOGO_H {
        for lx in 0..LOGO_W.min(cutoff) {
            if visible(lx, ly) {
                p.fill(
                    x0 + (lx + SHADOW) * s,
                    y0 + (ly + SHADOW) * s,
                    su,
                    su,
                    pal.shadow,
                );
            }
        }
    }
    for ly in 0..LOGO_H {
        for lx in 0..LOGO_W.min(cutoff) {
            if visible(lx, ly) {
                p.fill(
                    x0 + (lx - 1) * s,
                    y0 + (ly - 1) * s,
                    3 * su,
                    3 * su,
                    pal.outline,
                );
            }
        }
    }
    for ly in 0..LOGO_H {
        let (r, py) = (ly / CELL_H, ly % CELL_H);
        for lx in 0..LOGO_W.min(cutoff) {
            if !lit(lx, ly) {
                continue;
            }
            let (c, px) = (lx / CELL_W, lx % CELL_W);
            let mut col = pal.ramp[ly as usize];
            if let Some(g) = glint {
                let d = lx - ly / 2 - g;
                if (0..4).contains(&d) {
                    col = pal.edge_light;
                } else if d == -1 || d == 4 {
                    col = col.mix(pal.edge_light, 0.5);
                }
            }
            if (px == CELL_W - 1 && !filled(r, c + 1)) || (py == CELL_H - 1 && !filled(r + 1, c)) {
                col = pal.edge_dark;
            } else if (px == 0 && !filled(r, c - 1)) || (py == 0 && !filled(r - 1, c)) {
                col = pal.edge_light;
            }
            if cutoff < LOGO_W && lx >= cutoff - 3 {
                col = pal.edge_light;
            }
            p.fill(x0 + lx * s, y0 + ly * s, su, su, col);
        }
    }
}

/// Where the intro or glint stands.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Phase {
    Loading(u32),
    Reveal(f32),
    Glint(f32),
    Rest,
}

pub fn phase(elapsed: Duration) -> Phase {
    if elapsed < LOAD {
        return Phase::Loading((elapsed.as_millis() / INTRO_FRAME.as_millis()) as u32);
    }
    let t = elapsed - LOAD;
    if t < REVEAL {
        return Phase::Reveal(t.as_secs_f32() / REVEAL.as_secs_f32());
    }
    let t = t - REVEAL;
    if t < GLINT {
        return Phase::Glint(t.as_secs_f32() / GLINT.as_secs_f32());
    }
    let t = (t - GLINT).as_millis() % PERIOD.as_millis();
    let start = (PERIOD - GLINT).as_millis();
    if t >= start {
        Phase::Glint((t - start) as f32 / GLINT.as_millis() as f32)
    } else {
        Phase::Rest
    }
}

/// How long until the logo next changes.
pub fn next_change(elapsed: Duration) -> Duration {
    match phase(elapsed) {
        Phase::Loading(_) | Phase::Reveal(_) => INTRO_FRAME,
        Phase::Glint(_) => GLINT_FRAME,
        Phase::Rest => {
            let intro = LOAD + REVEAL + GLINT;
            let t = (elapsed.saturating_sub(intro)).as_millis() % PERIOD.as_millis();
            let start = (PERIOD - GLINT).as_millis();
            Duration::from_millis((start.saturating_sub(t)).max(1) as u64)
        }
    }
}

/// The logo's animation on the form monitor.
pub struct Anim {
    started: Instant,
    spot: Option<(Geom, Vec<u32>, Pal)>,
    rest_drawn: bool,
}

impl Default for Anim {
    fn default() -> Self {
        Self::new()
    }
}

impl Anim {
    pub fn new() -> Self {
        Self {
            started: Instant::now(),
            spot: None,
            rest_drawn: false,
        }
    }

    /// Pretend the intro is over (tests and snapshots).
    #[cfg(test)]
    pub fn skip_intro(&mut self) {
        if let Some(t) = Instant::now().checked_sub(LOAD + REVEAL + GLINT + Duration::from_secs(1))
        {
            self.started = t;
        }
    }

    pub fn clear(&mut self) {
        self.spot = None;
    }

    pub fn deadline(&self) -> Option<Instant> {
        self.spot.as_ref()?;
        let elapsed = self.started.elapsed();
        if phase(elapsed) == Phase::Rest && !self.rest_drawn {
            return Some(Instant::now());
        }
        Some(Instant::now() + next_change(elapsed))
    }

    /// Paint the logo as it stands now into the form painter. Returns the
    /// rectangle that changed (monitor local), if any.
    pub fn tick(&mut self, p: &mut Painter) -> Option<Rect> {
        let ph = phase(self.started.elapsed());
        if ph == Phase::Rest {
            if self.rest_drawn {
                return None;
            }
            self.rest_drawn = true;
        } else {
            self.rest_drawn = false;
        }
        self.paint_phase(p, ph)
    }

    /// After a full redraw (which shows the logo at rest): bring a running
    /// intro or glint back.
    pub fn paint_current(&self, p: &mut Painter) {
        let ph = phase(self.started.elapsed());
        if ph != Phase::Rest {
            self.paint_phase(p, ph);
        }
    }

    fn paint_phase(&self, p: &mut Painter, ph: Phase) -> Option<Rect> {
        let (g, under, pal) = self.spot.as_ref()?;
        let r = g.logo_rect();
        if r.x < 0 || r.y < 0 || r.x as u32 + r.w > p.width() || r.y as u32 + r.h > p.height() {
            return None;
        }
        p.put(r, under);
        match ph {
            Phase::Loading(frame) => {
                // A tape loader's flicker: thin stripes of the bar colours.
                let rows = r.h as i32 / g.s;
                for row in 0..rows {
                    let h = hash(row, frame as i32);
                    if h % 3 == 0 {
                        continue;
                    }
                    let c = pal.bars[(h % 3) as usize][(h / 3 % 7) as usize];
                    p.shade_rect(r.x, r.y + row * g.s, r.w, g.s as u32, c, 0.45);
                }
            }
            Phase::Reveal(t) => {
                let cutoff = (t * (LOGO_W + 4) as f32) as i32;
                render_logo(p, pal, g.logo_x, g.logo_y, g.s, cutoff, None);
            }
            Phase::Glint(t) => {
                let g_at = (t * (LOGO_W + LOGO_H) as f32) as i32 - LOGO_H / 2;
                render_logo(p, pal, g.logo_x, g.logo_y, g.s, i32::MAX, Some(g_at));
            }
            Phase::Rest => render_logo(p, pal, g.logo_x, g.logo_y, g.s, i32::MAX, None),
        }
        Some(r)
    }
}

pub fn paint_base(p: &mut Painter, theme: &Theme, g: &Geom, wallpaper: bool, anim: &mut Anim) {
    let pal = palette(theme, wallpaper);
    stars(p, &pal, g.s);
    raster_bars(p, &pal, g.logo_y, g.s, wallpaper);
    let r = g.logo_rect();
    let under = p.take(r);
    render_logo(p, &pal, g.logo_x, g.logo_y, g.s, i32::MAX, None);
    // Two thin lines over the bottom controls, as under a game's title.
    let width = p.width();
    let t = (g.s / 2).max(1) as u32;
    p.fill(0, g.lines_y, width, t, pal.accent.shade(-0.2));
    p.fill(0, g.lines_y + 2 * t as i32, width, t, pal.bars[1][2]);
    anim.spot = Some((*g, under, pal));
    anim.rest_drawn = false;
}

/// Another monitor: the bars and the logo at rest, centred.
pub fn paint_other(p: &mut Painter, theme: &Theme, wallpaper: bool) {
    let pal = palette(theme, wallpaper);
    let s = pixel_size(p.width(), p.height()).max(1);
    let x0 = (p.width() as i32 - LOGO_W * s) / 2;
    let y0 = (p.height() as i32 * 44 / 100) - LOGO_H * s / 2;
    stars(p, &pal, s);
    raster_bars(p, &pal, y0, s, wallpaper);
    render_logo(p, &pal, x0, y0, s, i32::MAX, None);
    let px = (s as f32 * 0.75).round().max(2.0);
    let tw = Painter::retro_width(px, TAGLINE);
    let tx = (p.width() as f32 - tw) / 2.0;
    let ty = (y0 + (LOGO_H + SHADOW + 4) * s) as f32;
    p.retro(tx + px, ty + px, px, 1.0, pal.text_shadow, None, TAGLINE);
    p.retro(tx, ty, px, 1.0, pal.tag, None, TAGLINE);
}

fn skin(theme: &Theme, pal: &Pal) -> Skin {
    let field = theme.surface;
    let (button, button_text) = looks::button_fill(pal.accent.shade(-0.1));
    Skin {
        label: pal.date,
        caps_labels: true,
        field,
        line: theme.border.mix(theme.muted, 0.35),
        focus: readable(pal.accent.shade(0.2), field, 3.0),
        focus_width: 2,
        radius: 0.0,
        text: readable(theme.foreground, field, 4.5),
        placeholder: readable(theme.border.mix(theme.muted, 0.55), field, 3.0),
        button,
        button_line: Some(button.shade(0.35)),
        button_text,
        busy: field,
        busy_text: readable(theme.muted, field, 4.5),
        error: readable(theme.error, pal.ground, 4.5),
        notice: pal.clock,
        detail: pal.date,
        shadow: Some((pal.outline, 4)),
        icons: None,
        lamp: None,
        caps_right: false,
    }
}

pub fn draw(ui: &Ui, p: &mut Painter, fonts: &Fonts, l: &Layout, g: &Geom) {
    let pal = palette(&ui.theme, ui.wallpaper);
    let w = p.width() as f32;
    let tw = Painter::retro_width(g.tag_px, TAGLINE);
    let tx = ((w - tw) / 2.0).round();
    let shadow = g.tag_px.max(1.0);
    p.retro(
        tx + shadow,
        g.tag_y + shadow,
        g.tag_px,
        1.0,
        pal.text_shadow,
        None,
        TAGLINE,
    );
    p.retro(tx, g.tag_y, g.tag_px, 1.0, pal.tag, None, TAGLINE);
    let cw = Painter::retro_width(g.clock_px, &ui.clock);
    let cx = ((w - cw) / 2.0).round();
    let off = (g.clock_px / 2.0).round().max(1.0);
    p.retro(
        cx + off,
        g.clock_y + off,
        g.clock_px,
        1.0,
        pal.text_shadow,
        None,
        &ui.clock,
    );
    p.retro(cx, g.clock_y, g.clock_px, 1.0, pal.clock, None, &ui.clock);
    let date = ui.date.to_uppercase();
    let dw = Painter::retro_width(g.date_px, &date);
    p.retro(
        ((w - dw) / 2.0).round(),
        g.date_y,
        g.date_px,
        1.0,
        pal.date,
        None,
        &date,
    );
    draw_parts(ui, p, fonts, l, ui.wallpaper);
}

/// The form, the bottom controls and the power dialog in the chrome
/// colours (`wallpaper`: they stand on the darkened wallpaper). The
/// `haxxrain-calm` look draws them the same way.
pub fn draw_parts(ui: &Ui, p: &mut Painter, fonts: &Fonts, l: &Layout, wallpaper: bool) {
    let pal = palette(&ui.theme, wallpaper);
    let k = skin(&ui.theme, &pal);
    looks::draw_form(ui, p, fonts, l, &k);
    let field = ui.theme.surface;
    looks::draw_controls(
        ui,
        p,
        fonts,
        l,
        &Controls {
            kind: ControlKind::Plain,
            text: pal.clock,
            dim: pal.date,
            focus: k.focus,
            fill: field,
            line: k.line,
            lamp_on: pal.accent,
            lamp_off: field,
        },
    );
    looks::draw_dialog(
        ui,
        p,
        fonts,
        &Dialog {
            panel: field,
            line: pal.accent,
            title: k.text,
            hint: readable(ui.theme.muted, field, 4.5),
            on: k.button,
            on_text: k.button_text,
            off: ui.theme.background,
            off_text: readable(ui.theme.muted, ui.theme.background, 4.5),
            radius: 0.0,
        },
    );
}

#[cfg(test)]
pub fn pairs(theme: &Theme) -> looks::Pairs {
    let mut out = Vec::new();
    for wallpaper in [false, true] {
        let pal = palette(theme, wallpaper);
        let k = skin(theme, &pal);
        out.push(("clock", pal.clock, pal.ground, 4.5));
        out.push(("tagline", pal.tag, pal.ground, 4.5));
        out.push(("date", pal.date, pal.ground, 4.5));
        out.push(("label", k.label, pal.ground, 4.5));
        out.push(("field text", k.text, k.field, 4.5));
        out.push(("button text", k.button_text, k.button, 4.5));
        out.push(("error", k.error, pal.ground, 4.5));
        out.push(("focus ring", k.focus, k.field, 3.0));
    }
    looks::Pairs(out)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_logo_spells_nirux_on_a_rectangular_grid() {
        assert!(LOGO.iter().all(|r| r.len() == LOGO[0].len()));
        assert!(lit(0, 0) && !lit(4 * 4, 0));
        assert!(!lit(-1, 0) && !lit(0, LOGO_H));
    }

    #[test]
    fn intro_then_rest_with_a_rare_glint() {
        let ms = Duration::from_millis;
        assert!(matches!(phase(ms(0)), Phase::Loading(_)));
        assert!(matches!(phase(ms(600)), Phase::Reveal(_)));
        assert!(matches!(phase(ms(1500)), Phase::Glint(_)));
        assert_eq!(phase(ms(3000)), Phase::Rest);
        // At rest the next change is the next glint, many seconds away.
        assert!(next_change(ms(3000)) > Duration::from_secs(10));
        let intro = LOAD + REVEAL + GLINT;
        assert!(matches!(phase(intro + PERIOD - ms(100)), Phase::Glint(_)));
        assert_eq!(phase(intro + PERIOD + ms(100)), Phase::Rest);
        // Animation never runs at more than 25 frames a second.
        assert!(INTRO_FRAME >= ms(40) && GLINT_FRAME >= ms(40));
    }

    #[test]
    fn the_logo_fits_and_grows_with_the_monitor() {
        assert_eq!(pixel_size(800, 600), 2);
        assert!(pixel_size(1920, 1080) >= 4);
        assert!(pixel_size(3840, 2160) <= 8);
        for (w, h) in [(800, 600), (1366, 768), (1920, 1080), (2560, 1440)] {
            let s = pixel_size(w, h);
            assert!((LOGO_W + SHADOW + 2) * s <= w as i32, "{w}x{h}");
        }
    }
}
