//! Test helper for tests/screens.sh: `randr off` turns every CRTC off (what a
//! server that started without screens, or a screen back from a deep sleep,
//! looks like); `randr state` prints `NAME connected|disconnected lit|dark`
//! per output, `primary NAME` and `root WIDTHxHEIGHT`. Uses $DISPLAY.

use x11rb::connection::Connection;
use x11rb::protocol::randr::{self, ConnectionExt};

fn main() {
    let cmd = std::env::args().nth(1).expect("usage: randr off|state");
    let (conn, screen) = x11rb::connect(None).expect("cannot open the display");
    let root = conn.setup().roots[screen].root;
    let res = conn
        .randr_get_screen_resources_current(root)
        .expect("resources")
        .reply()
        .expect("resources reply");
    match cmd.as_str() {
        "off" => {
            for crtc in &res.crtcs {
                let status = conn
                    .randr_set_crtc_config(
                        *crtc,
                        x11rb::CURRENT_TIME,
                        res.config_timestamp,
                        0,
                        0,
                        0,
                        randr::Rotation::ROTATE0,
                        &[],
                    )
                    .expect("set_crtc_config")
                    .reply()
                    .expect("set_crtc_config reply")
                    .status;
                assert_eq!(status, randr::SetConfig::SUCCESS, "crtc {crtc}");
            }
            conn.flush().expect("flush");
        }
        "state" => {
            let geometry = x11rb::protocol::xproto::ConnectionExt::get_geometry(&conn, root)
                .expect("geometry")
                .reply()
                .expect("geometry reply");
            println!("root {}x{}", geometry.width, geometry.height);
            let primary = conn
                .randr_get_output_primary(root)
                .expect("primary")
                .reply()
                .expect("primary reply")
                .output;
            for output in &res.outputs {
                let info = conn
                    .randr_get_output_info(*output, res.config_timestamp)
                    .expect("output")
                    .reply()
                    .expect("output reply");
                let name = String::from_utf8_lossy(&info.name).into_owned();
                let connected = if info.connection == randr::Connection::CONNECTED {
                    "connected"
                } else {
                    "disconnected"
                };
                let lit = if info.crtc != 0 { "lit" } else { "dark" };
                println!("{name} {connected} {lit}");
                if *output == primary {
                    println!("primary {name}");
                }
            }
        }
        _ => panic!("usage: randr off|state"),
    }
}
