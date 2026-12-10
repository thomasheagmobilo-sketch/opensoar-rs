// SPDX-License-Identifier: GPL-2.0-or-later
// Übersetzt aus OpenSoar/XCSoar (Copyright The XCSoar Project)
// Rust-Gegenstück zu vergleich/drv_karte4_vario.cpp (Zeilenformat siehe dort).
use std::io::{BufRead, Write};

use basis_core::Unit;
use basis_core::units::units as un;
use canvas_core::{Canvas, Font, RecordingCanvas, RecordingGl, new_log};
use projection_core::dim::PixelRect;
use projection_core::layout::Layout;
use renderer_core::vario_bar_renderer::{VarioBarInfo, VarioBarLook, VarioBarRenderer};

fn h2d(s: &str) -> f64 {
    f64::from_bits(u64::from_str_radix(s, 16).unwrap())
}

fn main() {
    let stdin = std::io::stdin();
    let mut out = std::io::BufWriter::new(std::io::stdout());
    for line in stdin.lock().lines() {
        let line = line.unwrap();
        let mut t = line.split_whitespace();
        if t.next() != Some("vb") {
            writeln!(out).unwrap();
            continue;
        }
        let mut u = || t.next().unwrap();
        let scale1024: u32 = u().parse().unwrap();
        let penscale: u32 = u().parse().unwrap();
        let vptscale: u32 = u().parse().unwrap();
        let _vdpi: u32 = u().parse().unwrap();
        let pad: u32 = u().parse().unwrap();
        u();
        let fh: u32 = u().parse().unwrap();
        let bold: u32 = u().parse().unwrap();
        u();
        let vsunit: u8 = u().parse().unwrap();
        u();
        let rl: i32 = u().parse().unwrap();
        let rt: i32 = u().parse().unwrap();
        let rr: i32 = u().parse().unwrap();
        let rb: i32 = u().parse().unwrap();
        u();
        let brutto = h2d(u());
        let avg = h2d(u());
        let mc = h2d(u());
        let avg_enabled: u32 = u().parse().unwrap();
        u();
        let mode: u32 = u().parse().unwrap();

        let mut us = un::current();
        us.vertical_speed_unit = Unit::from_u8(vsunit);
        un::set_config(us);

        let layout = Layout::with_all(scale1024, penscale, vptscale, pad);
        let look = VarioBarLook::initialise(&layout, Font::new(fh, bold != 0, false));
        let renderer = VarioBarRenderer { look: &look };
        let info = VarioBarInfo { brutto_vario: brutto, average: avg, mc };

        let log = new_log();
        let mut canvas = RecordingCanvas::new(log.clone());
        let gl = RecordingGl::new(log.clone());
        if mode == 1 {
            for p in [look.pen_climb, look.pen_sink, look.pen_mc] {
                canvas.select_pen(p);
            }
            for b in [look.brush_climb, look.brush_climb_avg, look.brush_sink, look.brush_sink_avg, look.brush_mc] {
                canvas.select_brush(b);
            }
        }
        renderer.draw(
            &mut canvas,
            &gl,
            &layout,
            &PixelRect { left: rl, top: rt, right: rr, bottom: rb },
            &info,
            avg_enabled != 0,
        );
        let l = log.borrow();
        writeln!(out, "{}", if l.is_empty() { "EMPTY" } else { l.as_str() }).unwrap();
    }
}
