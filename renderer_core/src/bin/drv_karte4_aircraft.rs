// SPDX-License-Identifier: GPL-2.0-or-later
// Übersetzt aus OpenSoar/XCSoar (Copyright The XCSoar Project)
// Rust-Gegenstück zu vergleich/drv_karte4_aircraft.cpp (Zeilenformat siehe dort).
use std::io::{BufRead, Write};

use canvas_core::{RecordingCanvas, RecordingGl, new_log};
use math_core::Angle;
use projection_core::dim::{PixelPoint, PixelSize};
use projection_core::layout::Layout;
use renderer_core::aircraft_renderer::{
    AircraftLook, AircraftMapSettings, AircraftSymbol, GliderTexture, draw_aircraft,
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
        if t.next() != Some("ac") {
            writeln!(out).unwrap();
            continue;
        }
        let mut u = || t.next().unwrap();
        let scale1024: u32 = u().parse().unwrap();
        let penscale: u32 = u().parse().unwrap();
        let vptscale: u32 = u().parse().unwrap();
        let _vdpi: u32 = u().parse().unwrap();
        u();
        let sym: u8 = u().parse().unwrap();
        let terr: u32 = u().parse().unwrap();
        u();
        let bmp: u32 = u().parse().unwrap();
        let tw: u32 = u().parse().unwrap();
        let th: u32 = u().parse().unwrap();
        let aw: u32 = u().parse().unwrap();
        let ah: u32 = u().parse().unwrap();
        let fl: u32 = u().parse().unwrap();
        u();
        let ang = h2d(u());
        u();
        let x: i32 = u().parse().unwrap();
        let y: i32 = u().parse().unwrap();

        let layout = Layout::with_all(scale1024, penscale, vptscale, 2);
        let mut look = AircraftLook::initialise();
        let settings = AircraftMapSettings {
            terrain_enable: terr != 0,
            aircraft_symbol: AircraftSymbol::from_u8(sym).unwrap(),
        };
        let log = new_log();
        let mut canvas = RecordingCanvas::new(log.clone());
        let gl = RecordingGl::new(log.clone());
        let loader = move || {
            (bmp != 0).then_some(GliderTexture {
                size: PixelSize { width: tw, height: th },
                allocated: PixelSize { width: aw, height: ah },
                flipped: fl != 0,
            })
        };
        draw_aircraft(
            &mut canvas,
            &log,
            &gl,
            &layout,
            &settings,
            &mut look,
            &loader,
            Angle::native(ang),
            PixelPoint::new(x, y),
        );
        let l = log.borrow();
        writeln!(out, "{}", if l.is_empty() { "EMPTY" } else { l.as_str() }).unwrap();
    }
}
