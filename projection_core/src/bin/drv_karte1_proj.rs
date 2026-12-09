// SPDX-License-Identifier: GPL-2.0-or-later
// Übersetzt aus OpenSoar/XCSoar (Copyright The XCSoar Project)
// Rust-Gegenstück zu vergleich/drv_karte1_proj.cpp (Zeilenformat siehe dort).
use std::io::{BufRead, Write};

use geo_core::flat::task_projection::TaskProjection;
use geo_core::quadrilateral::GeoQuadrilateral;
use geo_core::{GeoBounds, GeoPoint};
use math_core::point2d::UnsignedPoint2D;
use math_core::Angle;
use projection_core::dim::PixelPointExt;
use projection_core::layout::Layout;
use projection_core::{
    BulkPixelPoint, ChartProjection, CompareProjection, MapWindowProjection, PixelPoint, PixelRect,
    PixelSize, WindowProjection,
};

fn h2d(s: &str) -> f64 {
    if s == "nan" {
        return f64::NAN;
    }
    f64::from_bits(u64::from_str_radix(s, 16).unwrap())
}
fn h2f(s: &str) -> f32 {
    f32::from_bits(u32::from_str_radix(s, 16).unwrap())
}
fn od(o: &mut String, d: f64) {
    o.push_str(&format!(" {:016x}", d.to_bits()));
}
fn oi(o: &mut String, v: i64) {
    o.push_str(&format!(" {}", v));
}
fn oa(o: &mut String, a: Angle) {
    od(o, a.native_value());
}
fn ogeo(o: &mut String, g: &GeoPoint) {
    oa(o, g.longitude);
    oa(o, g.latitude);
}
fn opt(o: &mut String, p: PixelPoint) {
    oi(o, p.x as i64);
    oi(o, p.y as i64);
}
fn osz(o: &mut String, s: PixelSize) {
    oi(o, s.width as i64);
    oi(o, s.height as i64);
}
fn orc(o: &mut String, r: &PixelRect) {
    oi(o, r.left as i64);
    oi(o, r.top as i64);
    oi(o, r.right as i64);
    oi(o, r.bottom as i64);
}
fn obounds(o: &mut String, b: &GeoBounds) {
    oa(o, b.get_west());
    oa(o, b.get_east());
    oa(o, b.get_south());
    oa(o, b.get_north());
}

type It<'a> = std::str::SplitWhitespace<'a>;

fn tk<'a>(it: &mut It<'a>) -> &'a str {
    it.next().unwrap()
}
fn ti(it: &mut It) -> i32 {
    tk(it).parse().unwrap()
}
fn tu(it: &mut It) -> u32 {
    tk(it).parse().unwrap()
}
fn rgeo(it: &mut It) -> GeoPoint {
    let lon = h2d(tk(it));
    let lat = h2d(tk(it));
    GeoPoint::new(Angle::native(lon), Angle::native(lat))
}

fn dump(o: &mut String, w: &WindowProjection) {
    oi(o, w.is_valid() as i64);
    od(o, w.get_scale());
    od(o, w.draw_scale());
    od(o, w.inv_draw_scale());
    opt(o, *w.get_screen_origin());
    ogeo(o, w.get_geo_location());
    oa(o, w.get_screen_angle());
    let (c, s) = w.rotation_cost_sint();
    oi(o, c as i64);
    oi(o, s as i64);
    osz(o, w.get_screen_size());
    orc(o, &w.get_screen_rect());
    opt(o, w.get_screen_center());
    od(o, w.get_screen_width_meters());
    oi(o, w.get_screen_distance() as i64);
    oi(o, w.get_min_screen_distance() as i64);
    od(o, w.get_screen_distance_meters());
    ogeo(o, &w.get_geo_screen_center());
    let q: GeoQuadrilateral = w.get_geo_quadrilateral();
    ogeo(o, &q.top_left);
    ogeo(o, &q.top_right);
    ogeo(o, &q.bottom_left);
    ogeo(o, &q.bottom_right);
    obounds(o, w.get_screen_bounds());
    od(o, w.get_map_scale());
    oi(o, w.get_map_resolution_factor() as i64);
}

fn proj_case(it: &mut It, o: &mut String, layout: &mut Layout) {
    let mut p = MapWindowProjection::new();
    while let Some(op) = it.next() {
        o.push(';');
        match op {
            "L" => layout.scale_1024 = tu(it),
            "S" => p.set_scale(h2d(tk(it))),
            "O" => {
                let x = ti(it);
                let y = ti(it);
                p.set_screen_origin_xy(x, y);
            }
            "G" => p.set_geo_location(rgeo(it)),
            "A" => p.set_screen_angle(Angle::native(h2d(tk(it)))),
            "Z" => {
                let w = tu(it);
                let h = tu(it);
                p.set_screen_size(PixelSize::new(w, h));
            }
            "R" => {
                let (l, t, r, b) = (ti(it), ti(it), ti(it), ti(it));
                p.set_map_rect(&PixelRect::new(l, t, r, b));
            }
            "U" => p.update_screen_bounds(),
            "M" => p.set_map_scale(layout, h2d(tk(it))),
            "F" => p.set_free_map_scale(h2d(tk(it))),
            "Q" => p.set_scale_from_radius(h2d(tk(it))),
            "g" => {
                let g = rgeo(it);
                opt(o, p.geo_to_screen(&g));
            }
            "s" => {
                let x = ti(it);
                let y = ti(it);
                ogeo(o, &p.screen_to_geo(PixelPoint::new(x, y)));
            }
            "v" => {
                let g = rgeo(it);
                oi(o, p.geo_visible(&g) as i64);
                let r = p.geo_to_screen_if_visible(&g);
                oi(o, r.is_some() as i64);
                if let Some(r) = r {
                    opt(o, r);
                }
            }
            "p" => {
                let x = ti(it);
                let y = ti(it);
                oi(o, p.screen_visible(&PixelPoint::new(x, y)) as i64);
            }
            "d" => {
                let x = ti(it);
                let m = h2d(tk(it));
                let a = Angle::native(h2d(tk(it)));
                od(o, p.distance_pixels_to_meters(x));
                od(o, p.distance_meters_to_pixels(m));
                oa(o, p.pixels_to_angle(x));
                od(o, p.angle_to_pixels(a));
                oi(o, p.geo_to_screen_distance(m) as i64);
            }
            "r" => {
                let y = ti(it);
                let x = ti(it);
                opt(o, p.get_screen_angle_rotation(y).rotate(x));
            }
            "C" => {
                let i = tu(it);
                od(o, p.calculate_map_scale(layout, i));
            }
            "T" => {
                let s = h2d(tk(it));
                let st = ti(it);
                od(o, p.step_map_scale(layout, s, st));
            }
            "W" => {
                let art = ti(it);
                oi(o, p.waypoint_in_scale_filter(art == 1 || art == 2) as i64);
            }
            "c" => dump(o, &p),
            _ => {}
        }
    }
}

fn chart_case(it: &mut It, o: &mut String) {
    let (l, t, r, b) = (ti(it), ti(it), ti(it), ti(it));
    let west = h2d(tk(it));
    let north = h2d(tk(it));
    let east = h2d(tk(it));
    let south = h2d(tk(it));
    let factor = h2d(tk(it));
    let mode = ti(it);
    let bounds = GeoBounds::from_nw_se(
        GeoPoint::new(Angle::native(west), Angle::native(north)),
        GeoPoint::new(Angle::native(east), Angle::native(south)),
    );
    let rc = PixelRect::new(l, t, r, b);
    let mut c = ChartProjection::new();
    if mode == 0 {
        c.set(&rc, &TaskProjection::new(bounds), factor);
    } else {
        c.set_bounds(&rc, bounds);
    }
    dump(o, &c);
}

fn cmp_dump(o: &mut String, c: &CompareProjection) {
    oi(o, c.is_defined() as i64);
    od(o, c.max_delta());
    od(o, c.latitude_cos());
    let q = c.corners();
    ogeo(o, &q.top_left);
    ogeo(o, &q.top_right);
    ogeo(o, &q.bottom_left);
    ogeo(o, &q.bottom_right);
}

fn cmp_case(it: &mut It, o: &mut String) {
    let n = ti(it);
    let mut wp = [WindowProjection::new(), WindowProjection::new()];
    let mut cp = [CompareProjection::default(), CompareProjection::default()];
    cp[0].clear();
    cp[1].clear();
    for _ in 0..n {
        let op = tk(it);
        o.push(';');
        match op {
            "B" => {
                let s = ti(it) as usize;
                let g = rgeo(it);
                let a = Angle::native(h2d(tk(it)));
                let sc = h2d(tk(it));
                let w = tu(it);
                let h = tu(it);
                let ox = ti(it);
                let oy = ti(it);
                let ww = &mut wp[s];
                ww.set_scale(sc);
                ww.set_geo_location(g);
                ww.set_screen_angle(a);
                ww.set_screen_size(PixelSize::new(w, h));
                ww.set_screen_origin_xy(ox, oy);
                ww.update_screen_bounds();
            }
            "N" => {
                let c = ti(it) as usize;
                let s = ti(it) as usize;
                cp[c] = CompareProjection::new(&wp[s]);
                cmp_dump(o, &cp[c]);
            }
            "X" => {
                let c = ti(it) as usize;
                cp[c].clear();
                oi(o, cp[c].is_defined() as i64);
            }
            "Y" => {
                let a = ti(it) as usize;
                let b = ti(it) as usize;
                oi(o, cp[a].compare(&cp[b]) as i64);
            }
            "Yp" => {
                let a = ti(it) as usize;
                let s = ti(it) as usize;
                oi(o, cp[a].compare_projection(&wp[s]) as i64);
            }
            "Z" => {
                let a = ti(it) as usize;
                let b = ti(it) as usize;
                let other = cp[b];
                oi(o, cp[a].compare_and_update(&other) as i64);
                cmp_dump(o, &cp[a]);
            }
            "Zp" => {
                let a = ti(it) as usize;
                let s = ti(it) as usize;
                oi(o, cp[a].compare_and_update_projection(&wp[s]) as i64);
                cmp_dump(o, &cp[a]);
            }
            "D" => {
                let c = ti(it) as usize;
                cmp_dump(o, &cp[c]);
            }
            _ => {}
        }
    }
}

fn dim_case(it: &mut It, o: &mut String) {
    let (l, t, r, b) = (ti(it), ti(it), ti(it), ti(it));
    let (l2, t2, r2, b2) = (ti(it), ti(it), ti(it), ti(it));
    let w = tu(it);
    let h = tu(it);
    let (px, py, v) = (ti(it), ti(it), ti(it));
    let bw = tu(it);
    let bh = tu(it);
    let fw = tu(it);
    let fh = tu(it);
    let f = h2f(tk(it));
    let rr = PixelRect::new(l, t, r, b);
    let r2r = PixelRect::new(l2, t2, r2, b2);
    let s = PixelSize::new(w, h);
    let big = PixelSize::new(bw, bh);
    let pp = PixelPoint::new(px, py);
    o.push(';');
    osz(o, PixelSize::square(w));
    osz(o, PixelSize::from_i32(bw as i32, bh as i32));
    osz(o, PixelSize::new(bw, bh));
    osz(o, PixelSize::from_i64(bw as i32 as i64, bh as i32 as i64));
    osz(o, PixelSize::from_unsigned_point(UnsignedPoint2D { x: bw, y: bh }));
    oi(o, (big == PixelSize::new(bw, bh)) as i64);
    oi(o, (big != PixelSize::new(bh, bw)) as i64);
    osz(o, big.add(s));
    osz(o, big.mul_u32(w));
    osz(o, s.div_u32(if h != 0 { h } else { 1 }));
    {
        let ff = PixelSize::new(fw, fh);
        osz(o, ff.mul_f32(f));
        osz(o, ff.div_f32(f));
    }
    {
        let u = big.to_unsigned_point();
        oi(o, u.x as i64);
        oi(o, u.y as i64);
    }
    o.push(';');
    opt(o, pp.at(v, v.wrapping_neg()));
    opt(o, projection_core::dim::point_add_size(pp, s));
    opt(o, projection_core::dim::point_sub_size(pp, s));
    {
        let bp = BulkPixelPoint::new(px, py);
        oi(o, bp.x as i64);
        oi(o, bp.y as i64);
        opt(o, bp.to_pixel_point());
        let bq = BulkPixelPoint::from_pixel_point(pp);
        oi(o, bq.x as i64);
        oi(o, bq.y as i64);
        opt(o, bq.to_pixel_point());
    }
    o.push(';');
    orc(o, &PixelRect::from_corners(pp, PixelPoint::new(v, py)));
    orc(o, &PixelRect::from_origin_size(pp, s));
    orc(o, &PixelRect::from_size(big));
    orc(o, &PixelRect::from_point(pp));
    orc(o, &PixelRect::centered(pp, s));
    o.push(';');
    oi(o, rr.is_empty() as i64);
    opt(o, rr.get_origin());
    osz(o, rr.get_size());
    opt(o, rr.get_center());
    opt(o, rr.get_top_left());
    opt(o, rr.get_top_middle());
    opt(o, rr.get_top_right());
    opt(o, rr.get_middle_left());
    opt(o, rr.get_middle_right());
    opt(o, rr.get_bottom_left());
    opt(o, rr.get_bottom_middle());
    opt(o, rr.get_bottom_right());
    oi(o, rr.get_width() as i64);
    oi(o, rr.get_height() as i64);
    oi(o, rr.contains_point(pp) as i64);
    oi(o, rr.contains_rect(r2r) as i64);
    oi(o, rr.overlaps_with(r2r) as i64);
    oi(o, r2r.overlaps_with(rr) as i64);
    oi(o, rr.contains_point(rr.get_top_left()) as i64);
    oi(o, rr.contains_point(rr.get_bottom_right()) as i64);
    oi(o, rr.contains_point(rr.get_bottom_right().at(-1, -1)) as i64);
    orc(o, &rr.with_margin_size(s));
    orc(o, &rr.with_margin(v));
    orc(o, &rr.with_padding_size(s));
    orc(o, &rr.with_padding(v));
    opt(o, rr.centered_top_left(s));
    o.push(';');
    for (a, b) in [
        rr.vertical_split_at(v),
        rr.vertical_split(),
        rr.horizontal_split_at(v),
        rr.horizontal_split(),
    ] {
        orc(o, &a);
        orc(o, &b);
    }
    orc(o, &rr.left_aligned(w));
    orc(o, &rr.right_aligned(w));
    orc(o, &rr.top_aligned(h));
    orc(o, &rr.bottom_aligned(h));
    o.push(';');
    orc(o, &rr.remaining_left_of(v));
    orc(o, &rr.remaining_left_of_rect(&r2r));
    orc(o, &rr.remaining_left_of_safe(v, w));
    orc(o, &rr.remaining_left_of_safe(r2r, w));
    orc(o, &rr.remaining_left_of_safe(v, 1));
    orc(o, &rr.remaining_left_of_safe(r2r, 1));
    orc(o, &rr.remaining_right_of(v));
    orc(o, &rr.remaining_right_of_rect(&r2r));
    orc(o, &rr.remaining_right_of_safe(v, w));
    orc(o, &rr.remaining_right_of_safe(r2r, w));
    orc(o, &rr.remaining_right_of_safe(v, 1));
    orc(o, &rr.remaining_right_of_safe(r2r, 1));
    orc(o, &rr.below(h));
    orc(o, &rr.remaining_above(v));
    orc(o, &rr.remaining_above_rect(&r2r));
    orc(o, &rr.remaining_above_safe(v, h));
    orc(o, &rr.remaining_above_safe(r2r, h));
    orc(o, &rr.remaining_above_safe(v, 1));
    orc(o, &rr.remaining_above_safe(r2r, 1));
    orc(o, &rr.remaining_below(v));
    orc(o, &rr.remaining_below_rect(&r2r));
    orc(o, &rr.remaining_below_safe(v, h));
    orc(o, &rr.remaining_below_safe(r2r, h));
    orc(o, &rr.remaining_below_safe(v, 1));
    orc(o, &rr.remaining_below_safe(r2r, 1));
    o.push(';');
    {
        let mut c = rr;
        let a = c.cut_left_safe(w, h);
        orc(o, &a);
        orc(o, &c);
    }
    {
        let mut c = rr;
        let a = c.cut_left_safe(w, 1);
        orc(o, &a);
        orc(o, &c);
    }
    {
        let mut c = rr;
        let a = c.cut_right_safe(w, h);
        orc(o, &a);
        orc(o, &c);
    }
    {
        let mut c = rr;
        let a = c.cut_right_safe(w, 1);
        orc(o, &a);
        orc(o, &c);
    }
    {
        let mut c = rr;
        let a = c.cut_top_safe(h, w);
        orc(o, &a);
        orc(o, &c);
    }
    {
        let mut c = rr;
        let a = c.cut_top_safe(h, 1);
        orc(o, &a);
        orc(o, &c);
    }
    {
        let mut c = rr;
        let a = c.cut_bottom_safe(h, w);
        orc(o, &a);
        orc(o, &c);
    }
    {
        let mut c = rr;
        let a = c.cut_bottom_safe(h, 1);
        orc(o, &a);
        orc(o, &c);
    }
    o.push(';');
    {
        let mut c = rr;
        c.offset(px, py);
        orc(o, &c);
        c.grow(v);
        orc(o, &c);
        c.grow_xy(px, py);
        orc(o, &c);
        oi(o, c.is_empty() as i64);
        c.set_empty();
        orc(o, &c);
        oi(o, c.is_empty() as i64);
    }
}

fn main() {
    let stdin = std::io::stdin();
    let stdout = std::io::stdout();
    let mut out = std::io::BufWriter::new(stdout.lock());
    let mut layout = Layout::default();
    for line in stdin.lock().lines() {
        let line = line.unwrap();
        let mut it = line.split_whitespace();
        let typ = it.next().unwrap_or("");
        let mut o = String::new();
        match typ {
            "proj" => proj_case(&mut it, &mut o, &mut layout),
            "chart" => chart_case(&mut it, &mut o),
            "cmp" => cmp_case(&mut it, &mut o),
            "dim" => dim_case(&mut it, &mut o),
            _ => {}
        }
        writeln!(out, "{}", o).unwrap();
    }
}
