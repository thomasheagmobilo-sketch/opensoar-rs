// SPDX-License-Identifier: GPL-2.0-or-later
// Übersetzt aus OpenSoar/XCSoar (Copyright The XCSoar Project)
// Rust-Gegenstück zu vergleich/drv_karte3_trail.cpp (Zeilenformat siehe dort).
use std::io::{BufRead, Write};

use basis_core::time::stamp::TimeStamp;
use canvas_core::{Canvas, RecordingCanvas, emit, new_log};
use engine_trace_wp::trace::{Trace, TracePoint, TracePointVector};
use geo_core::GeoPoint;
use math_core::Angle;
use projection_core::dim::{PixelPoint, PixelSize};
use projection_core::layout::Layout;
use projection_core::window_projection::WindowProjection;
use renderer_core::color_ramp::{ColorRamp, color_ramp_lookup};
use renderer_core::trail_look::{TrailLength, TrailLook, TrailSettings, TrailType};
use renderer_core::trail_renderer::{TraceComputer, TrailBasic, TrailDerived, TrailRenderer};

fn h2d(s: &str) -> f64 {
    f64::from_bits(u64::from_str_radix(s, 16).unwrap())
}

fn main() {
    let stdin = std::io::stdin();
    let mut out = std::io::BufWriter::new(std::io::stdout());
    for line in stdin.lock().lines() {
        let line = line.unwrap();
        let mut t = line.split_whitespace();
        let typ = t.next();
        let mut u = || t.next().unwrap();
        if typ == Some("rp") {
            let bits: u32 = u().parse().unwrap();
            let n: usize = u().parse().unwrap();
            let mut r = Vec::new();
            for _ in 0..n {
                let h: i32 = u().parse().unwrap();
                let rr: i32 = u().parse().unwrap();
                let g: i32 = u().parse().unwrap();
                let b: i32 = u().parse().unwrap();
                r.push(ColorRamp { h: h as i16, color: (rr as u8, g as u8, b as u8) });
            }
            u();
            let nh: usize = u().parse().unwrap();
            let mut s = String::new();
            for _ in 0..nh {
                let h: i32 = u().parse().unwrap();
                let c = color_ramp_lookup(h, &r, bits);
                s.push_str(&format!("{:02x}{:02x}{:02x};", c.0, c.1, c.2));
            }
            writeln!(out, "{s}").unwrap();
            continue;
        }
        if typ != Some("tr") {
            writeln!(out).unwrap();
            continue;
        }
        let mode: u32 = u().parse().unwrap();
        let scale1024: u32 = u().parse().unwrap();
        let penscale: u32 = u().parse().unwrap();
        let vptscale: u32 = u().parse().unwrap();
        let _vdpi: u32 = u().parse().unwrap();
        u();
        let ty: u8 = u().parse().unwrap();
        let len: u8 = u().parse().unwrap();
        let sc: u32 = u().parse().unwrap();
        let dr: u32 = u().parse().unwrap();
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
        let mint = h2d(u());
        let px: i32 = u().parse().unwrap();
        let py: i32 = u().parse().unwrap();
        let locav: u32 = u().parse().unwrap();
        let blon = h2d(u());
        let blat = h2d(u());
        let btime = h2d(u());
        let windav: u32 = u().parse().unwrap();
        let wbear = h2d(u());
        let wnorm = h2d(u());
        u();
        let n: usize = u().parse().unwrap();

        let settings = TrailSettings {
            wind_drift_enabled: dr != 0,
            scaling_enabled: sc != 0,
            type_: TrailType::from_u8(ty),
            length: TrailLength::from_u8(len),
        };
        let layout = Layout::with_all(scale1024, penscale, vptscale, 2);
        let look = TrailLook::initialise(&settings, &layout);

        let mut tc = TraceComputer { full: Trace::with_defaults() };
        for _ in 0..n {
            let lo = h2d(u());
            let la = h2d(u());
            let tm: u32 = u().parse().unwrap();
            let alt = h2d(u());
            let var = h2d(u());
            let drift: u32 = u().parse().unwrap();
            let g = GeoPoint::new(Angle::native(lo), Angle::native(la));
            tc.full.push_back(&TracePoint::new_f64(g, tm, alt, var, drift));
        }

        let mut wp = WindowProjection::new();
        wp.set_scale(msc);
        wp.set_geo_location(GeoPoint::new(Angle::native(glon), Angle::native(glat)));
        wp.set_screen_angle(Angle::native(ang));
        wp.set_screen_size(PixelSize::new(w, h));
        wp.set_screen_origin_xy(ox, oy);
        wp.update_screen_bounds();

        let log = new_log();
        let mut canvas = RecordingCanvas::new(log.clone());
        let mut rr = TrailRenderer::new(&look);
        let min_time = TimeStamp::new(mint);
        match mode {
            0 => {
                let basic = TrailBasic {
                    location_available: locav != 0,
                    location: GeoPoint::new(Angle::native(blon), Angle::native(blat)),
                    time: TimeStamp::new(btime),
                };
                let calc = TrailDerived { wind_available: windav != 0, wind_bearing: Angle::native(wbear), wind_norm: wnorm };
                rr.draw(&mut canvas, &tc, &wp, min_time, dr != 0, PixelPoint::new(px, py), &basic, &calc, &settings);
                emit(&log, &format!("TRN {}", rr.trace().len()));
            }
            1 => {
                rr.draw_computer(&mut canvas, &tc, &wp, min_time);
                emit(&log, &format!("TRN {}", rr.trace().len()));
            }
            2 => {
                let ok = rr.load_trace_all(&tc);
                emit(&log, &format!("LOAD {} {}", ok as u32, rr.trace().len()));
                rr.draw_loaded(&mut canvas, &wp);
            }
            3 | 4 => {
                let mut v = TracePointVector(Vec::new());
                tc.full.get_points(&mut v);
                let max = if mode == 4 { 5 } else { 10 };
                let locs: Vec<GeoPoint> = v.0.iter().take(max).map(|p| p.get_location()).collect();
                canvas.select_pen(look.trace_pen);
                if mode == 3 {
                    rr.draw_trace_vector(&mut canvas, &wp, &locs);
                } else if locs.len() == 5 {
                    rr.draw_triangle(&mut canvas, &wp, &locs);
                } else {
                    emit(&log, "SKIP");
                }
            }
            _ => {
                for i in 0..15 {
                    canvas.select_pen(look.trail_pens[i]);
                    canvas.select_pen(look.scaled_trail_pens[i]);
                    canvas.select_brush(look.trail_brushes[i]);
                    emit(&log, &format!("W {}", look.trail_widths[i]));
                }
                canvas.select_pen(look.trace_pen);
            }
        }
        let l = log.borrow();
        writeln!(out, "{}", if l.is_empty() { "EMPTY" } else { l.as_str() }).unwrap();
    }
}
