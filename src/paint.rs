use crate::theme::Color;
use nirukit::text::Text;
use std::cell::RefCell;
use std::path::Path;
use std::rc::Rc;

pub struct Painter {
    width: u32,
    height: u32,
    pixels: Vec<u32>,
}

/// One font of the greeter: NIRUKIT's text (the file memory-mapped, glyph
/// masks cached) without a symbol fallback, so the greeter never starts
/// `fc-match` and draws only the fonts below. Cloning shares it.
#[derive(Clone)]
pub struct Font(Rc<RefCell<Text>>);

impl Font {
    pub fn text(&self) -> std::cell::RefMut<'_, Text> {
        self.0.borrow_mut()
    }
}

pub struct Fonts {
    pub regular: Font,
    pub bold: Font,
    /// Monospace, for the `ascii` style's banner (the regular font when no
    /// monospace font is installed).
    pub mono: Font,
}

impl Fonts {
    pub fn load() -> Result<Self, String> {
        let regular = load_first(&[
            "/usr/share/fonts/truetype/dejavu/DejaVuSans.ttf",
            "/usr/share/fonts/truetype/liberation/LiberationSans-Regular.ttf",
            "/usr/share/fonts/TTF/DejaVuSans.ttf",
        ])?;
        let bold = load_first(&[
            "/usr/share/fonts/truetype/dejavu/DejaVuSans-Bold.ttf",
            "/usr/share/fonts/truetype/liberation/LiberationSans-Bold.ttf",
            "/usr/share/fonts/TTF/DejaVuSans-Bold.ttf",
        ])
        .unwrap_or_else(|_| regular.clone());
        let mono = load_first(&[
            "/usr/share/fonts/truetype/dejavu/DejaVuSansMono.ttf",
            "/usr/share/fonts/truetype/liberation/LiberationMono-Regular.ttf",
            "/usr/share/fonts/TTF/DejaVuSansMono.ttf",
            "/usr/share/fonts/dejavu/DejaVuSansMono.ttf",
        ])
        .unwrap_or_else(|_| regular.clone());
        Ok(Self {
            regular,
            bold,
            mono,
        })
    }
}

fn load_first(paths: &[&str]) -> Result<Font, String> {
    for path in paths {
        if Path::new(path).is_file() {
            let text = Text::new(Some(path)).map_err(|e| format!("cannot load {e}"))?;
            return Ok(Font(Rc::new(RefCell::new(text.without_fallback()))));
        }
    }
    Err("no usable system font found".into())
}

/// Coverage of pixel centre (`px`, `py`) by a rounded rectangle.
fn rounded_coverage(px: f32, py: f32, x: f32, y: f32, w: f32, h: f32, r: f32) -> f32 {
    let (cx, cy) = (x + w / 2.0, y + h / 2.0);
    let qx = (px - cx).abs() - (w / 2.0 - r);
    let qy = (py - cy).abs() - (h / 2.0 - r);
    let outside = (qx.max(0.0).powi(2) + qy.max(0.0).powi(2)).sqrt();
    let d = outside + qx.max(qy).min(0.0) - r;
    (0.5 - d).clamp(0.0, 1.0)
}

impl Painter {
    pub fn new(width: u32, height: u32) -> Self {
        Self {
            width,
            height,
            pixels: vec![0; (width * height) as usize],
        }
    }

    pub fn resize(&mut self, width: u32, height: u32) {
        let len = (width * height) as usize;
        self.width = width;
        self.height = height;
        if self.pixels.len() != len {
            self.pixels.resize(len, 0);
        }
    }

    /// A painter over existing pixels (`width` x `height`).
    pub fn from_pixels(width: u32, height: u32, pixels: Vec<u32>) -> Self {
        let mut p = Self {
            width,
            height,
            pixels,
        };
        p.pixels.resize((width * height) as usize, 0);
        p
    }

    pub fn into_pixels(self) -> Vec<u32> {
        self.pixels
    }

    /// A copy of the pixels under `r` (clipped to the painter).
    pub fn take(&self, r: crate::display::Rect) -> Vec<u32> {
        let mut out = Vec::with_capacity((r.w * r.h) as usize);
        for y in r.y..r.y + r.h as i32 {
            for x in r.x..r.x + r.w as i32 {
                let inside = x >= 0 && y >= 0 && x < self.width as i32 && y < self.height as i32;
                out.push(if inside {
                    self.pixels[(y as u32 * self.width + x as u32) as usize]
                } else {
                    0
                });
            }
        }
        out
    }

    /// Put back pixels taken with [`Painter::take`].
    pub fn put(&mut self, r: crate::display::Rect, src: &[u32]) {
        if src.len() != (r.w * r.h) as usize {
            return;
        }
        let mut i = 0;
        for y in r.y..r.y + r.h as i32 {
            for x in r.x..r.x + r.w as i32 {
                if x >= 0 && y >= 0 && x < self.width as i32 && y < self.height as i32 {
                    self.pixels[(y as u32 * self.width + x as u32) as usize] = src[i];
                }
                i += 1;
            }
        }
    }

    pub fn pixels(&self) -> &[u32] {
        &self.pixels
    }

    pub fn pixels_mut(&mut self) -> &mut [u32] {
        &mut self.pixels
    }

    pub fn width(&self) -> u32 {
        self.width
    }

    pub fn height(&self) -> u32 {
        self.height
    }

    pub fn clear(&mut self, color: Color) {
        self.pixels.fill(color.pixel());
    }

    /// Fill from a same-sized backdrop (the scaled wallpaper), or a color.
    pub fn clear_with(&mut self, backdrop: Option<&[u32]>, color: Color) {
        match backdrop {
            Some(src) if src.len() == self.pixels.len() => self.pixels.copy_from_slice(src),
            _ => self.clear(color),
        }
    }

    /// Antialiased ring (circle outline) of radius `r` and thickness `t`,
    /// leaving out the arc within `gap` radians of `gap_at` (0 = up,
    /// clockwise). Used for the power and restart icons.
    #[allow(clippy::too_many_arguments)]
    pub fn ring(&mut self, cx: f32, cy: f32, r: f32, t: f32, gap_at: f32, gap: f32, color: Color) {
        let reach = r + t;
        let (x0, x1) = ((cx - reach).floor() as i32, (cx + reach).ceil() as i32);
        let (y0, y1) = ((cy - reach).floor() as i32, (cy + reach).ceil() as i32);
        for py in y0..=y1 {
            for px in x0..=x1 {
                let dx = px as f32 + 0.5 - cx;
                let dy = py as f32 + 0.5 - cy;
                let d = (dx * dx + dy * dy).sqrt();
                let coverage = (t / 2.0 - (d - r).abs() + 0.5).clamp(0.0, 1.0);
                if coverage <= 0.0 {
                    continue;
                }
                if gap > 0.0 {
                    let angle = dx.atan2(-dy); // 0 = up, clockwise positive
                    let mut diff = (angle - gap_at).abs() % std::f32::consts::TAU;
                    if diff > std::f32::consts::PI {
                        diff = std::f32::consts::TAU - diff;
                    }
                    if diff < gap {
                        continue;
                    }
                }
                self.blend(px, py, color, coverage);
            }
        }
    }

    /// Small filled triangle, for the restart icon's arrow head.
    pub fn triangle(&mut self, a: (f32, f32), b: (f32, f32), c: (f32, f32), color: Color) {
        let x0 = a.0.min(b.0).min(c.0).floor() as i32;
        let x1 = a.0.max(b.0).max(c.0).ceil() as i32;
        let y0 = a.1.min(b.1).min(c.1).floor() as i32;
        let y1 = a.1.max(b.1).max(c.1).ceil() as i32;
        let edge = |p: (f32, f32), q: (f32, f32), x: f32, y: f32| {
            (q.0 - p.0) * (y - p.1) - (q.1 - p.1) * (x - p.0)
        };
        let area = edge(a, b, c.0, c.1);
        if area.abs() < f32::EPSILON {
            return;
        }
        for py in y0..=y1 {
            for px in x0..=x1 {
                // 4x4 supersampling for smooth edges.
                let mut hits = 0;
                for sy in 0..4 {
                    for sx in 0..4 {
                        let x = px as f32 + (sx as f32 + 0.5) / 4.0;
                        let y = py as f32 + (sy as f32 + 0.5) / 4.0;
                        let w0 = edge(b, c, x, y) / area;
                        let w1 = edge(c, a, x, y) / area;
                        let w2 = edge(a, b, x, y) / area;
                        if w0 >= 0.0 && w1 >= 0.0 && w2 >= 0.0 {
                            hits += 1;
                        }
                    }
                }
                if hits > 0 {
                    self.blend(px, py, color, hits as f32 / 16.0);
                }
            }
        }
    }

    pub fn fill(&mut self, x: i32, y: i32, w: u32, h: u32, color: Color) {
        let color = color.pixel();
        let x0 = x.max(0) as u32;
        let y0 = y.max(0) as u32;
        let x1 = (x.saturating_add(w as i32)).max(0) as u32;
        let y1 = (y.saturating_add(h as i32)).max(0) as u32;
        let x1 = x1.min(self.width);
        let y1 = y1.min(self.height);
        if x1 <= x0 || y1 <= y0 {
            return;
        }
        for row in y0..y1 {
            let start = (row * self.width + x0) as usize;
            let end = (row * self.width + x1) as usize;
            self.pixels[start..end].fill(color);
        }
    }

    /// A rectangle blended over what is there (`alpha` 0..1).
    pub fn shade_rect(&mut self, x: i32, y: i32, w: u32, h: u32, color: Color, alpha: f32) {
        let x0 = x.max(0);
        let y0 = y.max(0);
        let x1 = (x + w as i32).min(self.width as i32);
        let y1 = (y + h as i32).min(self.height as i32);
        for py in y0..y1 {
            for px in x0..x1 {
                self.blend(px, py, color, alpha);
            }
        }
    }

    /// A filled rectangle with antialiased corners of radius `r`.
    pub fn rounded(&mut self, x: f32, y: f32, w: f32, h: f32, r: f32, color: Color) {
        self.rounded_alpha(x, y, w, h, r, color, 1.0);
    }

    #[allow(clippy::too_many_arguments)]
    pub fn rounded_alpha(
        &mut self,
        x: f32,
        y: f32,
        w: f32,
        h: f32,
        r: f32,
        color: Color,
        alpha: f32,
    ) {
        let r = r.min(w / 2.0).min(h / 2.0).max(0.0);
        let (x0, y0) = (x.floor() as i32, y.floor() as i32);
        let (x1, y1) = ((x + w).ceil() as i32, (y + h).ceil() as i32);
        for py in y0.max(0)..y1.min(self.height as i32) {
            for px in x0.max(0)..x1.min(self.width as i32) {
                let c = rounded_coverage(px as f32 + 0.5, py as f32 + 0.5, x, y, w, h, r);
                if c > 0.0 {
                    self.blend(px, py, color, c * alpha);
                }
            }
        }
    }

    /// A one pixel outline of a rounded rectangle.
    pub fn rounded_stroke(&mut self, x: f32, y: f32, w: f32, h: f32, r: f32, color: Color) {
        let r = r.min(w / 2.0).min(h / 2.0).max(0.0);
        let (x0, y0) = (x.floor() as i32, y.floor() as i32);
        let (x1, y1) = ((x + w).ceil() as i32, (y + h).ceil() as i32);
        for py in y0.max(0)..y1.min(self.height as i32) {
            let inner_row = py > y0 + r.ceil() as i32 + 1 && py < y1 - r.ceil() as i32 - 2;
            for px in x0.max(0)..x1.min(self.width as i32) {
                if inner_row && px > x0 + 1 && px < x1 - 2 {
                    continue;
                }
                let (cx, cy) = (px as f32 + 0.5, py as f32 + 0.5);
                let outer = rounded_coverage(cx, cy, x, y, w, h, r);
                let inner = rounded_coverage(
                    cx,
                    cy,
                    x + 1.0,
                    y + 1.0,
                    w - 2.0,
                    h - 2.0,
                    (r - 1.0).max(0.0),
                );
                let c = (outer - inner).clamp(0.0, 1.0);
                if c > 0.0 {
                    self.blend(px, py, color, c);
                }
            }
        }
    }

    /// An antialiased line of thickness `t` with round ends.
    #[allow(clippy::too_many_arguments)]
    pub fn line(&mut self, x0: f32, y0: f32, x1: f32, y1: f32, t: f32, color: Color) {
        let reach = t / 2.0 + 1.0;
        let (bx0, bx1) = (x0.min(x1) - reach, x0.max(x1) + reach);
        let (by0, by1) = (y0.min(y1) - reach, y0.max(y1) + reach);
        let (dx, dy) = (x1 - x0, y1 - y0);
        let len2 = (dx * dx + dy * dy).max(1e-6);
        for py in by0.floor() as i32..=by1.ceil() as i32 {
            for px in bx0.floor() as i32..=bx1.ceil() as i32 {
                let (cx, cy) = (px as f32 + 0.5, py as f32 + 0.5);
                let k = (((cx - x0) * dx + (cy - y0) * dy) / len2).clamp(0.0, 1.0);
                let (ex, ey) = (cx - (x0 + k * dx), cy - (y0 + k * dy));
                let d = (ex * ex + ey * ey).sqrt();
                let c = (t / 2.0 - d + 0.5).clamp(0.0, 1.0);
                if c > 0.0 {
                    self.blend(px, py, color, c);
                }
            }
        }
    }

    /// An antialiased filled circle.
    pub fn disc(&mut self, cx: f32, cy: f32, r: f32, color: Color) {
        for py in (cy - r - 1.0).floor() as i32..=(cy + r + 1.0).ceil() as i32 {
            for px in (cx - r - 1.0).floor() as i32..=(cx + r + 1.0).ceil() as i32 {
                let (dx, dy) = (px as f32 + 0.5 - cx, py as f32 + 0.5 - cy);
                let c = (r - (dx * dx + dy * dy).sqrt() + 0.5).clamp(0.0, 1.0);
                if c > 0.0 {
                    self.blend(px, py, color, c);
                }
            }
        }
    }

    /// Text in the built-in retro font: each font pixel is a `px` square
    /// (`fill` < 1 leaves a gap, like LCD dots); `dim` paints the unlit
    /// dots. Returns the width drawn.
    #[allow(clippy::too_many_arguments)]
    pub fn retro(
        &mut self,
        x: f32,
        y: f32,
        px: f32,
        fill: f32,
        color: Color,
        dim: Option<Color>,
        text: &str,
    ) -> f32 {
        let dot = (px * fill).max(1.0);
        let mut pen = x;
        for ch in text.chars() {
            let g = crate::retro::glyph(ch);
            for (row, bits) in g.iter().enumerate().take(7) {
                for col in 0..8 {
                    let on = bits & (0x80 >> col) != 0;
                    let c = if on { Some(color) } else { dim };
                    if let Some(c) = c {
                        let (dx, dy) = (pen + col as f32 * px, y + row as f32 * px);
                        let (ix, iy) = (dx.round() as i32, dy.round() as i32);
                        let (ex, ey) = ((dx + dot).round() as i32, (dy + dot).round() as i32);
                        self.fill(ix, iy, (ex - ix).max(1) as u32, (ey - iy).max(1) as u32, c);
                    }
                }
            }
            pen += 8.0 * px;
        }
        pen - x
    }

    /// The width of `text` in the retro font at `px` per font pixel. The
    /// last column of a glyph is blank, so it is left out.
    pub fn retro_width(px: f32, text: &str) -> f32 {
        let n = text.chars().count() as f32;
        (n * 8.0 - 1.0).max(0.0) * px
    }

    pub fn border(&mut self, x: i32, y: i32, w: u32, h: u32, color: Color) {
        self.fill(x, y, w, 1, color);
        self.fill(x, y.saturating_add(h as i32 - 1), w, 1, color);
        self.fill(x, y, 1, h, color);
        self.fill(x.saturating_add(w as i32 - 1), y, 1, h, color);
    }

    pub fn text_width(&self, font: &Font, size: f32, text: &str) -> f32 {
        let mut t = font.text();
        let size = t.size(size);
        text.chars().map(|ch| t.advance(ch, size)).sum()
    }

    pub fn text(
        &mut self,
        font: &Font,
        size: f32,
        x: f32,
        baseline: f32,
        text: &str,
        color: Color,
    ) {
        self.text_spaced(font, size, x, baseline, text, color, 0.0);
    }

    #[allow(clippy::too_many_arguments)]
    pub fn text_spaced(
        &mut self,
        font: &Font,
        size: f32,
        x: f32,
        baseline: f32,
        text: &str,
        color: Color,
        spacing: f32,
    ) {
        // Each glyph at its pen, to a sixteenth of a pixel each way, its
        // mask cached by NIRUKIT.
        let mut t = font.text();
        let size = t.size(size);
        let mut pen = x;
        let mut one = [0u8; 4];
        for ch in text.chars() {
            let s = ch.encode_utf8(&mut one);
            t.draw_subpixel_with(pen, baseline, s, size, |px, py, a| {
                self.blend_alpha(px, py, color, u32::from(a));
            });
            pen += t.advance(ch, size) + spacing;
        }
    }

    pub fn centered_text(
        &mut self,
        font: &Font,
        size: f32,
        center_x: f32,
        baseline: f32,
        text: &str,
        color: Color,
    ) {
        let width = self.text_width(font, size, text);
        self.text(font, size, center_x - width / 2.0, baseline, text, color);
    }

    #[allow(clippy::too_many_arguments)]
    pub fn centered_spaced_text(
        &mut self,
        font: &Font,
        size: f32,
        center_x: f32,
        baseline: f32,
        text: &str,
        color: Color,
        spacing: f32,
    ) {
        let width = self.text_width(font, size, text)
            + spacing * text.chars().count().saturating_sub(1) as f32;
        self.text_spaced(
            font,
            size,
            center_x - width / 2.0,
            baseline,
            text,
            color,
            spacing,
        );
    }

    pub fn blend(&mut self, x: i32, y: i32, color: Color, coverage: f32) {
        let a = (coverage.clamp(0.0, 1.0) * 255.0).round() as u32;
        self.blend_alpha(x, y, color, a);
    }

    /// Blend with a coverage of 0 to 255 (a glyph mask's).
    fn blend_alpha(&mut self, x: i32, y: i32, color: Color, a: u32) {
        if x < 0 || y < 0 || x >= self.width as i32 || y >= self.height as i32 {
            return;
        }
        let index = (y as u32 * self.width + x as u32) as usize;
        let dst = self.pixels[index];
        let inv = 255 - a;
        let r = ((dst >> 16) & 0xff) * inv + u32::from(color.r) * a;
        let g = ((dst >> 8) & 0xff) * inv + u32::from(color.g) * a;
        let b = (dst & 0xff) * inv + u32::from(color.b) * a;
        self.pixels[index] = ((r / 255) << 16) | ((g / 255) << 8) | (b / 255);
    }
}
