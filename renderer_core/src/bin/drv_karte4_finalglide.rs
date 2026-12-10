// SPDX-License-Identifier: GPL-2.0-or-later
// Übersetzt aus OpenSoar/XCSoar (Copyright The XCSoar Project)
// Rust-Gegenstück zu vergleich/drv_karte4_finalglide.cpp (Zeilenformat siehe dort).
use std::io::{BufRead, Write};

use basis_core::Unit;
use basis_core::units::units as un;
use canvas_core::{Canvas, Font, RecordingCanvas, RecordingGl, new_log};
use projection_core::dim::PixelRect;
use projection_core::layout::Layout;
use renderer_core::final_glide_bar_renderer::{
    FinalGlideBarLook, FinalGlideBarRenderer, FinalGlideInfo, FinalGlideSolution,
};
use renderer_core::task_look::TaskLook;

fn h2d(s: &str) -> f64 {
    f64::from_bits(u64::from_str_radix(s, 16).unwrap())
}

fn main() {
    let stdin = std::io::stdin();
    let mut out = std::io::BufWriter::new(std::io::stdout());
    for line in stdin.lock().lines() {
        let line = line.unwrap();
        let mut t = line.split_whitespace();
        if t.next() != Some("fg") {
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
        let altunit: u8 = u().parse().unwrap();
        u();
        let rl: i32 = u().parse().unwrap();
        let rt: i32 = u().parse().unwrap();
        let rr: i32 = u().parse().unwrap();
        let rb: i32 = u().parse().unwrap();
        u();
        let tv: u32 = u().parse().unwrap();
        let val: u32 = u().parse().unwrap();
        let ad = h2d(u());
        let pd = h2d(u());
        let val0: u32 = u().parse().unwrap();
        let ad0 = h2d(u());
        let pd0 = h2d(u());
        let reach: u32 = u().parse().unwrap();
        let terr: u32 = u().parse().unwrap();
        let pwd: u32 = u().parse().unwrap();
        let mc0: u32 = u().parse().unwrap();
        u();
        let mode: u32 = u().parse().unwrap();

        let mut us = un::current();
        us.altitude_unit = Unit::from_u8(altunit);
        un::set_config(us);

        let layout = Layout::with_all(scale1024, penscale, vptscale, pad);
        let task_look = TaskLook::initialise(&layout, vdpi);
        let look = FinalGlideBarLook::initialise(&layout, Font::new(fh, bold != 0, false));
        let renderer = FinalGlideBarRenderer { look: &look, task_look: &task_look };
        let info = FinalGlideInfo {
            task_valid: tv != 0,
            solution: FinalGlideSolution { validity: val, altitude_difference: ad, pure_glide_altitude_difference: pd },
            solution_mc0: FinalGlideSolution {
                validity: val0,
                altitude_difference: ad0,
                pure_glide_altitude_difference: pd0,
            },
            landable_reachable: reach != 0,
            terrain_warning_valid: terr != 0,
        };

        let log = new_log();
        let mut canvas = RecordingCanvas::new(log.clone());
        let gl = RecordingGl::new(log.clone());
        if mode == 1 {
            for p in [look.pen_above, look.pen_below, look.pen_below_landable, task_look.bearing_pen] {
                canvas.select_pen(p);
            }
            for b in [
                look.brush_above,
                look.brush_above_mc0,
                look.brush_below,
                look.brush_below_mc0,
                look.brush_below_landable,
                look.brush_below_landable_mc0,
            ] {
                canvas.select_brush(b);
            }
        }
        renderer.draw(
            &mut canvas,
            &gl,
            &layout,
            &PixelRect { left: rl, top: rt, right: rr, bottom: rb },
            &info,
            pwd != 0,
            mc0 != 0,
        );
        let l = log.borrow();
        writeln!(out, "{}", if l.is_empty() { "EMPTY" } else { l.as_str() }).unwrap();
    }
}
