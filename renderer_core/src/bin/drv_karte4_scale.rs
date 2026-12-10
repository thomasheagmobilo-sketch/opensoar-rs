// SPDX-License-Identifier: GPL-2.0-or-later
// Übersetzt aus OpenSoar/XCSoar (Copyright The XCSoar Project)
// Rust-Gegenstück zu vergleich/drv_karte4_scale.cpp (Zeilenformat siehe dort).
use std::io::{BufRead, Write};

use basis_core::UnitSetting;
use basis_core::Unit;
use basis_core::units::units as un;
use canvas_core::{Canvas, Font, RecordingCanvas, RecordingGl, emit, new_log};
use geo_core::GeoPoint;
use math_core::Angle;
use projection_core::dim::{PixelRect, PixelSize};
use projection_core::layout::Layout;
use projection_core::window_projection::WindowProjection;
use renderer_core::map_scale_renderer::{OverlayLook, render_map_scale};

fn h2d(s: &str) -> f64 {
    f64::from_bits(u64::from_str_radix(s, 16).unwrap())
}

fn main() {
    let stdin = std::io::stdin();
    let mut out = std::io::BufWriter::new(std::io::stdout());
    for line in stdin.lock().lines() {
        let line = line.unwrap();
        let mut t = line.split_whitespace();
        if t.next() != Some("ms") {
            writeln!(out).unwrap();
            continue;
        }
        let mut u = || t.next().unwrap();
        let scale1024: u32 = u().parse().unwrap();
        let penscale: u32 = u().parse().unwrap();
        let vptscale: u32 = u().parse().unwrap();
        let vdpi: u32 = u().parse().unwrap();
        let pad: u32 = u().parse().unwrap();
        u();
        let fh: u32 = u().parse().unwrap();
        let bold: u32 = u().parse().unwrap();
        u();
        let w: u32 = u().parse().unwrap();
        let h: u32 = u().parse().unwrap();
        let sc = h2d(u());
        let lon = h2d(u());
        let lat = h2d(u());
        u();
        let a: Vec<Unit> = (0..11).map(|_| Unit::from_u8(u().parse::<u32>().unwrap() as u8)).collect();
        u();
        let rl: i32 = u().parse().unwrap();
        let rt: i32 = u().parse().unwrap();
        let rr: i32 = u().parse().unwrap();
        let rb: i32 = u().parse().unwrap();
        u();
        let mode: u32 = u().parse().unwrap();

        un::set_config(UnitSetting::new(a[0], a[1], a[2], a[3], a[4], a[5], a[6], a[7], a[8], a[9], a[10]));
        let layout = Layout::with_all(scale1024, penscale, vptscale, pad);
        let look = OverlayLook::initialise(&layout, vdpi, Font::new(fh, bold != 0, false));
        let mut proj = WindowProjection::new();
        proj.set_screen_size(PixelSize::new(w, h));
        proj.set_scale(sc);
        proj.set_geo_location(GeoPoint::new(Angle::native(lon), Angle::native(lat)));
        let log = new_log();
        let mut canvas = RecordingCanvas::new(log.clone());
        let gl = RecordingGl::new(log.clone());
        if mode == 1 {
            canvas.select_pen(look.crosshair_pen);
            canvas.select_pen(look.crosshair_pen_alias);
            let l = look.map_scale_left_icon.size();
            let r = look.map_scale_right_icon.size();
            emit(&log, &format!("SIZES {} {} {} {}", l.width, l.height, r.width, r.height));
        }
        render_map_scale(&mut canvas, &log, &gl, &layout, &proj, &PixelRect { left: rl, top: rt, right: rr, bottom: rb }, &look);
        let l = log.borrow();
        writeln!(out, "{}", if l.is_empty() { "EMPTY" } else { l.as_str() }).unwrap();
    }
}
