# Changelog

## 0.9.0 (2026-12-30)

### Added

- **The keyboard lighting goes dark at the login screen.** With NIRUX, the
  greeter starts `/usr/local/libexec/nirux-core keyboard greeter`, which
  darkens every QMK/VIA keyboard (Keychron and others) after
  `keyboard_idle_off_minutes` without input (a new key in
  `/etc/nirulogin/theme.toml`, 0 = never; 5 when it is missing) and at once
  while the display is off, and lights it again on the first key press or
  mouse movement. The greeter stops it with SIGTERM when it exits, so the
  keyboards are lit again for the session; a preview never starts it; it is
  a process of its own, so a keyboard can never stop the login screen.
  Without the helper nothing happens. `NIRULOGIN_KEYBOARD_HELPER` names
  another program or (`off`) turns it off. Unit tests for the theme key and
  the helper's start and stop; `tests/xvfb.sh` checks it with a stand-in
  helper in every look.

## 0.8.1 (2026-12-29)

### Fixed

- **No black login screen when a screen has no picture.** The greeter now
  lights every connected output that has no mode, on start and on every
  RandR change: its preferred mode, upright, to the right of the lit
  screens, with the first lit screen made primary when none is; an area
  still held by an unplugged output is turned off once a real screen is
  lit. Before, a server that started headless or a screen plugged
  in or back from a deep sleep stayed `connected` but disabled until
  `xrandr` was run by hand. Lit screens are never moved, so an
  `xorg.conf.d` layout is kept, and `--preview` never touches the screens.
  Unit tests for the planning rules; `tests/screens.sh` checks it on a
  private Xorg with the dummy driver (new `randr` example helper).

## 0.8.0 (2026-12-19)

### Added

- **The `haxxrain-calm` look** (`style = "haxxrain-calm"`): NIRUX
  haxxrain calm as on the lock screen and the screensaver, drawn by the
  same code (NIRUKIT 0.16.0, `retro::haxxrain`, feature `haxxrain`):
  binary rain in the theme's accent on black behind the chrome NIRUX
  logo, the clock under it, then the form. Same controls, keys and Tab
  order as every look (username, password with the layout placeholder,
  layout switch, Power off and Restart behind their confirmation); no
  time away. The rain never enters the form and the bottom controls, and
  only the cells that changed are presented, 15 frames a second; other
  monitors show the rain and the logo still. Safety net as for the other
  looks: a monitor it does not fit, or a panic while painting, gives
  `ascii`. The greeter's own default stays `ascii`; NIRUX 0.15.46 writes
  `haxxrain-calm` as its default.

### Fixed

- `chrome`: the logo's glint no longer draws over the key help (F1).

## 0.7.0 (2026-12-12)

Nirufont is the greeter's font, with the old fonts as fallback. Built on
NIRUKIT 0.11.0.

- **Nirufont.** The text is Nirufont Sans (Regular, SemiBold for the bold
  text) and the `ascii` banner Nirufont Mono when Nirufont is installed for
  every account: `/usr/local/share/fonts/nirufont` (where NIRUX installs it
  when NIRULOGIN is the display manager), `/usr/share/fonts/nirufont`,
  `/usr/share/fonts/truetype/nirufont` or `/usr/share/fonts/TTF`, each also
  with a `ttf/` folder. The greeter still never starts `fc-match` or any
  other program: the files are looked up by name, and each font that is not
  there falls back to DejaVu or Liberation as before.
  `NIRULOGIN_FONT_DIR` names another folder to look in first (tests,
  previews).
- **Icons.** With Nirufont the user, lock, keyboard, power and restart icons
  are Nirufont's (`user`, `lock`, `keyboard`, `power`, `reboot`) and "Caps
  Lock is on" leads with the solid `caps-lock` icon; without it the
  greeter's own line icons are drawn as before.

## 0.6.0 (2026-12-07)

Needs NIRUKIT 0.6.0.

- **F1 shows the keys.** A help overlay over the sign-in form, drawn by
  NIRUKIT from the greeter's own key table (`src/keymap.rs`) in the
  greeter's colours. While it is up it takes every key (nothing is typed,
  cleared or started underneath); `Esc`, `F1`, `?`, `q` or a click outside
  closes it.
- Of the suite's other standard keys none applies here, on purpose:
  every typed character belongs to the username or the password, so `?`
  and `/` keep typing, `Esc` keeps clearing the password (or cancelling an
  extra PAM question), and `Ctrl+Q` and `Ctrl+W` do nothing: the greeter
  cannot be quit or closed. Every existing key works as before.
  Authentication, greetd, the session start and the keyboard focus are
  unchanged.
- **HiDPI.** The looks that size themselves from the screen height grow
  with the suite's scale (`nirukit::look`): `NIRU_UI_SCALE` (0.75 to 2.5),
  else `ui_scale` in `~/.config/niruwm/appearance.toml`, else `Xft.dpi` /
  96. A greeter's X server normally sets none of them, and at scale 1
  nothing changes.
- The power timeout error reads the suite's way ("Could not power off: no
  answer within 10 s"; the text is the same).
- `tests/xvfb.sh`: the help in every look (a screenshot), keys taken while
  it is up, `?` typed into the password; `NIRULOGIN_DISPLAY_BASE` picks the
  Xvfb displays.

## 0.5.0 (2026-12-07)

- **Built on NIRUKIT's theme and text layers.** The colour syntax and NIRU
  Noir's five base colours (the built-in palette) are `nirukit::theme`'s;
  the three fonts are `nirukit::text`'s: memory-mapped instead of read
  whole, each glyph mask rasterised once (per size and sixteenth of a
  pixel each way) instead of at every redraw. The greeter still loads only
  the DejaVu or Liberation files it always did: no `fc-match`, no symbol
  fallback, no other program started. Authentication, greetd, the session
  start, input and windowing are untouched (`src/main.rs`, `greetd.rs`,
  `users.rs`, `power.rs`, `display.rs` and the looks are byte-identical to
  0.4.0).
- Same look. The 30 snapshots of the unit test (five looks, dark and
  light, one monitor, two monitors, a wallpaper) differ from 0.4.0 by at
  most 11 of 255 in a channel (text placed to a sixteenth of a pixel
  instead of exactly), no pixel over the golden tolerance. The 60 golden
  images in a private Xvfb against the fake greetd (every look, three
  themes; start, wrong password, power-off question, Caps Lock, each
  start at 12:00 by its time zone): 53 with no pixel over the tolerance,
  7 with 18 to 84 (under 0.005 %), all of them the blinking text caret or
  block cursor caught in another phase, as between two runs of 0.4.0.
- First frame in a private Xvfb, 20 to 30 interleaved runs (median):
  ascii 44.1 to 42.3 ms, studio 46.0 to 45.3 ms, deck 154.5 to 153.9 ms.
  Idle CPU unchanged (the Xvfb flow's 10 s idle: 0.5 to 1.1 % before and
  after). Memory after settling about 1 MB less (ascii 34.7 to 33.3 MB,
  studio 41.8 to 40.7 MB): the fonts are no longer copied to the heap.
  Binary 2.25 MB, +23 KB (+1.0 %).
- NIRUKIT is used without its TOML parser (`default-features = false`):
  the greeter keeps reading its flat `/etc/nirulogin/theme.toml` itself.
