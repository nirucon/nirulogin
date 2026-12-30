//! Colors and the optional `/etc/nirulogin/theme.toml`.
//!
//! The file is a flat list of `key = "value"` lines (section headers such as
//! `[palette]` are accepted and ignored). Unknown keys and malformed values are
//! ignored, so a missing or partial file always falls back to the built-in
//! NIRUX palette below.
//!
//! ```toml
//! background = "#0f0f10"
//! surface    = "#161618"
//! foreground = "#e5e5e5"
//! muted      = "#a8a8a8"
//! border     = "#2a2a2d"
//! accent     = "#5a5a60"
//! error      = "#d77a7a"
//! wallpaper  = "/usr/share/nirulogin/wallpaper.png"  # PNG, greeter-readable
//! dim        = "0.55"                                 # 0 = black, 1 = unchanged
//! style      = "ascii"                                # see Style
//! keyboard_idle_off_minutes = 5                       # see crate::keyboard
//! ```
//!
//! `style` picks the look: `ascii` (the default) types the NIRUX ascii
//! banner above the form, like the screensaver and lock screen; `classic` is
//! the plain title of NIRULOGIN 0.2; `chrome`, `deck` and `studio` are the
//! looks of NIRULOGIN 0.4. An unknown style is `ascii`, so an older greeter
//! reading a newer file still shows a working screen. `NIRULOGIN_STYLE`
//! (and `--style` in a preview) overrides the file. NIRUX also writes
//! `focus`, which is read as `accent` when no `accent` line comes first.

use std::path::{Path, PathBuf};

pub const THEME_FILE: &str = "/etc/nirulogin/theme.toml";

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Color {
    pub r: u8,
    pub g: u8,
    pub b: u8,
}

impl Color {
    pub const fn new(r: u8, g: u8, b: u8) -> Self {
        Self { r, g, b }
    }

    pub fn pixel(self) -> u32 {
        (u32::from(self.r) << 16) | (u32::from(self.g) << 8) | u32::from(self.b)
    }

    /// Linear blend: `t` = 0 gives `self`, 1 gives `other`.
    pub fn mix(self, other: Color, t: f32) -> Color {
        let t = t.clamp(0.0, 1.0);
        let ch = |a: u8, b: u8| (f32::from(a) + (f32::from(b) - f32::from(a)) * t).round() as u8;
        Color::new(
            ch(self.r, other.r),
            ch(self.g, other.g),
            ch(self.b, other.b),
        )
    }

    /// Relative luminance (WCAG), 0 to 1.
    pub fn luminance(self) -> f32 {
        let channel = |v: u8| {
            let c = f32::from(v) / 255.0;
            if c <= 0.039_28 {
                c / 12.92
            } else {
                ((c + 0.055) / 1.055).powf(2.4)
            }
        };
        0.2126 * channel(self.r) + 0.7152 * channel(self.g) + 0.0722 * channel(self.b)
    }

    /// Rough colourfulness, 0 (grey) to 1.
    pub fn saturation(self) -> f32 {
        let max = self.r.max(self.g).max(self.b);
        let min = self.r.min(self.g).min(self.b);
        if max == 0 {
            0.0
        } else {
            f32::from(max - min) / f32::from(max)
        }
    }

    pub fn is_light(self) -> bool {
        self.luminance() > 0.35
    }

    pub const BLACK: Color = Color::new(0, 0, 0);
    pub const WHITE: Color = Color::new(255, 255, 255);

    /// Scale towards black (`t` < 0) or white (`t` > 0).
    pub fn shade(self, t: f32) -> Color {
        if t < 0.0 {
            self.mix(Color::BLACK, -t)
        } else {
            self.mix(Color::WHITE, t)
        }
    }

    /// 0xRRGGBB.
    pub const fn from_pixel(rgb: u32) -> Self {
        Self::new((rgb >> 16) as u8, (rgb >> 8) as u8, rgb as u8)
    }

    pub fn parse(value: &str) -> Option<Self> {
        // "#rrggbb" or bare "rrggbb" (the form NIRUX appearance.toml uses),
        // read as NIRUWM and the other apps read it.
        nirukit::theme::parse_hex(value).map(Self::from_pixel)
    }
}

/// WCAG contrast between two colours, 1 to 21.
pub fn contrast(a: Color, b: Color) -> f32 {
    let (la, lb) = (a.luminance(), b.luminance());
    (la.max(lb) + 0.05) / (la.min(lb) + 0.05)
}

/// `fg`, moved towards black or white (whichever `bg` is not) just far
/// enough to reach `min` contrast against `bg`.
pub fn readable(fg: Color, bg: Color, min: f32) -> Color {
    if contrast(fg, bg) >= min {
        return fg;
    }
    let target = if bg.is_light() {
        Color::BLACK
    } else {
        Color::WHITE
    };
    for step in 1..=20 {
        let c = fg.mix(target, step as f32 / 20.0);
        if contrast(c, bg) >= min {
            return c;
        }
    }
    target
}

/// The login screen's look.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Style {
    /// The NIRUX ascii banner, typed out above the form: the greeter's own
    /// default and the fallback when another look does not fit or fails
    /// (NIRUX writes `haxxrain-calm` into theme.toml by default).
    #[default]
    Ascii,
    /// The plain "NIRUX" title and tagline.
    Classic,
    /// A retro chrome NIRUX logo over raster bars, like the NIRUX games.
    Chrome,
    /// A hi-fi front panel like NIRUX AUDIO: LCD clock and lamp buttons.
    Deck,
    /// Flat and modern like the NIRUX Studio REAPER theme.
    Studio,
    /// NIRUX haxxrain calm, as on the lock screen and the screensaver:
    /// binary rain behind the chrome NIRUX logo with the clock under it
    /// (NIRULOGIN 0.8.0; NIRUX's default look from 0.15.46).
    HaxxrainCalm,
}

impl Style {
    /// Every style, in the order settings list them.
    pub const ALL: [Style; 6] = [
        Style::Ascii,
        Style::Classic,
        Style::Chrome,
        Style::Deck,
        Style::Studio,
        Style::HaxxrainCalm,
    ];

    pub fn parse(value: &str) -> Option<Self> {
        let value = value.trim().to_ascii_lowercase();
        Self::ALL.into_iter().find(|s| s.name() == value)
    }

    pub fn name(self) -> &'static str {
        match self {
            Style::Ascii => "ascii",
            Style::Classic => "classic",
            Style::Chrome => "chrome",
            Style::Deck => "deck",
            Style::Studio => "studio",
            Style::HaxxrainCalm => "haxxrain-calm",
        }
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct Theme {
    pub background: Color,
    pub surface: Color,
    pub foreground: Color,
    pub muted: Color,
    pub border: Color,
    pub accent: Color,
    pub error: Color,
    pub wallpaper: Option<PathBuf>,
    pub dim: f32,
    pub style: Style,
    /// Minutes without input before the keyboard lighting goes dark (0:
    /// never; None: the helper's default).
    pub keyboard_idle_off_minutes: Option<u32>,
}

impl Default for Theme {
    /// NIRU Noir, the suite's default theme (its five base colours from
    /// NIRUKIT, the same table NIRUWM's apps use).
    fn default() -> Self {
        let [background, foreground, muted, border, accent] =
            nirukit::theme::builtin_colors("niru-noir")
                .unwrap_or([0x0f0f10, 0xe5e5e5, 0xa8a8a8, 0x2a2a2d, 0x5a5a60]);
        Self {
            background: Color::from_pixel(background),
            surface: Color::new(0x16, 0x16, 0x18),
            foreground: Color::from_pixel(foreground),
            muted: Color::from_pixel(muted),
            border: Color::from_pixel(border),
            accent: Color::from_pixel(accent),
            error: Color::new(0xd7, 0x7a, 0x7a),
            wallpaper: None,
            dim: 0.45,
            style: Style::Ascii,
            keyboard_idle_off_minutes: None,
        }
    }
}

impl Theme {
    pub fn load() -> Self {
        // NIRULOGIN_THEME points at another file for previews and tests.
        let path = std::env::var_os("NIRULOGIN_THEME")
            .map(PathBuf::from)
            .unwrap_or_else(|| PathBuf::from(THEME_FILE));
        let mut theme: Self = std::fs::read_to_string(path)
            .map(|text| Self::parse(&text))
            .unwrap_or_default();
        if let Some(style) = std::env::var("NIRULOGIN_STYLE")
            .ok()
            .and_then(|v| Style::parse(&v))
        {
            theme.style = style;
        }
        theme
    }

    pub fn parse(text: &str) -> Self {
        let mut theme = Self::default();
        let mut accent_set = false;
        for line in text.lines() {
            let line = line.trim();
            if line.is_empty() || line.starts_with('#') || line.starts_with('[') {
                continue;
            }
            let Some((key, value)) = line.split_once('=') else {
                continue;
            };
            let key = key.trim();
            let value = value.trim();
            let value = match value.strip_prefix('"') {
                Some(rest) => match rest.find('"') {
                    Some(end) => &rest[..end],
                    None => continue,
                },
                None => value.split('#').next().unwrap_or("").trim(),
            };
            let slot = match key {
                "background" => &mut theme.background,
                "surface" => &mut theme.surface,
                "foreground" => &mut theme.foreground,
                "muted" => &mut theme.muted,
                "border" => &mut theme.border,
                "accent" => {
                    accent_set = true;
                    &mut theme.accent
                }
                // NIRU themes call the accent `focus`.
                "focus" if !accent_set => &mut theme.accent,
                "error" => &mut theme.error,
                "wallpaper" => {
                    if value.starts_with('/') {
                        theme.wallpaper = Some(PathBuf::from(value));
                    }
                    continue;
                }
                "style" => {
                    if let Some(style) = Style::parse(value) {
                        theme.style = style;
                    }
                    continue;
                }
                "keyboard_idle_off_minutes" => {
                    if let Ok(m) = value.parse::<u32>() {
                        if m <= 1440 {
                            theme.keyboard_idle_off_minutes = Some(m);
                        }
                    }
                    continue;
                }
                "dim" => {
                    if let Ok(dim) = value.parse::<f32>() {
                        if dim.is_finite() {
                            theme.dim = dim.clamp(0.0, 1.0);
                        }
                    }
                    continue;
                }
                _ => continue,
            };
            if let Some(color) = Color::parse(value) {
                *slot = color;
            }
        }
        theme
    }
}

/// A decoded wallpaper in 0x00RRGGBB pixels.
pub struct Image {
    pub width: u32,
    pub height: u32,
    pub pixels: Vec<u32>,
}

/// Wallpapers larger than this (per side) are refused rather than decoded.
const MAX_SIDE: u32 = 16384;

pub fn load_png(path: &Path) -> Option<Image> {
    let file = std::fs::File::open(path).ok()?;
    let mut decoder = png::Decoder::new(std::io::BufReader::new(file));
    decoder.set_transformations(png::Transformations::normalize_to_color8());
    let mut reader = decoder.read_info().ok()?;
    let (width, height) = {
        let info = reader.info();
        (info.width, info.height)
    };
    if width == 0 || height == 0 || width > MAX_SIDE || height > MAX_SIDE {
        return None;
    }
    let mut buf = vec![0u8; reader.output_buffer_size()];
    let frame = reader.next_frame(&mut buf).ok()?;
    let channels = match frame.color_type {
        png::ColorType::Grayscale => 1,
        png::ColorType::GrayscaleAlpha => 2,
        png::ColorType::Rgb => 3,
        png::ColorType::Rgba => 4,
        png::ColorType::Indexed => return None,
    };
    let stride = frame.line_size;
    let mut pixels = Vec::with_capacity((width * height) as usize);
    for row in buf[..frame.buffer_size()]
        .chunks(stride)
        .take(height as usize)
    {
        for px in row.chunks(channels).take(width as usize) {
            let (r, g, b) = match channels {
                1 | 2 => (px[0], px[0], px[0]),
                _ => (px[0], px[1], px[2]),
            };
            pixels.push((u32::from(r) << 16) | (u32::from(g) << 8) | u32::from(b));
        }
    }
    (pixels.len() == (width * height) as usize).then_some(Image {
        width,
        height,
        pixels,
    })
}

/// Scale `image` to cover `w`×`h` (center crop, bilinear) and darken it.
pub fn cover(image: &Image, w: u32, h: u32, dim: f32) -> Vec<u32> {
    let mut out = vec![0u32; (w as usize) * (h as usize)];
    if w == 0 || h == 0 {
        return out;
    }
    let scale = (w as f32 / image.width as f32).max(h as f32 / image.height as f32);
    let off_x = (image.width as f32 * scale - w as f32) / 2.0;
    let off_y = (image.height as f32 * scale - h as f32) / 2.0;
    let dim = (dim.clamp(0.0, 1.0) * 256.0) as u32;
    let max_x = image.width - 1;
    let max_y = image.height - 1;
    for y in 0..h {
        let sy = ((y as f32 + 0.5 + off_y) / scale - 0.5).max(0.0);
        let y0 = (sy as u32).min(max_y);
        let y1 = (y0 + 1).min(max_y);
        let fy = ((sy - y0 as f32) * 256.0) as u32;
        for x in 0..w {
            let sx = ((x as f32 + 0.5 + off_x) / scale - 0.5).max(0.0);
            let x0 = (sx as u32).min(max_x);
            let x1 = (x0 + 1).min(max_x);
            let fx = ((sx - x0 as f32) * 256.0) as u32;
            let at = |x: u32, y: u32| image.pixels[(y * image.width + x) as usize];
            let (a, b, c, d) = (at(x0, y0), at(x1, y0), at(x0, y1), at(x1, y1));
            let mut pixel = 0u32;
            for shift in [16u32, 8, 0] {
                let ch = |p: u32| (p >> shift) & 0xff;
                let top = ch(a) * (256 - fx) + ch(b) * fx;
                let bottom = ch(c) * (256 - fx) + ch(d) * fx;
                let v = (top * (256 - fy) + bottom * fy) >> 16;
                pixel |= ((v * dim) >> 8).min(255) << shift;
            }
            out[(y * w + x) as usize] = pixel;
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn absent_theme_is_the_builtin_palette() {
        assert_eq!(Theme::parse(""), Theme::default());
        assert_eq!(Theme::default().background.pixel(), 0x0f0f10);
    }

    #[test]
    fn keyboard_idle_minutes() {
        let m = |t: &str| Theme::parse(t).keyboard_idle_off_minutes;
        assert_eq!(m(""), None);
        assert_eq!(m("keyboard_idle_off_minutes = 5\n"), Some(5));
        assert_eq!(m("keyboard_idle_off_minutes = 0 # never\n"), Some(0));
        assert_eq!(m("keyboard_idle_off_minutes = \"12\"\n"), Some(12));
        assert_eq!(m("keyboard_idle_off_minutes = 1441\n"), None);
        assert_eq!(m("keyboard_idle_off_minutes = -1\n"), None);
        assert_eq!(m("keyboard_idle_off_minutes = soon\n"), None);
    }

    #[test]
    fn theme_file_overrides_colors_and_wallpaper() {
        let theme = Theme::parse(
            "# NIRUX theme niru-nord\n[palette]\nbackground = \"#2e3440\"\naccent=\"#88C0D0\" # frost\n\
             error = \"red\"\nwallpaper = \"/usr/share/nirulogin/wallpaper.png\"\ndim = 0.6\nunknown = 1\n",
        );
        assert_eq!(theme.background, Color::new(0x2e, 0x34, 0x40));
        assert_eq!(theme.accent, Color::new(0x88, 0xc0, 0xd0));
        assert_eq!(theme.error, Theme::default().error, "invalid value ignored");
        assert_eq!(
            Theme::parse("surface = \"3b4252\"").surface,
            Color::new(0x3b, 0x42, 0x52)
        );
        assert_eq!(
            theme.wallpaper.as_deref(),
            Some(Path::new("/usr/share/nirulogin/wallpaper.png"))
        );
        assert!((theme.dim - 0.6).abs() < 1e-6);
        assert_eq!(Theme::parse("wallpaper = \"relative.png\"").wallpaper, None);
    }

    #[test]
    fn style_defaults_to_ascii_and_classic_brings_the_old_look_back() {
        assert_eq!(Theme::default().style, Style::Ascii);
        assert_eq!(Theme::parse("style = \"classic\"").style, Style::Classic);
        assert_eq!(Theme::parse("style = Classic # old").style, Style::Classic);
        assert_eq!(Theme::parse("style = \"crt\"").style, Style::Ascii);
        for style in Style::ALL {
            let text = format!("style = \"{}\"", style.name().to_uppercase());
            assert_eq!(Theme::parse(&text).style, style);
        }
        // An unknown style after a known one keeps the known one; a bare
        // unknown file line never breaks the rest.
        assert_eq!(
            Theme::parse("style = \"deck\"\nstyle = \"future\"").style,
            Style::Deck
        );
    }

    #[test]
    fn a_bad_theme_file_is_the_builtin_palette_and_ascii() {
        for text in [
            "\u{0}\u{1}garbage\n=\n[[[",
            "background = \"#zzzzzz\"\nstyle = 7",
            "style = \"chrome",
            "background",
        ] {
            let t = Theme::parse(text);
            assert_eq!(t.style, Style::Ascii, "{text:?}");
            assert_eq!(t.background, Theme::default().background);
        }
    }

    #[test]
    fn focus_is_the_accent_unless_accent_is_given() {
        let t = Theme::parse("focus = \"a63d2f\"");
        assert_eq!(t.accent, Color::new(0xa6, 0x3d, 0x2f));
        let t = Theme::parse("accent = \"112233\"\nfocus = \"a63d2f\"");
        assert_eq!(t.accent, Color::new(0x11, 0x22, 0x33));
    }

    #[test]
    fn readable_reaches_the_contrast_it_is_asked_for() {
        let bg = Color::new(0x0f, 0x0f, 0x10);
        let grey = Color::new(0x2a, 0x2a, 0x2d);
        assert!(contrast(readable(grey, bg, 4.5), bg) >= 4.5);
        let paper = Color::new(0xf3, 0xec, 0xe0);
        assert!(contrast(readable(paper, paper, 4.5), paper) >= 4.5);
        let ok = Color::new(0xe5, 0xe5, 0xe5);
        assert_eq!(readable(ok, bg, 4.5), ok);
    }

    #[test]
    fn cover_scales_crops_and_darkens() {
        let flat = Image {
            width: 2,
            height: 1,
            pixels: vec![0x808080, 0x808080],
        };
        let out = cover(&flat, 4, 4, 1.0);
        assert_eq!(out.len(), 16);
        assert!(out.iter().all(|&p| p == 0x808080));
        assert!(cover(&flat, 4, 4, 0.5).iter().all(|&p| p == 0x404040));
        // A 2:1 image covering a square keeps its center: left half white,
        // right half black.
        let split = Image {
            width: 4,
            height: 2,
            pixels: vec![0xffffff, 0xffffff, 0, 0, 0xffffff, 0xffffff, 0, 0],
        };
        let out = cover(&split, 2, 2, 1.0);
        assert!(out[0] > 0x808080 && out[1] < 0x808080);
    }
}
