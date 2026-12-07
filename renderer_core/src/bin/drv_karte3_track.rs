// SPDX-License-Identifier: GPL-2.0-or-later
// Übersetzt aus OpenSoar/XCSoar (Copyright The XCSoar Project)
// Rust-Gegenstück zu vergleich/drv_karte3_track.cpp (Zeilenformat siehe dort).
use std::io::{BufRead, Write};

use canvas_core::{RecordingCanvas, new_log};
use geo_core::GeoPoint;
use math_core::Angle;
use projection_core::dim::{PixelPoint, PixelSize};
use projection_core::window_projection::WindowProjection;
use renderer_core::track_line_renderer::{
    DisplayGroundTrack, TrackBasic, TrackDerived, TrackLineLook, TrackLineRenderer,
};

fn h2d(s: &str) -> f64 {
    f64::from_bits(u64::from_str_radix(s, 16).unwrap())
}

fn main() {
    let stdin = std::io::stdin();
    let mut out = std::io::BufWriter::new(std::io::stdout());
    for line in stdin.lock().lines() {
        let line = line.unwrap();
        let mut t = line.split_whitespace();
        if t.next() != Some("tl") {
            writeln!(out).unwrap();
            continue;
        }
        let mut u = || t.next().unwrap();
        let mode: u32 = u().parse().unwrap();
        for _ in 0..3 {
            u(); // S1024 PEN VPT: die Stiftbreite ist ungeskaliert, die Werte werden nicht gebraucht
        }
        u();
        let dgt: u8 = u().parse().unwrap();
        let wrel: u32 = u().parse().unwrap();
        u();
        let msc = h2d(u());
        let glon = h2d(u());
        let glat = h2d(u());
        let ang = h2d(u());
        let w: u32 = u().parse().unwrap();
        let h: u32 = u().parse().unwrap();
        let ox: i32 = u().parse().unwrap();
        let oy: i32 = u().parse().unwrap();
        u();
        let px: i32 = u().parse().unwrap();
        let py: i32 = u().parse().unwrap();
        u();
        let trkav: u32 = u().parse().unwrap();
        let hdgav: u32 = u().parse().unwrap();
        let asav: u32 = u().parse().unwrap();
        let trk = h2d(u());
        let hdg = h2d(u());
        let blon = h2d(u());
        let blat = h2d(u());
        let tas = h2d(u());
        u();
        let rate = h2d(u());
        let circ: u32 = u().parse().unwrap();
        let windav: u32 = u().parse().unwrap();
        let wbear = h2d(u());
        let wnorm = h2d(u());

        let look = TrackLineLook::initialise();
        let mut wp = WindowProjection::new();
        wp.set_scale(msc);
        wp.set_geo_location(GeoPoint::new(Angle::native(glon), Angle::native(glat)));
        wp.set_screen_angle(Angle::native(ang));
        wp.set_screen_size(PixelSize::new(w, h));
        wp.set_screen_origin_xy(ox, oy);
        wp.update_screen_bounds();

        let log = new_log();
        let mut canvas = RecordingCanvas::new(log.clone());
        let rr = TrackLineRenderer::new(&look);
        let pos = PixelPoint::new(px, py);
        if mode == 0 {
            rr.draw_simple(&mut canvas, Angle::native(ang), Angle::native(trk), pos);
        } else {
            let basic = TrackBasic {
                track_available: trkav != 0,
                heading_available: hdgav != 0,
                airspeed_available: asav != 0,
                track: Angle::native(trk),
                heading: Angle::native(hdg),
                location: GeoPoint::new(Angle::native(blon), Angle::native(blat)),
                true_airspeed: tas,
            };
            let calc = TrackDerived {
                turn_rate_heading_smoothed: Angle::native(rate),
                circling: circ != 0,
                wind_available: windav != 0,
                wind_bearing: Angle::native(wbear),
                wind_norm: wnorm,
            };
            rr.draw(&mut canvas, &wp, pos, &basic, &calc, DisplayGroundTrack::from_u8(dgt), wrel != 0);
        }
        let l = log.borrow();
        writeln!(out, "{}", if l.is_empty() { "EMPTY" } else { l.as_str() }).unwrap();
    }
}
