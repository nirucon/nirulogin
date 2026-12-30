# NIRU Login

Minimal X11 greeter for greetd that signs you in to NIRUWM.

**Status: alpha** · Part of the [NIRUX](https://github.com/nirucon/nirux) suite · [MIT License](LICENSE)

## About

NIRU Login (`nirulogin`) is a small X11 greeter for
[greetd](https://github.com/kennylevinsen/greetd). It has one job: sign in to
NIRUWM. greetd owns PAM, authentication and the session; NIRU Login owns the
window, clock, prompt and error messages.

It is the default login screen of a new NIRUX installation. It deliberately has
no session picker, user avatars, network access or autologin.

## Features

- The **NIRUX ascii** look by default, the same as the NIRUX screensaver and
  lock screen: the NIRUX banner is typed out in `#` characters above the
  clock and the form, with "A MINIMAL X11 DESKTOP" under it and a blinking
  block cursor. The form works from the first frame; the animation never
  touches input. Five more looks: `classic` (the plain title), `chrome`,
  `deck`, `studio` and `haxxrain-calm`, the lock screen's and screensaver's
  rain, logo and clock (see [Looks](#looks)). NIRUX (0.15.46 and later)
  sets `haxxrain-calm` by default.
- Username prefill: `NIRULOGIN_USER` if set, otherwise the last user who signed
  in successfully, otherwise the only human account (uid ≥ 1000 with a valid
  login shell), otherwise an empty, focused field.
- Password field with the active keyboard layout as placeholder
  (`Password · SE`) and a **Caps Lock is on** warning.
- Clickable keyboard layout indicator from a short curated list; the chosen
  layout is applied to the greeter and exported to the session.
- Full PAM conversation through greetd: extra secret or visible prompts (OTP,
  second factor, new password), PAM info and error messages, cancel with
  `Escape`.
- Failed attempts clear the password, keep the username and show the attempt
  count plus PAM's own message (for example a faillock "account is locked").
- **Power off** and **Restart** behind a confirmation dialog whose default
  button is **Cancel**.
- Covers every monitor with the background; the form is drawn on the RandR
  primary monitor (or the monitor under the pointer) and re-laid out when
  monitors change.
- **Never a black login screen because of a dark output.** An X server
  lights the screens it finds when it starts and leaves the rest alone, so a
  screen plugged in later, one back from a deep sleep, or every screen of a
  server that started headless stays `connected` without a picture. On start
  and on every RandR change the greeter lights each connected output that
  has no mode: its preferred mode (else the first mode the server can hold),
  upright, to the right of the lit screens (on top of the first one when the
  server does not allow so wide a screen). The first lit screen becomes
  primary when none is, and an area still held by an unplugged output is
  turned off once a real screen is lit. Screens that are already lit are
  never moved, so a layout from `xorg.conf.d` is kept. `--preview` never
  touches the screens. Each screen it lights is logged
  (`nirulogin: lit DisplayPort-5: ...`).
- Optional theme file with colours and a darkened PNG wallpaper; NIRUX writes
  it from the active suite theme.
- Passwords and responses are held in zeroizing buffers, and the serialized
  greetd message is wiped after it is written.

## Looks

Five looks, all in the colours of the active NIRUX theme, light or dark,
with or without a wallpaper. Every look has the same controls in the same
Tab order and the same keys: username, password with the layout
placeholder, the layout switch (F2 or Ctrl+Space), Power off and Restart
behind their confirmation, the Caps Lock warning and the failure messages.
Every look works without a mouse.

| Look | |
|---|---|
| `ascii` (default) | The NIRUX banner typed out in `#` characters, like the lock screen and the screensaver |
| `classic` | The plain NIRUX title of NIRULOGIN 0.2 |
| `chrome` | The NIRUX logo in shaded chrome letters with a bevel, an outline and a drop shadow, over raster bars in the theme colours, like the title screens of the NIRUX games. It appears with a short tape loader flicker and a left to right reveal (1.3 s), then stands still; every 20 s a glint sweeps across it. The tagline and the clock are in the NIRUX retro font |
| `deck` | A hi-fi front panel like NIRUX AUDIO and NIRUAMP: a brushed chassis with screws, the clock and the date on a recessed dot-matrix LCD (with READY, KBD and CAPS annunciators), the fields in recessed slots, a lamp button to sign in and lamp buttons for the layout, Power off and Restart |
| `studio` | Flat and modern like the NIRUX Studio REAPER theme: matte layers, 1 px lines, a large clock, a card with the form, the accent as a fill, line icons, and a bar along the bottom |
| `haxxrain-calm` | NIRUX haxxrain calm, the same picture as the lock screen and the screensaver (drawn by the same NIRUKIT code): binary rain in the theme's accent on black behind the chrome NIRUX logo, the clock under it, then the form. No time away. NIRUX's default look from 0.15.46 |

![chrome](docs/screenshots/chrome-dark.png)
![deck](docs/screenshots/deck-dark.png)
![studio](docs/screenshots/studio-dark.png)

In a light theme (Niru Carl Larsson), and `studio` over a wallpaper:

![chrome, light](docs/screenshots/chrome-light.png)
![deck, light](docs/screenshots/deck-light.png)
![studio, light](docs/screenshots/studio-light.png)
![studio over a wallpaper](docs/screenshots/studio-wallpaper.png)

`chrome` and `deck` take the theme's accent for the lower half of the
letters, the raster bars, the LCD and the lamps; a grey accent (Niru Noir)
becomes the NIRUX amber, as in NIRUX AUDIO. Text is lifted to at least
4.5:1 contrast against what it stands on (7:1 for the clock and the field
text), in every NIRU theme.

**Resources.** Each look paints its static parts (raster bars and logo,
chassis and LCD frame, card and bar) once per monitor layout; after that
only the clock and the caret are redrawn, twice a second, as in `ascii`.
Only `chrome` animates afterwards, and only its logo's rectangle: 25 frames
a second for the 1.3 s intro and 20 for the 0.9 s glint every 20 s. Idle
CPU under Xvfb at 1920x1080 over 30 s: ascii 1.0 %, classic 0.8 %, chrome
0.9 %, deck 1.3 %, studio 1.3 % of one core. `haxxrain-calm` keeps its
rain running at 15 frames a second but puts only the cells that changed
on the screen, never the form: 2.5 to 4.5 % of one core under Xvfb at
1920x1080 (other monitors are drawn once, still).

**Never blank.** A look that does not fit the form monitor (for example
`deck` needs 440 px of width) is replaced by `ascii` on that monitor. A
look that fails while painting is caught and replaced by `ascii` for the
rest of the run, and that frame already shows the form. An unknown style,
a missing or bad theme file, or a NIRULOGIN older than 0.4 reading
`chrome`, `deck`, `studio` or `haxxrain-calm` all show `ascii`. The new looks need no font
file beyond the one the greeter already needs: the retro font is compiled
in.

With NIRUX the look is chosen with `nirux login style NAME` or in
NIRUSETTINGS (Appearance, Login screen), and NIRUX writes it to
`/etc/nirulogin/theme.toml`.

## Requirements

- Linux with X11, x86_64 (Debian, Arch and Void glibc).
- `greetd`, `xinit`/`startx`, an Xorg server that the greeter user may start,
  `setxkbmap` and `xkeyboard-config`.
- Debian additionally needs `xserver-xorg-legacy` with an Xwrapper
  configuration (`allowed_users=anybody`, `needs_root_rights=yes`); NIRUX
  writes it and keeps the old file as `Xwrapper.config.before-nirulogin`.
- The greeter user: `_greetd` on Debian, `greeter` on Arch, `_greeter` on Void.

## Installation

### With NIRUX

NIRU Login is a core component. A new `nirux install` on a machine without a
display manager selects it by default; it can also be chosen explicitly:

```sh
./nirux install --display-manager nirulogin
```

NIRUX installs the greetd and Xorg packages, `/usr/local/bin/nirulogin`,
`/usr/local/bin/nirulogin-session`, the polkit rule, `/etc/nirulogin/layouts`
and an owned `/etc/greetd/config.toml`, and keeps the greeter theme in sync on
`nirux update`. It refuses to replace another active display manager unless you
disable that one first. See the NIRUX
[installation guide](https://github.com/nirucon/nirux/blob/main/docs/INSTALL.md).

### Standalone

Each release ships `nirulogin`, `install.sh`, `nirulogin-session`,
`nirulogin-power.rules`, `nirulogin-layouts` and `SHA256SUMS`. Put them in one
directory (or use a source checkout after `cargo build --release`) and run:

```sh
sudo ./install.sh            # install, but leave the current display manager active
sudo ./install.sh --enable   # also make greetd the display manager (systemd)
```

The installer copies the binary to `/usr/local/bin/nirulogin` (override with
`NIRULOGIN_PREFIX`), installs the polkit rule, creates `/var/lib/nirulogin`
(owned by the greeter user, mode 0700), installs `/etc/nirulogin/layouts` if
missing and writes `/etc/greetd/config.toml` (an existing foreign file is kept
as `config.toml.before-nirulogin`). `NIRULOGIN_GREETER_USER`,
`NIRULOGIN_CONFIG_DIR` and `NIRULOGIN_BIN` override the detected values.
`--enable` only switches the systemd `display-manager.service` link.

> Keep SDDM, LightDM or a TTY login available while you validate a new login
> release. A machine must always be able to log in.

## Usage

NIRU Login is started by greetd. The written greetd configuration is:

```toml
[terminal]
vt = 7

[general]
source_profile = false

[default_session]
command = "/usr/bin/startx /usr/local/bin/nirulogin -- :0 vt7"
user = "_greetd"
```

| Key | Action |
|---|---|
| `F1` | Show the keys (Esc, F1 or a click outside closes the help) |
| `Enter` | Sign in (the button shows "Signing in…" meanwhile), or answer an extra PAM prompt |
| `Tab` / `Shift+Tab` | Move between username, password, keyboard layout, Power off and Restart |
| `F2` or `Ctrl+Space` | Switch keyboard layout (never typed into a field) |
| `Enter` / `Space` on the layout indicator | Switch keyboard layout |
| `Escape` | Clear the password, or cancel an extra PAM prompt ("Sign-in cancelled") |
| Power dialog: `Tab` / arrows, `Enter`, `Escape` | Switch buttons, select, cancel |

Power actions use the login1 D-Bus API (falling back to `systemctl` and
`loginctl`), run off the UI thread with a 10 s deadline and show
"Powering off…" or "Restarting…".

The session is always NIRUWM: `nirulogin-session` applies the chosen layout
with `setxkbmap` and runs `~/.local/bin/niruwm-session` of the user who signed
in (the home directory comes from the user database, so homes outside `/home`
work).

Command line:

```sh
nirulogin --version
nirulogin --help
nirulogin --preview [--size WxH] [--style NAME]
```

`--preview` shows the login screen in an ordinary window (1280x800 by
default) as the current user, for example from NIRUSETTINGS or
`nirux login preview`. It never connects to greetd (even with
`GREETD_SOCK` set): signing in only shows "Preview mode: authentication is
disabled", Power off and Restart only say they are disabled, the layout
switch changes the label but never runs `setxkbmap`, and the window never
grabs the keyboard focus. `--style NAME` overrides the theme file's style
(an unknown name is `ascii`).

## Configuration

### Keyboard layouts

`/etc/nirulogin/layouts` holds one XKB layout code per line (commas and
whitespace also separate codes, `#` starts a comment); the first is the default.
NIRUX installs `se` followed by `us` and never overwrites an existing file. Only
layout codes are accepted; variants belong in the session's
`~/.config/niruwm/input.toml`.

Environment variables in the greetd command line:

- `NIRULOGIN_LAYOUTS=se,us` lists layouts before those from the file.
- `NIRULOGIN_LAYOUT=us` makes one layout the default (moved to the front).
- `NIRULOGIN_USER=name` prefills the username.
- `NIRULOGIN_SESSION=/path` starts another session command instead of
  `~/.local/bin/niruwm-session`.
- `NIRULOGIN_THEME=/path/to/theme.toml` selects another theme file (previews,
  tests).
- `NIRULOGIN_STYLE=NAME` overrides the theme file's `style` (`--style`
  overrides both).

### Theme

If `/etc/nirulogin/theme.toml` exists, its colours replace the built-in NIRUX
palette and an optional PNG wallpaper is scaled to cover each monitor and
darkened. Colours are `"#rrggbb"` or `"rrggbb"`. The file must be readable by the
greeter user; anything missing or malformed falls back to the defaults.

```toml
background = "#0f0f10"
surface    = "#161618"
foreground = "#e5e5e5"
muted      = "#a8a8a8"
border     = "#2a2a2d"
accent     = "#5a5a60"
error      = "#d77a7a"
wallpaper  = "/usr/share/nirulogin/wallpaper.png"   # optional, PNG only
dim        = 0.45                                   # optional, 0 black .. 1 unchanged
style      = "ascii"                                # optional: ascii (default), classic, chrome, deck, studio, haxxrain-calm
keyboard_idle_off_minutes = 5                       # optional: keyboard lighting dark after this (0 = never)
```

`focus` is read as `accent` when no `accent` line is given (the NIRU theme
files call it that). NIRUX 0.12.418 and newer write this file from the
active theme and `~/.config/nirux/login.toml` on every `nirux update`, on
`nirux login style NAME` and after a theme change.

#### Style

`style = "ascii"` (the default, also when the file is missing) shows the NIRUX
ascii banner like the NIRUX screensaver and lock screen:

- The banner is typed one `#` at a time (spaces are skipped), then after a short
  breath "A MINIMAL X11 DESKTOP" is typed under it. The whole typing takes about
  seven seconds, and a block cursor then blinks after the line.
- The character just typed glows in the `foreground` colour and settles into
  `accent`. When `accent` has a contrast below 4.5:1 against `background` (as
  the built-in grey accent does), the banner uses `foreground` instead.
- On a large banner (rows at least 24 px tall) a dark scanline runs through
  every third pixel row of the `#` characters only. There is no full-screen
  CRT or scanline overlay.
- Every monitor shows the banner, sized for that monitor and centred. On the
  form monitor it sits above the clock and the form. With a wallpaper the
  banner is drawn over the darkened wallpaper (`dim`).
- Only what changes is redrawn: one character while typing and the cursor's
  cell when it blinks.

`style = "classic"` restores the look of NIRULOGIN 0.2: the clock, a "NIRUX"
title and the tagline above the form, with no animation. The banner uses a
monospace font (Nirufont Mono, else DejaVu Sans Mono or Liberation Mono) and
falls back to the regular font when none is installed.

### Keyboard lighting

With NIRUX, the lighting of a QMK/VIA keyboard (Keychron and others) goes
dark at the login screen after `keyboard_idle_off_minutes` without a key
press or mouse movement (5 when the theme file does not say; 0 = never),
and at once while the display is off. The first key press or mouse
movement lights it again, with the brightness it had. NIRUX writes the
value from `idle_off_minutes` in `~/.config/nirux/keyboard.toml` (0 when
its keyboard lighting is disabled).

The greeter does none of this itself: it starts NIRUX's helper,
`/usr/local/libexec/nirux-core keyboard greeter [--minutes N]`, when that
file exists, and stops it (SIGTERM) when it exits, so every keyboard is lit
again before the session starts. The helper is a process of its own and
reads the input from the X server itself, so a keyboard that hangs or goes
away can never stop the login screen. It also ends when the greeter dies or
the X display closes, and it only changes the brightness in the keyboard's
RAM, never its saved settings. A `--preview` never starts it.
`NIRULOGIN_KEYBOARD_HELPER` names another program (tests), and an empty
value or `off` turns it off. Without NIRUX nothing happens.

### Fonts and icons

The greeter runs before anyone logs in, so it only sees fonts installed for
every account, and it never starts `fc-match` or another program to find
them. It looks for Nirufont by file name in `/usr/local/share/fonts/nirufont`
(where NIRUX installs it when NIRULOGIN is the display manager),
`/usr/share/fonts/nirufont`, `/usr/share/fonts/truetype/nirufont` and
`/usr/share/fonts/TTF` (each also with a `ttf/` folder); `NIRULOGIN_FONT_DIR`
names a folder to look in first. With Nirufont the text is Nirufont Sans
(SemiBold for bold), the `ascii` banner Nirufont Mono, and the user, lock,
keyboard, power and restart icons and the Caps Lock warning use Nirufont
icons. Each font that is missing falls back to DejaVu or Liberation, and the
greeter's own line icons are drawn instead.

### Power actions and polkit

`nirulogin-power.rules` (installed as
`/etc/polkit-1/rules.d/49-nirulogin-power.rules`) lets the local, active greeter
user use `org.freedesktop.login1.power-off` and `org.freedesktop.login1.reboot`
without a password. The `*-multiple-sessions` actions are **not** granted: they
require administrator authentication, and the greeter has no authentication
agent. When other users are logged in (for example over SSH) the greeter shows
"Other users are logged in. Power off from a session instead."

## Files and paths

| Path | Purpose |
|---|---|
| `/usr/local/bin/nirulogin` | The greeter |
| `/usr/local/bin/nirulogin-session` | Session wrapper: layout, then `~/.local/bin/niruwm-session` |
| `/etc/greetd/config.toml` | greetd configuration (marked `# NIRULOGIN owner:`) |
| `/etc/nirulogin/layouts` | Keyboard layouts offered at login |
| `/etc/nirulogin/theme.toml` | Optional theme, written by NIRUX |
| `/usr/local/libexec/nirux-core` | NIRUX's keyboard lighting helper, installed by NIRUX (optional) |
| `/var/lib/nirulogin/last-user` | Last user who signed in successfully (written only after greetd `Success`) |
| `/etc/polkit-1/rules.d/49-nirulogin-power.rules` | Power off / restart for the greeter user |
| `/etc/X11/Xwrapper.config` | Debian: lets the greeter user start Xorg (NIRUX-managed) |

## Troubleshooting

- **Black screen or greetd restarting:** check that the greeter user may start
  Xorg (Debian: `xserver-xorg-legacy` and the Xwrapper configuration) and read
  `journalctl -u greetd`. Switch to a TTY and re-enable the previous display
  manager if needed.
- **A screen stays black at the login screen:** a connected screen without
  a picture is lit by the greeter (see Features). If it stays black, check
  `xrandr` as the greeter user (`connected` with modes?) and the greeter's
  log for a `lit` line; a screen that reports no modes (no EDID yet) is lit
  as soon as the server sees its modes.
- **Power off says other users are logged in:** expected while another session
  (for example SSH) is open; power off from a session instead.
- **Wrong default layout:** edit `/etc/nirulogin/layouts`; the first line wins.
- **Test without switching the display manager:** run
  `nirulogin --preview` in a normal X session, or point it at a fake greetd
  socket with `GREETD_SOCK=/tmp/fake.sock ./target/release/nirulogin`.

## Uninstall

With NIRUX, `nirux uninstall` removes NIRU Login, the owned greetd configuration
and the polkit rules, and restores the previously recorded display manager.

A standalone installation is removed by hand: re-enable your previous display
manager, then delete `/usr/local/bin/nirulogin`,
`/usr/local/bin/nirulogin-session`,
`/etc/polkit-1/rules.d/49-nirulogin-power.rules`, `/var/lib/nirulogin` and
`/etc/nirulogin`, and restore `/etc/greetd/config.toml.before-nirulogin` if it
exists.

## Building from source

```sh
cargo build --release
cargo test
```

The release profile is LTO and stripped; the binary depends only on the system
X11 and font libraries. The minimum Rust version is 1.85 (Debian 13). `cargo test`
includes a fake greetd server on a temporary socket that covers success, an auth
error, extra secret/visible prompts, info/error messages, `Escape` cancel
(`CancelSession`), an oversized message and the `StartSession` command and
environment. The look tests check every look's geometry on nine monitor
sizes, the contrast of its colours in all ten NIRU themes (with and without
a wallpaper), the fallbacks to `ascii`, the preview's limits, and render
all five looks in a dark and a light theme on one monitor, on two monitors
of different sizes and over a wallpaper
(`NIRULOGIN_SNAPSHOTS=DIR cargo test snapshots` writes the images).

`tests/xvfb.sh BIN XSHOT OUTDIR` drives every look with the keyboard only
under Xvfb against a fake greetd (`tests/fake-greetd.py`): a wrong
password, F2, both power dialogs cancelled, Caps Lock, Tab round to the
password and a sign-in that must end the greeter after greetd's Success;
it measures the idle CPU and checks that `--preview` never connects to
greetd. `XSHOT` is `cargo build --example xshot`.

`tests/screens.sh BIN RANDR XSHOT OUTDIR` checks the dark-screen rule on a
private Xorg with the dummy driver (Xvfb ignores a CRTC being turned off),
run as the calling user without input devices or a VT: a `--preview` leaves
a dark screen dark, the greeter lights a screen that is dark when it starts
(and sizes the root for it), and lights it again when it goes dark while the
greeter runs. `RANDR` is `cargo build --example randr`; the script skips
when `xserver-xorg-video-dummy` is not installed. The planning rules
(several screens, ghosts, CRTC and size limits, primary) are unit tests in
`src/outputs.rs`.

CI runs `cargo fmt --check`, clippy with `-D warnings`, the tests,
`tests/xvfb.sh`, `tests/screens.sh` and an MSRV build.

## Status, disclaimer and how it's made

**Status: alpha.** It logs me in every day, but a login screen is the one place
where a bug locks you out, so keep a fallback display manager or a TTY login.

NIRUX and every niru* project are made by me, Nicklas Rudolfsson
([@nirucon](https://github.com/nirucon)), for me. They are tailored to my own
needs, preferences and workflows, on my own machines. If they fit yours too,
that's a nice bonus.

- **Free and open source.** Anyone is free to use, study, change and share
  it under the [MIT License](LICENSE).
- **No guarantees.** There is no warranty of any kind. Use it at your own
  risk, read what you install and keep backups of anything that matters.
- **How it's made.** Some of these projects I built from scratch by hand. In
  more recent releases I have used Claude, Anthropic's AI, to do much of the
  heavy lifting under my direction: I decide what to build and how it should
  behave, and I test it on my own machines. It saves me a lot of time, and
  the result is quite OK.
- **Alpha, beta, dev, and maybe forever.** Most things here are alpha, beta
  or dev, and may stay that way. Maybe one day there will be a real stable
  release, but given how fast development moves, and how I am as a person,
  maybe never :)

| Label | Meaning |
|---|---|
| dev | Under active construction; may not build, install or work yet. |
| alpha | Works on my machines, but incomplete or rough; expect breaking changes. |
| beta | In daily use on my machines and mostly complete; rough edges remain. |

## License

MIT License, see [LICENSE](LICENSE). Copyright (c) 2026 Nicklas Rudolfsson.
