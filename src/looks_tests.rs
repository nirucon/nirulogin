//! Tests for the looks: geometry on many monitor sizes, colour contrast in
//! every NIRU theme, the fallbacks to ascii, the preview's limits and
//! snapshots of all five looks.
//!
//! `NIRULOGIN_SNAPSHOTS=/some/dir cargo test snapshots` writes the
//! snapshot images (PNG) there.

use super::*;
use crate::theme::contrast;

/// The built-in NIRU themes as NIRUX writes them to theme.toml: name,
/// background, foreground, muted, border, focus (from NIRUWM's themes).
const NIRU_THEMES: [(&str, &str, &str, &str, &str, &str); 10] = [
    (
        "niru-noir",
        "0f0f10",
        "e5e5e5",
        "a8a8a8",
        "2a2a2d",
        "5a5a60",
    ),
    (
        "niru-nord",
        "2e3440",
        "eceff4",
        "9aa5b1",
        "3b4252",
        "88c0d0",
    ),
    (
        "niru-satie",
        "141414",
        "dedad4",
        "8f8b86",
        "2a2724",
        "b08d7d",
    ),
    (
        "niru-carl-larsson",
        "f3ece0",
        "3b3228",
        "7d6f5f",
        "d8cdbb",
        "a63d2f",
    ),
    (
        "niru-forest-vigil",
        "0b100c",
        "d8ded2",
        "96a292",
        "2b362c",
        "8aa87e",
    ),
    (
        "niru-blood-of-urdr",
        "120808",
        "e8d6cf",
        "b09a92",
        "3a1d1b",
        "c96050",
    ),
    (
        "niru-root-and-stone",
        "17100b",
        "eadfd2",
        "b5a08c",
        "3a2a1e",
        "c19768",
    ),
    (
        "niru-blue-horizon",
        "0b1821",
        "dce6eb",
        "93a6b2",
        "243846",
        "86aec8",
    ),
    (
        "niru-the-norns",
        "111110",
        "ece9e4",
        "a6a19b",
        "3b3936",
        "c9c2b9",
    ),
    (
        "niru-winter-nights",
        "1f232b",
        "ead9c3",
        "b9aa9a",
        "4e5157",
        "d8c4aa",
    ),
];

/// A theme file the way `nirux login sync` writes it (surface is the
/// background 6 % of the way to the text colour; error depends on light).
fn theme_file(t: &(&str, &str, &str, &str, &str, &str)) -> Theme {
    let bg = Color::parse(t.1).unwrap();
    let fg = Color::parse(t.2).unwrap();
    let surface = bg.mix(fg, 0.06);
    let error = if bg.is_light() { "b03a2e" } else { "d77a7a" };
    Theme::parse(&format!(
        "# NIRULOGIN owner: test\n# theme {}\nbackground = \"{}\"\nsurface = \"{:02x}{:02x}{:02x}\"\nforeground = \"{}\"\nmuted = \"{}\"\nborder = \"{}\"\nfocus = \"{}\"\nerror = \"{}\"\n",
        t.0, t.1, surface.r, surface.g, surface.b, t.2, t.3, t.4, t.5, error
    ))
}

fn dark() -> Theme {
    theme_file(&NIRU_THEMES[0])
}

fn light() -> Theme {
    theme_file(&NIRU_THEMES[3])
}

fn ui_with(theme: Theme, style: Style) -> Ui {
    let mut theme = theme;
    theme.style = style;
    let mut u = Ui::new(
        theme,
        vec!["se".into(), "us".into()],
        "se".into(),
        "alice".into(),
    );
    u.style = style;
    u
}

const SIZES: [(u32, u32); 9] = [
    (1024, 768),
    (1280, 800),
    (1280, 1024),
    (1366, 768),
    (1920, 1080),
    (1920, 1200),
    (2560, 1440),
    (3840, 2160),
    (1080, 1920),
];

#[test]
fn every_look_fits_common_monitors_with_its_controls_apart() {
    for style in [
        Style::Chrome,
        Style::Deck,
        Style::Studio,
        Style::HaxxrainCalm,
    ] {
        for (w, h) in SIZES {
            let u = ui_with(dark(), style);
            let l = looks::layout(&u, style, w, h)
                .unwrap_or_else(|| panic!("{} does not fit {w}x{h}", style.name()));
            assert!(looks::fits(&l, w, h), "{} {w}x{h}", style.name());
            assert_ne!(l.look, looks::Geom::Plain);
            // The fields are tall enough to type in and wide enough for a
            // long name, and the form is above the bottom controls.
            assert!(l.field_h >= 28.0 && l.column_w >= 200.0, "{w}x{h}");
            assert!(l.user_y + l.field_h < l.pass_y, "{w}x{h}");
            assert!(l.message.1 < l.language.1 as f32 + 4.0, "{w}x{h}");
            // Hit testing finds every control where it is drawn.
            let centre = |r: (i32, i32, i32, i32)| {
                (
                    f64::from(r.0) + f64::from(r.2) / 2.0,
                    f64::from(r.1) + f64::from(r.3) / 2.0,
                )
            };
            assert_eq!(
                u.hit_field(w, h, ((l.left + 20.0) as f64, (l.user_y + 5.0) as f64)),
                Some(Field::Username)
            );
            assert_eq!(
                u.hit_field(w, h, ((l.left + 20.0) as f64, (l.pass_y + 5.0) as f64)),
                Some(Field::Password)
            );
            let b = l.button;
            assert!(u.hit_button(w, h, ((b.0 + b.2 / 2.0) as f64, (b.1 + b.3 / 2.0) as f64)));
            assert_eq!(
                u.hit_power(w, h, centre(l.power_off)),
                Some(PowerAction::PowerOff)
            );
            assert_eq!(
                u.hit_power(w, h, centre(l.reboot)),
                Some(PowerAction::Reboot)
            );
            assert!(u.hit_language(w, h, centre(l.language)));
            assert_eq!(looks::effective(&u, style, w, h), style);
        }
    }
}

#[test]
fn chrome_puts_the_logo_above_the_clock_and_the_form() {
    let u = ui_with(dark(), Style::Chrome);
    for (w, h) in SIZES {
        let l = u.layout(w, h);
        let looks::Geom::Chrome(g) = l.look else {
            panic!("chrome layout");
        };
        let logo = g.logo_rect();
        assert!(logo.x >= 0 && logo.x + logo.w as i32 <= w as i32, "{w}x{h}");
        assert!((logo.y + logo.h as i32) as f32 <= g.tag_y + 1.0, "{w}x{h}");
        assert!(g.tag_y < g.clock_y && g.clock_y < g.date_y, "{w}x{h}");
        assert!(g.date_y + 7.0 * g.date_px < l.user_label, "{w}x{h}");
    }
}

#[test]
fn deck_keeps_the_lcd_form_and_lamps_on_its_panel() {
    let u = ui_with(dark(), Style::Deck);
    for (w, h) in SIZES {
        let l = u.layout(w, h);
        let looks::Geom::Deck(g) = l.look else {
            panic!("deck layout");
        };
        let (px, py, pw, ph) = g.panel;
        let inside = |x: f32, y: f32, rw: f32, rh: f32| {
            x >= px && y >= py && x + rw <= px + pw && y + rh <= py + ph
        };
        assert!(inside(g.lcd.0, g.lcd.1, g.lcd.2, g.lcd.3), "{w}x{h}");
        assert!(inside(l.left, l.user_y, l.column_w, l.field_h), "{w}x{h}");
        assert!(
            inside(l.button.0, l.button.1, l.button.2, l.button.3),
            "{w}x{h}"
        );
        for r in [l.language, l.power_off, l.reboot] {
            assert!(
                inside(r.0 as f32, r.1 as f32, r.2 as f32, r.3 as f32),
                "{w}x{h}"
            );
        }
        // The clock fills a good part of the LCD.
        let cw = Painter::retro_width(g.clock_px, "88:88");
        assert!(cw < g.lcd.2 && cw > g.lcd.2 * 0.3, "{w}x{h}");
        assert!(g.lcd.1 + g.lcd.3 < l.user_label, "{w}x{h}");
    }
}

#[test]
fn studio_is_two_columns_when_wide_and_stacked_when_narrow() {
    let u = ui_with(dark(), Style::Studio);
    let wide = u.layout(1920, 1080);
    let looks::Geom::Studio(g) = wide.look else {
        panic!("studio layout");
    };
    assert!(!g.centred && g.divider_x.is_some());
    assert!(g.clock.0 < g.card.0, "clock left of the card");
    let tall = u.layout(1080, 1920);
    let looks::Geom::Studio(g) = tall.look else {
        panic!("studio layout");
    };
    assert!(g.centred && g.divider_x.is_none());
    assert!(g.clock.1 < g.card.1, "clock above the card");
    for (w, h) in SIZES {
        let l = u.layout(w, h);
        let looks::Geom::Studio(g) = l.look else {
            panic!("studio layout");
        };
        let (cx, cy, cw, ch) = g.card;
        assert!(l.left >= cx && l.left + l.column_w <= cx + cw, "{w}x{h}");
        assert!(l.message.1 < cy + ch, "{w}x{h}");
        assert!(cy + ch < g.bar_y, "{w}x{h}");
    }
}

#[test]
fn every_look_reads_well_in_every_niru_theme() {
    for t in NIRU_THEMES.iter() {
        let theme = theme_file(t);
        for style in [
            Style::Chrome,
            Style::Deck,
            Style::Studio,
            Style::HaxxrainCalm,
        ] {
            for (what, fg, bg, min) in looks::pairs(style, &theme).0 {
                let c = contrast(fg, bg);
                assert!(
                    c >= min - 0.01,
                    "{} {}: {what} {fg:?} on {bg:?} is {c:.2}, needs {min}",
                    t.0,
                    style.name()
                );
            }
        }
    }
}

#[test]
fn a_look_that_does_not_fit_or_fails_falls_back_to_ascii() {
    // Too small for the new looks: ascii, which always draws.
    for style in [
        Style::Chrome,
        Style::Deck,
        Style::Studio,
        Style::HaxxrainCalm,
    ] {
        let u = ui_with(dark(), style);
        assert_eq!(looks::effective(&u, style, 400, 300), Style::Ascii);
    }
    let Ok(fonts) = Fonts::load() else {
        return;
    };
    for style in [
        Style::Chrome,
        Style::Deck,
        Style::Studio,
        Style::HaxxrainCalm,
    ] {
        let mut u = ui_with(dark(), style);
        u.fault = true;
        let mut lk = test_looks(&fonts, &u.theme);
        let screen = display::plan_screen(1280, 800, &[], None);
        let scene = build_scene(screen, &mut u, None, &mut lk, &fonts);
        assert_eq!(u.style, style);
        let mut painter = Painter::new(1280, 800);
        u.draw(
            &mut painter,
            &fonts,
            scene.form_backdrop.as_deref(),
            scene.form_base.as_deref(),
        );
        assert_eq!(u.style, Style::Ascii, "{}", style.name());
        assert!(u.fell_back && u.broken);
        // The fallback frame already shows the form.
        assert!(distinct(painter.pixels()) > 16);
        // The rebuilt scene stays on ascii, with its banner.
        let screen = display::plan_screen(1280, 800, &[], None);
        let _scene = build_scene(screen, &mut u, None, &mut lk, &fonts);
        assert_eq!(u.style, Style::Ascii);
        assert!(!u.fell_back);
        assert_eq!(lk.ascii.banners.len(), 1);
        assert!(u.ascii.is_some());
    }
}

#[test]
fn unknown_styles_and_bad_files_are_ascii() {
    assert_eq!(Theme::parse("style = \"vaporwave\"").style, Style::Ascii);
    assert_eq!(Theme::parse("\u{fffd}\u{0}").style, Style::Ascii);
    let o = Options::parse(&["--style".into(), "nope".into()]).unwrap();
    assert_eq!(o.style, Some(Style::Ascii));
    let o = Options::parse(&["--style".into(), "Deck".into()]).unwrap();
    assert_eq!(o.style, Some(Style::Deck));
}

#[test]
fn the_command_line_is_parsed_strictly() {
    let args = |a: &[&str]| a.iter().map(|s| s.to_string()).collect::<Vec<_>>();
    let o = Options::parse(&args(&[
        "--preview",
        "--style",
        "studio",
        "--size",
        "1600x900",
    ]))
    .unwrap();
    assert!(o.preview);
    assert_eq!(o.style, Some(Style::Studio));
    assert_eq!(o.size, (1600, 900));
    assert_eq!(Options::parse(&[]).unwrap().size, (1280, 800));
    assert!(Options::parse(&args(&["--size", "10x10"])).is_err());
    assert!(Options::parse(&args(&["--size"])).is_err());
    assert!(Options::parse(&args(&["--style"])).is_err());
    assert!(Options::parse(&args(&["--bogus"])).is_err());
}

#[test]
fn a_preview_never_powers_off_or_changes_the_keyboard() {
    let mut u = ui_with(dark(), Style::Deck);
    u.preview = true;
    u.open_power_dialog(PowerAction::PowerOff);
    assert!(!begin_power(&mut u, PowerAction::PowerOff));
    assert_eq!(u.pending_power, None);
    assert_eq!(u.powering, None);
    assert_eq!(u.notice, "Preview: Power off is disabled");
    assert!(!begin_power(&mut u, PowerAction::Reboot));
    assert_eq!(u.notice, "Preview: Restart is disabled");
    // The layout switch shows the next layout without setxkbmap.
    u.cycle_layout();
    assert_eq!(u.layout, "us");
    assert_eq!(u.password_placeholder(), "Password · US");
    // Outside a preview a power action goes ahead.
    let mut g = ui_with(dark(), Style::Deck);
    assert!(begin_power(&mut g, PowerAction::Reboot));
    assert_eq!(g.powering, Some(PowerAction::Reboot));
}

#[test]
fn tab_order_and_keys_are_the_same_in_every_look() {
    for style in Style::ALL {
        let mut u = ui_with(dark(), style);
        let mut seen = vec![u.focus];
        for _ in 0..5 {
            u.move_focus(false);
            seen.push(u.focus);
        }
        assert_eq!(
            seen,
            [
                Field::Password,
                Field::Layout,
                Field::PowerOff,
                Field::Reboot,
                Field::Username,
                Field::Password
            ],
            "{}",
            style.name()
        );
    }
}

fn distinct(pixels: &[u32]) -> usize {
    let mut v: Vec<u32> = pixels.iter().step_by(7).copied().collect();
    v.sort_unstable();
    v.dedup();
    v.len()
}

fn test_looks(fonts: &Fonts, theme: &Theme) -> Looks {
    let mut a = Ascii::new(
        fonts.mono.clone(),
        ascii::Colours {
            accent: ascii::banner_colour(theme.accent, theme.foreground, theme.background),
            foreground: theme.foreground,
            muted: theme.muted,
        },
    );
    a.skip_typing();
    let mut chrome = chrome::Anim::new();
    chrome.skip_intro();
    Looks {
        ascii: a,
        chrome,
        haxx: haxx::Anim::new(),
    }
}

/// Compose the whole screen as the greeter would show it.
fn render(
    fonts: &Fonts,
    theme: &Theme,
    style: Style,
    width: u32,
    height: u32,
    monitors: &[(Rect, bool)],
    wallpaper: Option<&Image>,
) -> (Vec<u32>, Screen, Ui) {
    let screen = display::plan_screen(width, height, monitors, None);
    let mut u = ui_with(theme.clone(), style);
    u.wallpaper = wallpaper.is_some();
    u.type_text("hunter2");
    let mut lk = test_looks(fonts, &u.theme);
    let scene = build_scene(screen, &mut u, wallpaper, &mut lk, fonts);
    let form = scene.screen.form;
    let mut painter = Painter::new(form.w, form.h);
    u.draw(
        &mut painter,
        fonts,
        scene.form_backdrop.as_deref(),
        scene.form_base.as_deref(),
    );
    if let Some(index) = lk.ascii.banners.iter().position(|b| b.area == form) {
        lk.ascii.paint(
            index,
            &mut Canvas {
                pixels: painter.pixels_mut(),
                x: form.x,
                y: form.y,
                width: form.w,
                height: form.h,
            },
        );
    }
    let mut frame = scene.frame.clone();
    blit(&mut frame, scene.screen.width, &form, painter.pixels());
    (frame, scene.screen, u)
}

fn write_png(path: &std::path::Path, w: u32, h: u32, frame: &[u32]) {
    let file = std::fs::File::create(path).unwrap();
    let mut enc = png::Encoder::new(std::io::BufWriter::new(file), w, h);
    enc.set_color(png::ColorType::Rgb);
    enc.set_depth(png::BitDepth::Eight);
    let rgb: Vec<u8> = frame
        .iter()
        .flat_map(|p| [(p >> 16) as u8, (p >> 8) as u8, *p as u8])
        .collect();
    enc.write_header().unwrap().write_image_data(&rgb).unwrap();
}

fn monitor_pixels(frame: &[u32], width: u32, m: &Rect) -> Vec<u32> {
    frame
        .chunks(width as usize)
        .skip(m.y as usize)
        .take(m.h as usize)
        .flat_map(|row| row[m.x as usize..(m.x + m.w as i32) as usize].to_vec())
        .collect()
}

/// A soft gradient picture standing in for a NIRUX wallpaper.
fn wallpaper() -> Image {
    let (w, h) = (64u32, 36u32);
    let mut pixels = Vec::new();
    for y in 0..h {
        for x in 0..w {
            let r = 40 + x * 2;
            let g = 70 + y * 3;
            let b = 120 + (x + y);
            pixels.push((r << 16) | (g << 8) | b);
        }
    }
    Image {
        width: w,
        height: h,
        pixels,
    }
}

#[test]
fn snapshots_of_every_look_in_dark_and_light_on_one_and_two_monitors() {
    let Ok(fonts) = Fonts::load() else {
        return;
    };
    let out = std::env::var_os("NIRULOGIN_SNAPSHOTS").map(std::path::PathBuf::from);
    if let Some(dir) = &out {
        std::fs::create_dir_all(dir).unwrap();
    }
    let left = Rect {
        x: 0,
        y: 0,
        w: 1920,
        h: 1080,
    };
    let right = Rect {
        x: 1920,
        y: 0,
        w: 1280,
        h: 1024,
    };
    let wall = wallpaper();
    type Setup = (&'static str, u32, u32, Vec<(Rect, bool)>, bool);
    let setups: [Setup; 3] = [
        ("one", 1920, 1080, vec![], false),
        ("two", 3200, 1080, vec![(left, false), (right, true)], false),
        ("wallpaper", 1920, 1080, vec![], true),
    ];
    for style in Style::ALL {
        for (tname, theme) in [("dark", dark()), ("light", light())] {
            for (setup, w, h, monitors, with_wall) in &setups {
                let (frame, screen, u) = render(
                    &fonts,
                    &theme,
                    style,
                    *w,
                    *h,
                    monitors,
                    with_wall.then_some(&wall),
                );
                let name = format!("{}-{tname}-{setup}", style.name());
                assert_eq!(u.style, style, "{name}: no fallback");
                for m in &screen.monitors {
                    // classic shows only the background on the other monitors.
                    if style == Style::Classic && *m != screen.form {
                        continue;
                    }
                    let px = monitor_pixels(&frame, screen.width, m);
                    let min = if *m == screen.form { 12 } else { 3 };
                    assert!(distinct(&px) > min, "{name}: monitor {m:?} looks blank");
                }
                // The form monitor shows the typed password's dots in the
                // field: some pixel there differs from the field's edge.
                let form = screen.form;
                let l = u.layout(form.w, form.h);
                let row = (form.y as f32 + l.pass_y + l.field_h / 2.0) as usize;
                let x0 = (form.x as f32 + l.left) as usize;
                let line = &frame[row * screen.width as usize + x0
                    ..row * screen.width as usize + x0 + l.column_w as usize];
                assert!(distinct(line) > 2, "{name}: empty password field");
                if let Some(dir) = &out {
                    write_png(
                        &dir.join(format!("{name}.png")),
                        screen.width,
                        screen.height,
                        &frame,
                    );
                }
            }
        }
    }
}
