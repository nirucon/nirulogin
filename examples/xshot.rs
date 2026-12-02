//! Test helper: save the X root window as a PNG.
//! `cargo run --example xshot -- out.png` (uses $DISPLAY).

use x11rb::connection::Connection;
use x11rb::protocol::xproto::{ConnectionExt, ImageFormat};

fn main() {
    let out = std::env::args().nth(1).expect("usage: xshot OUT.png");
    let (conn, screen) = x11rb::connect(None).expect("cannot open the display");
    let root = &conn.setup().roots[screen];
    let (w, h) = (root.width_in_pixels, root.height_in_pixels);
    let image = conn
        .get_image(ImageFormat::Z_PIXMAP, root.root, 0, 0, w, h, !0)
        .expect("get_image")
        .reply()
        .expect("get_image reply");
    let mut rgb = Vec::with_capacity(w as usize * h as usize * 3);
    for px in image.data.chunks(4) {
        rgb.extend_from_slice(&[px[2], px[1], px[0]]);
    }
    let file = std::fs::File::create(&out).expect("create");
    let mut enc = png::Encoder::new(std::io::BufWriter::new(file), u32::from(w), u32::from(h));
    enc.set_color(png::ColorType::Rgb);
    enc.set_depth(png::BitDepth::Eight);
    enc.write_header()
        .expect("png header")
        .write_image_data(&rgb)
        .expect("png data");
}
