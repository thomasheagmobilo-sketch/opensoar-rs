// SPDX-License-Identifier: GPL-2.0-or-later
// Übersetzt aus OpenSoar/XCSoar (Copyright The XCSoar Project)
// Rust-Gegenstück zu vergleich/drv_karte4_compass.cpp (Zeilenformat siehe dort).
use std::io::{BufRead, Write};

use canvas_core::{Canvas, RecordingCanvas, RecordingGl, new_log};
use math_core::Angle;
use projection_core::dim::{PixelPoint, PixelRect};
use projection_core::layout::Layout;
use renderer_core::compass_renderer::{CompassLook, CompassRenderer};

fn h2d(s: &str) -> f64 {
    f64::from_bits(u64::from_str_radix(s, 16).unwrap())
}

fn main() {
    let stdin = std::io::stdin();
    let mut out = std::io::BufWriter::new(std::io::stdout());
    for line in stdin.lock().lines() {
        let line = line.unwrap();
        let mut t = line.split_whitespace();
        if t.next() != Some("cp") {
            writeln!(out).unwrap();
            continue;
        }
        let mut u = || t.next().unwrap();
        let scale1024: u32 = u().parse().unwrap();
        let penscale: u32 = u().parse().unwrap();
        let vptscale: u32 = u().parse().unwrap();
        let _vdpi: u32 = u().parse().unwrap();
        u();
        let mode: u32 = u().parse().unwrap();
        let ang = h2d(u());
        u();
        let a: i32 = u().parse().unwrap();
        let b: i32 = u().parse().unwrap();
        let c: i32 = u().parse().unwrap();
        let d: i32 = u().parse().unwrap();

        let layout = Layout::with_all(scale1024, penscale, vptscale, 2);
        let look = CompassLook::initialise(&layout);
        let r = CompassRenderer::new(&look);
        let log = new_log();
        let mut canvas = RecordingCanvas::new(log.clone());
        let gl = RecordingGl::new(log.clone());
        let screen_angle = Angle::native(ang);
        if mode == 2 {
            canvas.select_pen(look.compass_pen);
            canvas.select_pen(look.compass_triangle_pen);
            canvas.select_brush(look.compass_brush);
            canvas.select_brush(look.compass_triangle_brush);
        }
        if mode == 0 {
            r.draw_rect(&mut canvas, &gl, &layout, screen_angle, &PixelRect { left: a, top: b, right: c, bottom: d });
        } else {
            r.draw(&mut canvas, &gl, &layout, screen_angle, PixelPoint::new(a, b));
        }
        let l = log.borrow();
        writeln!(out, "{}", if l.is_empty() { "EMPTY" } else { l.as_str() }).unwrap();
    }
}
