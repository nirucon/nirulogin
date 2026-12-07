# Changelog

## Unreleased (p5-kit2): 0.6.0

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
