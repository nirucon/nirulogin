//! Light every connected screen that has no picture.
//!
//! An X server lights the screens it finds when it starts and leaves the
//! rest alone: a screen plugged in later, one that comes back from a deep
//! sleep, or a server that started while nothing was connected stays
//! `connected` without a mode, and the login screen is black. Before the
//! user's session (and its display profiles) takes over, the greeter is the
//! only program on the display, so it does what a desktop does: on start and
//! on every RandR change, each connected output without a CRTC gets its
//! preferred mode, upright, to the right of the lit screens; the first lit
//! screen becomes primary when none is; an area still held by an unplugged
//! output (a "ghost") is turned off once a real screen is lit.
//!
//! The decision is [`plan`], a pure function of the RandR state; [`apply`]
//! only sends what it decided. Screens that are already lit are never
//! moved, so a layout the server chose (or `xorg.conf`) is kept.

use x11rb::connection::Connection;
use x11rb::protocol::randr::{self, ConnectionExt as _};
use x11rb::protocol::xproto::Window;

/// One RandR output, as the plan needs it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Output {
    pub id: u32,
    pub name: String,
    pub connected: bool,
    /// The CRTC driving it, 0 for none.
    pub crtc: u32,
    /// CRTCs that can drive it.
    pub crtcs: Vec<u32>,
    /// Its modes, preferred ones first (RandR's order).
    pub modes: Vec<u32>,
}

/// One RandR CRTC.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Crtc {
    pub id: u32,
    pub x: i32,
    pub y: i32,
    pub width: u32,
    pub height: u32,
    /// 0 when the CRTC is off.
    pub mode: u32,
    pub outputs: Vec<u32>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ModeSize {
    pub id: u32,
    pub width: u32,
    pub height: u32,
}

/// Everything [`plan`] looks at.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct State {
    pub outputs: Vec<Output>,
    pub crtcs: Vec<Crtc>,
    pub modes: Vec<ModeSize>,
    /// The current root size.
    pub width: u32,
    pub height: u32,
    /// The largest root the server allows.
    pub max_width: u32,
    pub max_height: u32,
    /// The primary output, 0 for none.
    pub primary: u32,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Light {
    pub crtc: u32,
    pub output: u32,
    pub mode: u32,
    pub x: i32,
    pub y: i32,
}

/// What [`apply`] sends, in this order.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Plan {
    /// CRTCs that only drive unplugged outputs: turned off.
    pub off: Vec<u32>,
    /// The new root size, when the screens need a larger one.
    pub size: Option<(u32, u32)>,
    pub light: Vec<Light>,
    pub primary: Option<u32>,
}

impl Plan {
    pub fn is_empty(&self) -> bool {
        self.off.is_empty()
            && self.size.is_none()
            && self.light.is_empty()
            && self.primary.is_none()
    }
}

/// Decide which screens to light. Pure; see the module comment for the rules.
pub fn plan(state: &State) -> Plan {
    let connected = |id: u32| {
        state
            .outputs
            .iter()
            .any(|output| output.id == id && output.connected)
    };
    let size = |id: u32| state.modes.iter().find(|mode| mode.id == id).copied();
    let lit: Vec<&Crtc> = state
        .crtcs
        .iter()
        .filter(|crtc| crtc.mode != 0 && !crtc.outputs.is_empty())
        .collect();
    // A CRTC whose outputs are all unplugged shows nobody anything.
    let ghosts: Vec<u32> = lit
        .iter()
        .filter(|crtc| !crtc.outputs.iter().any(|id| connected(*id)))
        .map(|crtc| crtc.id)
        .collect();
    let mut extents: Vec<(i32, i32, u32, u32)> = lit
        .iter()
        .filter(|crtc| !ghosts.contains(&crtc.id))
        .map(|crtc| (crtc.x, crtc.y, crtc.width, crtc.height))
        .collect();
    let busy = |crtc: u32, light: &[Light]| {
        light.iter().any(|l| l.crtc == crtc)
            || state.crtcs.iter().any(|c| {
                c.id == crtc && !ghosts.contains(&c.id) && (c.mode != 0 || !c.outputs.is_empty())
            })
    };
    let mut dark: Vec<&Output> = state
        .outputs
        .iter()
        .filter(|output| output.connected && output.crtc == 0 && !output.modes.is_empty())
        .collect();
    dark.sort_by(|a, b| a.name.cmp(&b.name));
    let mut light: Vec<Light> = Vec::new();
    for output in dark {
        let Some(crtc) = output.crtcs.iter().copied().find(|c| !busy(*c, &light)) else {
            continue;
        };
        // The preferred mode, else the first one the server can hold.
        let Some(mode) = output
            .modes
            .iter()
            .filter_map(|id| size(*id))
            .find(|mode| mode.width <= state.max_width && mode.height <= state.max_height)
        else {
            continue;
        };
        let right = extents
            .iter()
            .map(|(x, _, w, _)| x + *w as i32)
            .max()
            .unwrap_or(0);
        // Side by side when the server allows so wide a root, else on top
        // of the first screen: a copy is better than black.
        let x = if (right as u32).saturating_add(mode.width) <= state.max_width {
            right
        } else {
            0
        };
        extents.push((x, 0, mode.width, mode.height));
        light.push(Light {
            crtc,
            output: output.id,
            mode: mode.id,
            x,
            y: 0,
        });
    }
    let lit_after = extents.len();
    // Ghosts go only when a real screen shows something.
    let off = if lit_after > 0 {
        ghosts.clone()
    } else {
        Vec::new()
    };
    let need_w = extents
        .iter()
        .map(|(x, _, w, _)| (*x).max(0) as u32 + w)
        .max()
        .unwrap_or(0);
    let need_h = extents
        .iter()
        .map(|(_, y, _, h)| (*y).max(0) as u32 + h)
        .max()
        .unwrap_or(0);
    let size = (need_w > state.width || need_h > state.height)
        .then(|| (need_w.max(state.width), need_h.max(state.height)));
    // Primary: kept while its screen is lit and plugged in, else the
    // leftmost lit screen.
    let primary_lit = state.primary != 0
        && connected(state.primary)
        && (light.iter().any(|l| l.output == state.primary)
            || lit
                .iter()
                .any(|crtc| !ghosts.contains(&crtc.id) && crtc.outputs.contains(&state.primary)));
    let primary = if primary_lit {
        None
    } else {
        let mut candidates: Vec<(i32, i32, u32)> = lit
            .iter()
            .filter(|crtc| !ghosts.contains(&crtc.id))
            .flat_map(|crtc| {
                crtc.outputs
                    .iter()
                    .filter(|id| connected(**id))
                    .map(|id| (crtc.x, crtc.y, *id))
                    .collect::<Vec<_>>()
            })
            .chain(light.iter().map(|l| (l.x, l.y, l.output)))
            .collect();
        candidates.sort();
        candidates.first().map(|(_, _, id)| *id)
    };
    Plan {
        off,
        size,
        light,
        primary,
    }
}

/// Read the RandR state. `probe` asks the server to look at the
/// connectors again (what `xrandr` does); without it the server's last
/// knowledge is used.
pub fn read<C: Connection>(conn: &C, root: Window, probe: bool) -> Option<State> {
    let (crtc_ids, output_ids, mode_infos, config_timestamp) = if probe {
        let r = conn.randr_get_screen_resources(root).ok()?.reply().ok()?;
        (r.crtcs, r.outputs, r.modes, r.config_timestamp)
    } else {
        let r = conn
            .randr_get_screen_resources_current(root)
            .ok()?
            .reply()
            .ok()?;
        (r.crtcs, r.outputs, r.modes, r.config_timestamp)
    };
    let range = conn.randr_get_screen_size_range(root).ok()?.reply().ok()?;
    let geometry = x11rb::protocol::xproto::ConnectionExt::get_geometry(conn, root)
        .ok()?
        .reply()
        .ok()?;
    let primary = conn
        .randr_get_output_primary(root)
        .ok()
        .and_then(|c| c.reply().ok())
        .map(|r| r.output)
        .unwrap_or(0);
    let mut outputs = Vec::new();
    for id in output_ids {
        let Ok(Ok(info)) = conn
            .randr_get_output_info(id, config_timestamp)
            .map(|c| c.reply())
        else {
            continue;
        };
        outputs.push(Output {
            id,
            name: String::from_utf8_lossy(&info.name).into_owned(),
            connected: info.connection == randr::Connection::CONNECTED,
            crtc: info.crtc,
            crtcs: info.crtcs,
            modes: info.modes,
        });
    }
    let mut crtcs = Vec::new();
    for id in crtc_ids {
        let Ok(Ok(info)) = conn
            .randr_get_crtc_info(id, config_timestamp)
            .map(|c| c.reply())
        else {
            continue;
        };
        crtcs.push(Crtc {
            id,
            x: i32::from(info.x),
            y: i32::from(info.y),
            width: u32::from(info.width),
            height: u32::from(info.height),
            mode: info.mode,
            outputs: info.outputs,
        });
    }
    Some(State {
        outputs,
        crtcs,
        modes: mode_infos
            .iter()
            .map(|m| ModeSize {
                id: m.id,
                width: u32::from(m.width),
                height: u32::from(m.height),
            })
            .collect(),
        width: u32::from(geometry.width),
        height: u32::from(geometry.height),
        max_width: u32::from(range.max_width),
        max_height: u32::from(range.max_height),
        primary,
    })
}

/// Send a plan. Returns the names of the outputs that were lit.
pub fn apply<C: Connection>(conn: &C, root: Window, state: &State, plan: &Plan) -> Vec<String> {
    let Ok(Ok(resources)) = conn
        .randr_get_screen_resources_current(root)
        .map(|c| c.reply())
    else {
        return Vec::new();
    };
    let ts = resources.config_timestamp;
    for crtc in &plan.off {
        if let Ok(cookie) = conn.randr_set_crtc_config(
            *crtc,
            x11rb::CURRENT_TIME,
            ts,
            0,
            0,
            0,
            randr::Rotation::ROTATE0,
            &[],
        ) {
            let _ = cookie.reply();
        }
    }
    if let Some((width, height)) = plan.size {
        // Millimetres at 96 dpi: the server only reports them.
        let mm = |px: u32| (f64::from(px) * 25.4 / 96.0).round() as u32;
        if let Ok(cookie) = conn.randr_set_screen_size(
            root,
            width.min(u32::from(u16::MAX)) as u16,
            height.min(u32::from(u16::MAX)) as u16,
            mm(width),
            mm(height),
        ) {
            let _ = cookie.check();
        }
    }
    let mut lit = Vec::new();
    for light in &plan.light {
        let ok = conn
            .randr_set_crtc_config(
                light.crtc,
                x11rb::CURRENT_TIME,
                ts,
                light.x.clamp(0, i32::from(i16::MAX)) as i16,
                light.y.clamp(0, i32::from(i16::MAX)) as i16,
                light.mode,
                randr::Rotation::ROTATE0,
                &[light.output],
            )
            .ok()
            .and_then(|c| c.reply().ok())
            .is_some_and(|r| r.status == randr::SetConfig::SUCCESS);
        if ok {
            if let Some(output) = state.outputs.iter().find(|o| o.id == light.output) {
                lit.push(output.name.clone());
            }
        }
    }
    if let Some(primary) = plan.primary {
        if let Ok(cookie) = conn.randr_set_output_primary(root, primary) {
            let _ = cookie.check();
        }
    }
    let _ = conn.flush();
    lit
}

/// Read, plan and apply once. Returns the outputs that were lit.
pub fn light_dark_screens<C: Connection>(conn: &C, root: Window, probe: bool) -> Vec<String> {
    let Some(state) = read(conn, root, probe) else {
        return Vec::new();
    };
    let plan = plan(&state);
    if plan.is_empty() {
        return Vec::new();
    }
    apply(conn, root, &state, &plan)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn output(id: u32, name: &str, connected: bool, crtc: u32, modes: &[u32]) -> Output {
        Output {
            id,
            name: name.into(),
            connected,
            crtc,
            crtcs: vec![100, 101, 102],
            modes: modes.to_vec(),
        }
    }

    fn crtc(id: u32, x: i32, w: u32, h: u32, mode: u32, outputs: &[u32]) -> Crtc {
        Crtc {
            id,
            x,
            y: 0,
            width: w,
            height: h,
            mode,
            outputs: outputs.to_vec(),
        }
    }

    fn modes() -> Vec<ModeSize> {
        vec![
            ModeSize {
                id: 1,
                width: 3440,
                height: 1440,
            },
            ModeSize {
                id: 2,
                width: 1920,
                height: 1080,
            },
            ModeSize {
                id: 3,
                width: 1024,
                height: 768,
            },
        ]
    }

    fn state(outputs: Vec<Output>, crtcs: Vec<Crtc>, width: u32, height: u32) -> State {
        State {
            outputs,
            crtcs,
            modes: modes(),
            width,
            height,
            max_width: 16384,
            max_height: 16384,
            primary: 0,
        }
    }

    #[test]
    fn a_server_started_without_screens_lights_the_one_plugged_in_later() {
        // othala: the greeter's X started headless; the Dell came later and
        // was `connected` with no mode.
        let s = state(
            vec![output(10, "DisplayPort-5", true, 0, &[1, 2])],
            vec![crtc(100, 0, 0, 0, 0, &[]), crtc(101, 0, 0, 0, 0, &[])],
            1024,
            768,
        );
        let p = plan(&s);
        assert_eq!(
            p.light,
            vec![Light {
                crtc: 100,
                output: 10,
                mode: 1,
                x: 0,
                y: 0
            }]
        );
        assert_eq!(p.size, Some((3440, 1440)));
        assert_eq!(p.primary, Some(10));
        assert!(p.off.is_empty());
    }

    #[test]
    fn lit_screens_stay_and_a_new_one_goes_to_the_right() {
        let mut s = state(
            vec![
                output(10, "eDP-1", true, 100, &[2]),
                output(11, "DP-3", true, 0, &[1, 2]),
            ],
            vec![
                crtc(100, 0, 1920, 1080, 2, &[10]),
                crtc(101, 0, 0, 0, 0, &[]),
            ],
            1920,
            1080,
        );
        s.primary = 10;
        let p = plan(&s);
        assert_eq!(p.light.len(), 1);
        assert_eq!(
            (p.light[0].crtc, p.light[0].x, p.light[0].mode),
            (101, 1920, 1)
        );
        assert_eq!(p.size, Some((1920 + 3440, 1440)));
        assert_eq!(p.primary, None, "the lit primary is kept");
    }

    #[test]
    fn nothing_to_do_when_every_connected_screen_is_lit() {
        let mut s = state(
            vec![
                output(10, "DisplayPort-5", true, 100, &[1]),
                output(11, "HDMI-A-0", false, 0, &[]),
            ],
            vec![
                crtc(100, 0, 3440, 1440, 1, &[10]),
                crtc(101, 0, 0, 0, 0, &[]),
            ],
            3440,
            1440,
        );
        s.primary = 10;
        assert!(plan(&s).is_empty());
    }

    #[test]
    fn a_ghost_area_is_turned_off_once_a_real_screen_is_lit_and_its_crtc_reused() {
        // The monitor slept and came back on another connector: the old
        // output still holds its CRTC, the new one is dark.
        let s = state(
            vec![
                output(10, "DP-1", false, 100, &[]),
                Output {
                    crtcs: vec![100],
                    ..output(11, "DP-3", true, 0, &[1])
                },
            ],
            vec![crtc(100, 0, 3440, 1440, 1, &[10])],
            3440,
            1440,
        );
        let p = plan(&s);
        assert_eq!(p.off, vec![100]);
        assert_eq!(
            p.light,
            vec![Light {
                crtc: 100,
                output: 11,
                mode: 1,
                x: 0,
                y: 0
            }]
        );
        assert_eq!(p.size, None);
        assert_eq!(p.primary, Some(11));
    }

    #[test]
    fn a_ghost_stays_while_nothing_else_can_be_lit() {
        let s = state(
            vec![output(10, "DP-1", false, 100, &[])],
            vec![crtc(100, 0, 1920, 1080, 2, &[10])],
            1920,
            1080,
        );
        assert!(plan(&s).off.is_empty());
    }

    #[test]
    fn a_screen_without_a_free_crtc_or_modes_is_left_alone() {
        let s = state(
            vec![
                Output {
                    crtcs: vec![100],
                    ..output(10, "DP-1", true, 100, &[2])
                },
                Output {
                    crtcs: vec![100],
                    ..output(11, "DP-2", true, 0, &[2])
                },
                output(12, "DP-3", true, 0, &[]),
            ],
            vec![crtc(100, 0, 1920, 1080, 2, &[10])],
            1920,
            1080,
        );
        let p = plan(&s);
        assert!(p.light.is_empty());
        assert_eq!(
            p.primary,
            Some(10),
            "a lit screen becomes primary when none is"
        );
    }

    #[test]
    fn too_wide_for_the_server_means_on_top_of_the_first_screen() {
        let mut s = state(
            vec![
                output(10, "DP-1", true, 100, &[1]),
                output(11, "DP-2", true, 0, &[1]),
            ],
            vec![
                crtc(100, 0, 3440, 1440, 1, &[10]),
                crtc(101, 0, 0, 0, 0, &[]),
            ],
            3440,
            1440,
        );
        s.max_width = 4096;
        s.primary = 10;
        let p = plan(&s);
        assert_eq!(p.light[0].x, 0);
        assert_eq!(p.size, None);
        // A mode larger than the server allows is skipped for a smaller one.
        let mut s = state(
            vec![output(11, "DP-2", true, 0, &[1, 2])],
            vec![crtc(101, 0, 0, 0, 0, &[])],
            1024,
            768,
        );
        s.max_width = 2048;
        assert_eq!(plan(&s).light[0].mode, 2);
    }

    #[test]
    fn several_dark_screens_go_side_by_side_in_name_order() {
        let s = state(
            vec![
                output(11, "DP-2", true, 0, &[2]),
                output(10, "DP-1", true, 0, &[1]),
            ],
            vec![crtc(100, 0, 0, 0, 0, &[]), crtc(101, 0, 0, 0, 0, &[])],
            1024,
            768,
        );
        let p = plan(&s);
        let placed: Vec<(u32, i32)> = p.light.iter().map(|l| (l.output, l.x)).collect();
        assert_eq!(placed, vec![(10, 0), (11, 3440)]);
        assert_eq!(p.size, Some((3440 + 1920, 1440)));
        assert_eq!(p.primary, Some(10));
    }
}
