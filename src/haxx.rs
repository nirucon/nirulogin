//! The `haxxrain-calm` look: NIRUX haxxrain calm as on the lock screen and
//! the screensaver. Binary rain in the theme's accent behind the chrome
//! NIRUX logo with the clock under it, then the form: the same scene
//! (`nirukit::retro::haxxrain`, cargo feature `haxxrain`) that NIRULOCK
//! and NIRUSCREENSAVER draw, so the three look the same. No time away.
//!
//! The rain never enters the form and the bottom controls
//! (`Scene::keep_clear`): those parts stand on the plain ground, are drawn
//! by `looks::draw_form` and `looks::draw_controls` like every other look,
//! and no frame of the rain touches them. Each frame only the cells that
//! changed are copied into the form monitor's base and presented, at
//! 15 frames a second. Other monitors show the rain and the logo still.

use crate::display::Rect;
use crate::looks::Geom as LookGeom;
use crate::paint::{Fonts, Painter};
use crate::theme::Theme;
use crate::{chrome, scale_for, Layout, Ui};
use nirukit::chrome::GRID_W;
use nirukit::retro::haxxrain::{self, Colours, Facts, Role, Scene};
use nirukit::retro::palette::Palette;
use std::time::{Duration, Instant};

/// The rain's frame interval: 15 frames a second, as on the lock.
const FRAME: Duration = Duration::from_millis(66);

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Geom {
    /// The logo's top (monitor local); the clock stands under it.
    pub logo_top: i32,
    /// Where the rain never goes: the form, and the bottom controls.
    pub form_clear: (i32, i32, i32, i32),
    pub bottom_clear: (i32, i32, i32, i32),
}

pub fn layout(ui: &Ui, width: u32, height: u32) -> Option<Layout> {
    let (w, h) = (width as f32, height as f32);
    let scale = scale_for(height);
    let (s, block) = haxxrain::calm_logo_block(width as i32, height as i32);
    if s < 2 || GRID_W * s > width as i32 {
        return None;
    }
    let column_w = (420.0 * scale).min(w - 64.0).max(280.0);
    let field_h = 44.0 * scale;
    let form_h = (12.0 + 10.0 + 44.0 + 22.0 + 10.0 + 44.0 + 30.0 + 46.0 + 50.0) * scale;
    let gap = 30.0 * scale;
    let bottom = h - 70.0 * scale;
    let top = ((bottom - block as f32 - gap - form_h) / 2.0).max(24.0 * scale);
    let form_top = top + block as f32 + gap;
    let left = ((w - column_w) / 2.0).round();
    let user_label = form_top + 12.0 * scale;
    let user_y = user_label + 10.0 * scale;
    let pass_label = user_y + field_h + 22.0 * scale;
    let pass_y = pass_label + 10.0 * scale;
    let button_y = pass_y + field_h + 30.0 * scale;
    let button_h = 46.0 * scale;
    if button_y + button_h + 40.0 * scale > bottom {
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
    // The form with room for its focus ring, the Caps Lock warning and two
    // message lines; the bottom band with the layout switch and power.
    let margin = 24.0 * scale;
    let fx = (left - margin).max(0.0);
    let fy = (form_top - 8.0 * scale).max(0.0);
    let fw = (column_w + 2.0 * margin).min(w - fx);
    let fh = (l.message.1 + 40.0 * scale).min(bottom) - fy;
    let by = (h - 70.0 * scale).max(0.0) as i32;
    l.look = LookGeom::Haxx(Geom {
        logo_top: top.round() as i32,
        form_clear: (fx as i32, fy as i32, fw as i32, fh as i32),
        bottom_clear: (0, by, width as i32, height as i32 - by),
    });
    Some(l)
}

/// The scene's colours from the login theme.
fn colours(theme: &Theme) -> Colours {
    // Pure black ground, as NIRULOCK and NIRUSCREENSAVER have it for
    // every theme, so the three screens are the same picture.
    let pal = Palette {
        background: 0x000000,
        foreground: theme.foreground.pixel(),
        muted: theme.muted.pixel(),
        border: theme.border.pixel(),
        focus: theme.accent.pixel(),
    };
    Colours::new(&pal, theme.error.pixel())
}

fn seed() -> u32 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.subsec_nanos() ^ d.as_secs() as u32)
        .unwrap_or(7)
}

/// The rain on the form monitor while the look is shown.
pub struct Anim {
    scene: Option<Scene>,
    started: Instant,
    next: Instant,
}

impl Default for Anim {
    fn default() -> Self {
        Self::new()
    }
}

impl Anim {
    pub fn new() -> Self {
        let now = Instant::now();
        Self {
            scene: None,
            started: now,
            next: now,
        }
    }

    pub fn clear(&mut self) {
        self.scene = None;
    }

    pub fn deadline(&self) -> Option<Instant> {
        self.scene.as_ref().map(|_| self.next)
    }

    /// Advance the rain to now: the changed rectangles (monitor local) are
    /// copied into `base` (the form monitor's static layer, when there is
    /// one) and into the painter; the caller presents them.
    pub fn tick(&mut self, p: &mut Painter, base: Option<&mut [u32]>, clock: &str) -> Vec<Rect> {
        let Some(scene) = self.scene.as_mut() else {
            return Vec::new();
        };
        let now = Instant::now();
        self.next = now + FRAME;
        if (p.width() as i32, p.height() as i32) != (scene.w, scene.h) {
            return Vec::new();
        }
        let t = now.duration_since(self.started).as_secs_f32();
        let facts = Facts {
            time: clock,
            afk: "",
            away: "",
            prompt: None,
        };
        let rects = scene.update(t, &facts);
        let img = scene.picture();
        let mut base = base.filter(|b| b.len() == (img.w * img.h) as usize);
        let mut out = Vec::with_capacity(rects.len());
        for (x, y, w, h) in rects {
            let (x0, y0) = (x.max(0), y.max(0));
            let (x1, y1) = ((x + w).min(img.w), (y + h).min(img.h));
            if x1 <= x0 || y1 <= y0 {
                continue;
            }
            for row in y0..y1 {
                let a = (row * img.w + x0) as usize;
                let b = (row * img.w + x1) as usize;
                if let Some(base) = base.as_deref_mut() {
                    base[a..b].copy_from_slice(&img.px[a..b]);
                }
                p.pixels_mut()[a..b].copy_from_slice(&img.px[a..b]);
            }
            out.push(Rect {
                x: x0,
                y: y0,
                w: (x1 - x0) as u32,
                h: (y1 - y0) as u32,
            });
        }
        out
    }
}

/// The form monitor's base: the rain, the logo and the clock as they stand
/// at the start, with the form and the bottom band left as ground.
pub fn paint_base(p: &mut Painter, theme: &Theme, g: &Geom, clock: &str, anim: &mut Anim) {
    let (w, h) = (p.width() as i32, p.height() as i32);
    let mut scene = Scene::new_calm(w, h, Role::Logo, colours(theme), None, seed(), false)
        .with_logo_top(g.logo_top);
    scene.keep_clear(g.form_clear);
    scene.keep_clear(g.bottom_clear);
    let facts = Facts {
        time: clock,
        afk: "",
        away: "",
        prompt: None,
    };
    scene.update(0.0, &facts);
    let img = scene.picture();
    if img.px.len() == p.pixels().len() {
        p.pixels_mut().copy_from_slice(&img.px);
    }
    let now = Instant::now();
    anim.started = now;
    anim.next = now + FRAME;
    anim.scene = Some(scene);
}

/// Another monitor: the rain and the logo, still.
pub fn paint_other(p: &mut Painter, theme: &Theme) {
    let (w, h) = (p.width() as i32, p.height() as i32);
    let mut scene = Scene::new(w, h, Role::Logo, colours(theme), None, seed(), true);
    scene.update(0.0, &Facts::default());
    let img = scene.picture();
    if img.px.len() == p.pixels().len() {
        p.pixels_mut().copy_from_slice(&img.px);
    }
}

/// The live parts: the form, the controls and the power dialog, as the
/// `chrome` look draws them on a dark ground (its wallpaper colours: the
/// ground here is black whatever the theme, so a light theme's text must
/// read on dark).
pub fn draw(ui: &Ui, p: &mut Painter, fonts: &Fonts, l: &Layout) {
    chrome::draw_parts(ui, p, fonts, l, true);
}

#[cfg(test)]
pub fn pairs(theme: &Theme) -> crate::looks::Pairs {
    chrome::pairs(theme)
}
