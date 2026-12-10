// SPDX-License-Identifier: GPL-2.0-or-later
// Übersetzt aus OpenSoar/XCSoar (Copyright The XCSoar Project)
// Rust-Gegenstück zu vergleich/drv_karte2_wind.cpp (Zeilenformat siehe dort).
use std::io::{BufRead, Write};

use basis_core::units::units::{current, set_config};
use basis_core::units::Unit;
use canvas_core::{Brush, Color, Font, RecordingCanvas, RecordingGl, new_log};
use math_core::Angle;
use projection_core::dim::{PixelPoint, PixelRect};
use projection_core::layout::Layout;
use renderer_core::wind_arrow_look::WindArrowLook;
use renderer_core::wind_arrow_renderer::{WindArrowRenderer, WindArrowStyle, WindInfo, WindVector};

fn h2d(s: &str) -> f64 {
    if s == "nan" {
        return f64::NAN;
    }
    f64::from_bits(u64::from_str_radix(s, 16).unwrap())
}

fn main() {
    let stdin = std::io::stdin();
    let mut out = std::io::BufWriter::new(std::io::stdout());
    for line in stdin.lock().lines() {
        let line = line.unwrap();
        let mut t = line.split_whitespace();
        if t.next() != Some("wind") {
            writeln!(out).unwrap();
            continue;
        }
        let mut u = || t.next().unwrap();
        let mode: u32 = u().parse().unwrap();
        let unit: u32 = u().parse().unwrap();
        let scale1024: u32 = u().parse().unwrap();
        let penscale: u32 = u().parse().unwrap();
        let vptscale: u32 = u().parse().unwrap();
        let textpad: u32 = u().parse().unwrap();
        let fonth: u32 = u().parse().unwrap();
        let bold: u32 = u().parse().unwrap();
        let inverse: u32 = u().parse().unwrap();
        u();
        let sa = h2d(u());
        let px: i32 = u().parse().unwrap();
        let py: i32 = u().parse().unwrap();
        let rl: i32 = u().parse().unwrap();
        let rt: i32 = u().parse().unwrap();
        let rr: i32 = u().parse().unwrap();
        let rb: i32 = u().parse().unwrap();
        let style: u32 = u().parse().unwrap();
        u();
        let wa: u32 = u().parse().unwrap();
        let wb = h2d(u());
        let wn = h2d(u());
        let src: u32 = u().parse().unwrap();
        let ea: u32 = u().parse().unwrap();
        let eb = h2d(u());
        let en = h2d(u());
        u();
        let bidx: u32 = u().parse().unwrap();
        let width: u32 = u().parse().unwrap();
        let length: u32 = u().parse().unwrap();
        let tail: u32 = u().parse().unwrap();
        let offset: i32 = u().parse().unwrap();
        let arrscale: u32 = u().parse().unwrap();

        let mut s = current();
        s.wind_speed_unit = Unit::from_u8(unit as u8);
        set_config(s);

        let layout = Layout::with_all(scale1024, penscale, vptscale, textpad);
        let font = Font::new(fonth, bold != 0, false);
        let look = WindArrowLook::initialise(&font, inverse != 0, &layout);
        let log = new_log();
        let mut canvas = RecordingCanvas::new(log.clone());
        let gl = RecordingGl::new(log.clone());
        let renderer = WindArrowRenderer::new(&look, layout);
        let screen_angle = Angle::native(sa);
        let pos = PixelPoint::new(px, py);
        let rc = PixelRect { left: rl, top: rt, right: rr, bottom: rb };
        let st = WindArrowStyle::from_u8(style as u8);

        let custom = Brush::new(Color::rgba(0x12, 0x34, 0x56, 0x33));
        let hollow = Brush::default();
        let brushes = [&look.arrow_brush, &look.arrow_brush_extern, &look.arrow_brush_instantaneous, &custom, &hollow];
        let brush = brushes[(bidx % 5) as usize];

        let wv = WindVector { bearing: Angle::native(wb), norm: wn };
        if mode == 0 {
            let info = WindInfo {
                wind_available: wa != 0,
                wind: wv,
                wind_external: src == 4,
                external_instantaneous_wind_available: ea != 0,
                external_instantaneous_wind: WindVector { bearing: Angle::native(eb), norm: en },
                wind_arrow_style: st,
            };
            renderer.draw_info(&mut canvas, &gl, screen_angle, pos, &rc, &info);
        } else if mode == 1 {
            renderer.draw(&mut canvas, &gl, screen_angle, wv, pos, &rc, st, brush);
        } else {
            renderer.draw_arrow(&mut canvas, &gl, pos, screen_angle, width, length, tail, st, offset, arrscale, brush);
        }
        let l = log.borrow();
        writeln!(out, "{}", if l.is_empty() { "EMPTY" } else { l.as_str() }).unwrap();
    }
}
