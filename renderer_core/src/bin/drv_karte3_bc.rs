// SPDX-License-Identifier: GPL-2.0-or-later
// Übersetzt aus OpenSoar/XCSoar (Copyright The XCSoar Project)
// Rust-Gegenstück zu vergleich/drv_karte3_bc.cpp (Zeilenformat siehe dort).
use std::io::{BufRead, Write};

use canvas_core::{Canvas, RecordingCanvas, RecordingGl, emit, new_log};
use math_core::Angle;
use projection_core::dim::{PixelPoint, PixelRect};
use projection_core::layout::Layout;
use renderer_core::best_cruise_arrow_renderer::{BestCruiseArrowRenderer, BestCruiseInfo};
use renderer_core::icon::{MaskedIcon, ResourceId};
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
        if t.next() != Some("bc") {
            writeln!(out).unwrap();
            continue;
        }
        let mut u = || t.next().unwrap();
        let mode: u32 = u().parse().unwrap();
        let scale1024: u32 = u().parse().unwrap();
        let penscale: u32 = u().parse().unwrap();
        let vptscale: u32 = u().parse().unwrap();
        let vdpi: u32 = u().parse().unwrap();
        u();
        let sa = h2d(u());
        let ba = h2d(u());
        let px: i32 = u().parse().unwrap();
        let py: i32 = u().parse().unwrap();
        u();
        let tm: u32 = u().parse().unwrap();
        let tv: u32 = u().parse().unwrap();
        let val: u32 = u().parse().unwrap();
        let dist = h2d(u());
        let bearing = h2d(u());
        u();
        let imode: u32 = u().parse().unwrap();
        let idx: u32 = u().parse().unwrap();
        let center: u32 = u().parse().unwrap();
        let ipx: i32 = u().parse().unwrap();
        let ipy: i32 = u().parse().unwrap();
        let rl: i32 = u().parse().unwrap();
        let rt: i32 = u().parse().unwrap();
        let rr: i32 = u().parse().unwrap();
        let rb: i32 = u().parse().unwrap();
        let inverse: u32 = u().parse().unwrap();

        let layout = Layout::with_all(scale1024, penscale, vptscale, 2);
        let look = TaskLook::initialise(&layout, vdpi);
        let log = new_log();
        let mut canvas = RecordingCanvas::new(log.clone());
        let gl = RecordingGl::new(log.clone());
        let screen_angle = Angle::native(sa);
        let pos = PixelPoint::new(px, py);
        if mode == 0 {
            BestCruiseArrowRenderer::draw(&mut canvas, &gl, &layout, &look, screen_angle, Angle::native(ba), pos);
        } else if mode == 1 {
            let info = BestCruiseInfo {
                turn_mode_climb: tm == 2,
                task_valid: tv != 0,
                solution_ok: val == 0,
                distance: dist,
                cruise_track_bearing: Angle::native(bearing),
            };
            BestCruiseArrowRenderer::draw_calculated(&mut canvas, &gl, &layout, &look, screen_angle, pos, &info);
        } else {
            for p in [
                look.oz_current_pen,
                look.oz_active_pen,
                look.oz_inactive_pen,
                look.leg_active_pen,
                look.leg_inactive_pen,
                look.arrow_active_pen,
                look.arrow_inactive_pen,
                look.isoline_pen,
                look.bearing_pen,
                look.best_cruise_track_pen,
                look.highlight_pen,
            ] {
                canvas.select_pen(p);
            }
            for b in [
                look.best_cruise_track_brush,
                look.hb_gray,
                look.hb_green,
                look.hb_orange,
                look.hb_light_gray,
                look.hb_not_reachable_terrain,
            ] {
                canvas.select_brush(b);
            }
            let ids = [225u32, 226, 227, 7, 1000];
            let rid = ResourceId(ids[(idx % 5) as usize]);
            let big = ResourceId(if !idx.is_multiple_of(2) { ids[((idx + 1) % 5) as usize] } else { 0 });
            let ultra = ResourceId(if !idx.is_multiple_of(3) { ids[((idx + 2) % 5) as usize] } else { 0 });
            let mut icon = MaskedIcon::default();
            icon.load_resource(&layout, vdpi, rid, big, ultra, center != 0);
            emit(&log, &format!("SIZE {} {}", icon.size().width, icon.size().height));
            if imode == 0 {
                icon.draw(&log, &gl, PixelPoint::new(ipx, ipy));
            } else if imode == 1 {
                icon.draw_rect(&log, &gl, &PixelRect { left: rl, top: rt, right: rr, bottom: rb }, inverse != 0);
            }
            let ts = look.target_icon.size();
            emit(&log, &format!("TSIZE {} {}", ts.width, ts.height));
            look.target_icon.draw(&log, &gl, PixelPoint::new(ipx, ipy));
        }
        let l = log.borrow();
        writeln!(out, "{}", if l.is_empty() { "EMPTY" } else { l.as_str() }).unwrap();
    }
}
