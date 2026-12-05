// SPDX-License-Identifier: GPL-2.0-or-later
// Übersetzt aus OpenSoar/XCSoar (Copyright The XCSoar Project)

use math_core::*;
use std::io::{self, BufRead, Write};
use std::time::Duration;

fn double_to_hex(x: f64) -> String {
    let bits = x.to_bits();
    format!("{:016x}", bits)
}

fn hex_to_double(s: &str) -> f64 {
    let bits = u64::from_str_radix(s, 16).unwrap();
    f64::from_bits(bits)
}

struct TestZeroFinder {
    kind: i32,
    xmin: f64,
    xmax: f64,
    tolerance: f64,
}

impl ZeroFinder for TestZeroFinder {
    fn xmin(&self) -> f64 { self.xmin }
    fn xmax(&self) -> f64 { self.xmax }
    fn tolerance(&self) -> f64 { self.tolerance }
    fn f(&mut self, x: f64) -> f64 {
        match self.kind {
            0 => x * x - 2.0,
            1 => x * x * x - 2.0 * x + 0.5,
            2 => (x - 1.0) * (x + 3.0) * (x - 0.5),
            4 => (x - 0.3) * (x - 0.3) * (x - 0.3) * (x - 0.3),
            5 => if x < 0.7 { 0.7 - x } else { x - 0.7 },
            6 => x * x * x * x - x,
            7 => (x - 0.5) * (x - 0.5) * (x - 0.5) * (x - 0.5) + 0.1 * (x - 0.5) * (x - 0.5) * (x - 0.5),
            8 => (x - 0.3) * (x - 0.3) * (x - 0.3) + 0.05 * x,
            9 => x * x * x * x - 3.0 * x * x + x,
            10 => (x - 0.7).abs() - 0.2,
            11 => x * x - 2.0 * x + 1.01,
            _ => (x - 2.0) * (x - 2.0) - 1.0,
        }
    }
}

fn print_xy_state(ds: &XYDataStore) {
    print!(" {} {} {}", ds.get_count(), if ds.is_empty() { 1 } else { 0 }, if ds.has_result() { 1 } else { 0 });
    if ds.is_empty() {
        print!(" E");
        return;
    }
    print!(" {}", double_to_hex(ds.get_min_x()));
    print!(" {}", double_to_hex(ds.get_max_x()));
    print!(" {}", double_to_hex(ds.get_middle_x()));
    print!(" {}", double_to_hex(ds.get_min_y()));
    print!(" {}", double_to_hex(ds.get_max_y()));
    print!(" {}", double_to_hex(ds.sum_xw));
    print!(" {}", double_to_hex(ds.sum_yw));
    print!(" {}", double_to_hex(ds.sum_weights));
    for slot in ds.get_slots() {
        print!(" {}", double_to_hex(slot.point.x));
        print!(" {}", double_to_hex(slot.point.y));
        print!(" {}", double_to_hex(slot.weight));
    }
}

// ---- Welle m17: vollstaendige Getter-Ausgabe (Spiegel von DLSState in drv_math2.cpp) ----
macro_rules! ls_state {
    ($ls:expr) => {{
        let ls = $ls;
        print!(" {} {} {}", ls.get_count(), if ls.is_empty() { 1 } else { 0 }, if ls.has_result() { 1 } else { 0 });
        if ls.is_empty() {
            print!(" E");
        } else {
            for v in [ls.get_min_x(), ls.get_max_x(), ls.get_middle_x(), ls.get_min_y(), ls.get_max_y(),
                      ls.get_gradient(), ls.get_average_y(), ls.get_y_at(1.5), ls.get_y_at_min_x(),
                      ls.get_y_at_max_x(), ls.get_mean_x(), ls.get_mean_y(), ls.get_var_x(),
                      ls.get_var_y(), ls.get_cov_xy()] {
                print!(" {}", double_to_hex(v));
            }
            let el = ls.get_error_ellipse();
            for v in [el.x, el.y, el.halfmajor, el.halfminor, el.angle.native_value()] {
                print!(" {}", double_to_hex(v));
            }
            let sl = ls.get_slots();
            print!(" {}", sl.len());
            if !sl.is_empty() {
                let f = &sl[0];
                let b = &sl[sl.len() - 1];
                for v in [f.point.x, f.point.y, f.weight, b.point.x, b.point.y, b.weight] {
                    print!(" {}", double_to_hex(v));
                }
            }
        }
    }};
}

macro_rules! point_ops {
    ($P:ident, $S:ty, $neg:expr, $parts:expr, $rd:expr) => {{
        let rd = $rd;
        let a = $P::new(rd(&mut $parts), rd(&mut $parts));
        let b = $P::new(rd(&mut $parts), rd(&mut $parts));
        let z = hex_to_double($parts.next().unwrap());
        let zi = $parts.next().unwrap().parse::<i64>().unwrap() as $S;
        let dp = |p: $P| print!(" {} {}", double_to_hex(p.x as f64), double_to_hex(p.y as f64));
        dp(a + b);
        dp(a - b);
        if let Some(n) = $neg(a) { dp(n); }
        { let mut c = a; c += b; dp(c); let mut d = a; d -= b; dp(d); }
        dp(a * z);
        dp(a / z);
        dp(a * zi);
        dp(a / zi);
        print!(" {}", double_to_hex(a.area() as f64));
        print!(" {}", double_to_hex(a.magnitude_squared() as f64));
        print!(" {}", double_to_hex(a.magnitude()));
        print!(" {}", double_to_hex(a.dot_product(b) as f64));
        print!(" {}", double_to_hex(a.cross_product(b) as f64));
        print!(" {}", double_to_hex(a.manhattan_distance(b) as f64));
    }};
}

fn main() {
    let stdin = io::stdin();
    let mut stdout = io::stdout();

    for line in stdin.lock().lines() {
        let line = line.unwrap();
        if line.trim().is_empty() {
            continue;
        }
        let mut parts = line.split_whitespace();
        let cmd = match parts.next() {
            Some(c) => c,
            None => continue,
        };

        print!("{}", cmd);
        stdout.flush().unwrap();

        match cmd {
            "iround" => {
                let x = hex_to_double(parts.next().unwrap());
                print!(" {}", iround(x));
            }
            "uround" => {
                let x = hex_to_double(parts.next().unwrap());
                print!(" {}", uround(x));
            }
            "square" => {
                let x = hex_to_double(parts.next().unwrap());
                print!(" {}", double_to_hex(square(x)));
            }
            "cubic" => {
                let x = hex_to_double(parts.next().unwrap());
                print!(" {}", double_to_hex(cubic(x)));
            }
            "cathetus" => {
                let h = hex_to_double(parts.next().unwrap());
                let c1 = hex_to_double(parts.next().unwrap());
                print!(" {}", double_to_hex(cathetus(h, c1)));
            }
            "spacediag" => {
                let a = hex_to_double(parts.next().unwrap());
                let b = hex_to_double(parts.next().unwrap());
                let c = hex_to_double(parts.next().unwrap());
                print!(" {}", double_to_hex(space_diagonal(a, b, c)));
            }
            "sigmoid" => {
                let x = hex_to_double(parts.next().unwrap());
                print!(" {}", double_to_hex(sigmoid(x)));
            }
            "quadratic" => {
                let b = hex_to_double(parts.next().unwrap());
                let c = hex_to_double(parts.next().unwrap());
                let q = Quadratic::new_b_c(b, c);
                let chk = q.check();
                print!(" {}", if chk { 1 } else { 0 });
                if chk {
                    print!(" {}", double_to_hex(q.solution_max()));
                    print!(" {}", double_to_hex(q.solution_min()));
                }
            }
            "line2d" => {
                let ax = hex_to_double(parts.next().unwrap());
                let ay = hex_to_double(parts.next().unwrap());
                let bx = hex_to_double(parts.next().unwrap());
                let by = hex_to_double(parts.next().unwrap());
                let px = hex_to_double(parts.next().unwrap());
                let py = hex_to_double(parts.next().unwrap());
                let l = Line2D::new(DoublePoint2D::new(ax, ay), DoublePoint2D::new(bx, by));
                let p = DoublePoint2D::new(px, py);
                print!(" {}", double_to_hex(l.get_squared_distance()));
                let m = l.get_middle();
                print!(" {} {}", double_to_hex(m.x), double_to_hex(m.y));
                let n = l.normal();
                print!(" {} {}", double_to_hex(n.x), double_to_hex(n.y));
                print!(" {}", double_to_hex(l.locate_point(p)));
                print!(" {}", if l.contains(p) { 1 } else { 0 });
                let proj = l.project(p);
                print!(" {} {}", double_to_hex(proj.x), double_to_hex(proj.y));
                print!(" {}", double_to_hex(l.square_distance_to(p)));
            }
            "point2d" => {
                let ax = hex_to_double(parts.next().unwrap());
                let ay = hex_to_double(parts.next().unwrap());
                let bx = hex_to_double(parts.next().unwrap());
                let by = hex_to_double(parts.next().unwrap());
                let a = DoublePoint2D::new(ax, ay);
                let b = DoublePoint2D::new(bx, by);
                print!(" {}", double_to_hex(dot_product(a, b)));
                print!(" {}", double_to_hex(cross_product(a, b)));
                print!(" {}", double_to_hex(manhattan_distance(a, b)));
            }
            "shift" => {
                let val = parts.next().unwrap().parse::<i32>().unwrap();
                let bits = parts.next().unwrap().parse::<u32>().unwrap();
                print!(" {}", rounding_right_shift(val, bits));
            }
            "isfinite" => {
                let x = hex_to_double(parts.next().unwrap());
                print!(" {}", if is_finite(x) { 1 } else { 0 });
            }
            "arange" => {
                let s1 = hex_to_double(parts.next().unwrap());
                let e1 = hex_to_double(parts.next().unwrap());
                let s2 = hex_to_double(parts.next().unwrap());
                let e2 = hex_to_double(parts.next().unwrap());
                let val = hex_to_double(parts.next().unwrap());
                let r1 = AngleRange::new(Angle::native(s1), Angle::native(e1));
                let r2 = AngleRange::new(Angle::native(s2), Angle::native(e2));
                let v = Angle::native(val);
                print!(" {}", if r1.is_empty() { 1 } else { 0 });
                print!(" {}", double_to_hex(r1.get_length().native_value()));
                print!(" {}", double_to_hex(r1.get_middle().native_value()));
                print!(" {}", if r1.is_inside(v) { 1 } else { 0 });
                print!(" {}", if r1.overlaps(&r2) { 1 } else { 0 });
            }
            "leastsquares" => {
                let n = parts.next().unwrap().parse::<usize>().unwrap();
                let mut ls = LeastSquares::new();
                for _ in 0..n {
                    let x = hex_to_double(parts.next().unwrap());
                    let y = hex_to_double(parts.next().unwrap());
                    ls.update(x, y, 1.0);
                }
                if !ls.is_empty() {
                    print!(" {}", double_to_hex(ls.get_gradient()));
                    print!(" {}", double_to_hex(ls.get_average_y()));
                    print!(" {}", double_to_hex(ls.get_mean_x()));
                    print!(" {}", double_to_hex(ls.get_mean_y()));
                    print!(" {}", double_to_hex(ls.get_var_x()));
                    print!(" {}", double_to_hex(ls.get_var_y()));
                    print!(" {}", double_to_hex(ls.get_cov_xy()));
                    let el = ls.get_error_ellipse();
                    print!(" {}", double_to_hex(el.halfmajor));
                    print!(" {}", double_to_hex(el.halfminor));
                    print!(" {}", double_to_hex(el.angle.native_value()));
                } else {
                    print!(" empty");
                }
            }
            "zerofinder" => {
                let kind = parts.next().unwrap().parse::<i32>().unwrap();
                let xmin = hex_to_double(parts.next().unwrap());
                let xmax = hex_to_double(parts.next().unwrap());
                let tol = hex_to_double(parts.next().unwrap());
                let xstart = hex_to_double(parts.next().unwrap());
                let mut zf = TestZeroFinder { kind, xmin, xmax, tolerance: tol };
                print!(" {}", double_to_hex(zf.find_zero(xstart)));
                print!(" {}", double_to_hex(zf.find_min(xstart)));
            }
            "kalman" => {
                let var_accel = parts.next().unwrap().parse::<f64>().unwrap();
                let mut kf = KalmanFilter1d::new(var_accel);
                while let Some(z_s) = parts.next() {
                    let z = z_s.parse::<f64>().unwrap();
                    let varz = parts.next().unwrap().parse::<f64>().unwrap();
                    let dt = parts.next().unwrap().parse::<f64>().unwrap();
                    kf.update(z, varz, dt);
                }
                print!(" {}", double_to_hex(kf.get_x_abs()));
                print!(" {}", double_to_hex(kf.get_x_vel()));
                print!(" {}", double_to_hex(kf.get_cov_abs_abs()));
            }
            "selftiming" => {
                let mode = parts.next().unwrap().parse::<i32>().unwrap();
                let var_accel = parts.next().unwrap().parse::<f64>().unwrap();
                let n = parts.next().unwrap().parse::<usize>().unwrap();
                let max_dt = if mode == 0 { Duration::ZERO } else { Duration::from_secs(1_000_000_000) };
                let mut st = SelfTimingKalmanFilter1d::new(max_dt, var_accel);
                for _ in 0..n {
                    let z = parts.next().unwrap().parse::<f64>().unwrap();
                    let varz = parts.next().unwrap().parse::<f64>().unwrap();
                    let dt = if mode == 0 { 1.0e-6 } else { 1.0 };
                    st.update_with_dt(z, varz, dt);
                    print!(" {}", double_to_hex(st.get_x_abs()));
                    print!(" {}", double_to_hex(st.get_x_vel()));
                    print!(" {}", double_to_hex(st.get_cov_abs_abs()));
                    print!(" {}", double_to_hex(st.get_cov_abs_vel()));
                    print!(" {}", double_to_hex(st.get_cov_vel_vel()));
                }
            }
            "filter" => {
                let cutoff = parts.next().unwrap().parse::<f64>().unwrap();
                let mut f = Filter::with_params(cutoff, true);
                let mut out = Vec::new();
                for val_s in parts {
                    let val = val_s.parse::<f64>().unwrap();
                    out.push(f.update(val));
                }
                for v in out {
                    print!(" {}", double_to_hex(v));
                }
            }
            "difffilter" => {
                let mut df = DiffFilter::with_default(0.0);
                let mut out = Vec::new();
                for val_s in parts {
                    let val = val_s.parse::<f64>().unwrap();
                    out.push(df.update(val));
                }
                for v in out {
                    print!(" {}", double_to_hex(v));
                }
            }
            "lowpass" => {
                let yl = hex_to_double(parts.next().unwrap());
                let xin = hex_to_double(parts.next().unwrap());
                let fct = hex_to_double(parts.next().unwrap());
                print!(" {}", double_to_hex(low_pass_filter(yl, xin, fct)));
            }
            "avfilter" => {
                let _max = parts.next().unwrap().parse::<usize>().unwrap();
                let mut av = AvFilter::<10>::new();
                for val_s in parts {
                    let val = val_s.parse::<f64>().unwrap();
                    if av.update(val) {
                        print!(" {}", double_to_hex(av.average()));
                    }
                }
            }
            "windowfilter" => {
                let _max = parts.next().unwrap().parse::<usize>().unwrap();
                let mut wf = WindowFilter::<10>::new();
                for val_s in parts {
                    let val = val_s.parse::<f64>().unwrap();
                    wf.update(val);
                    print!(" {}", double_to_hex(wf.average()));
                }
            }
            "diffwindowfilter" => {
                let mut dwf = DifferentialWindowFilter::<10>::new();
                let v: Vec<f64> = parts.map(|s| s.parse::<f64>().unwrap()).collect();
                let mut i = 0;
                while i + 1 < v.len() {
                    dwf.push(v[i], v[i+1]);
                    i += 2;
                }
                print!(" {}", if dwf.is_empty() { 1 } else { 0 });
                if !dwf.is_empty() {
                    print!(" {}", double_to_hex(dwf.get_delta_x()));
                    print!(" {}", double_to_hex(dwf.get_delta_y()));
                    if dwf.has_enough_data(0.1) {
                        print!(" {}", double_to_hex(dwf.derive_average()));
                    }
                }
            }
            "convexfilter" => {
                let mut cf = ConvexFilter::new();
                let v: Vec<f64> = parts.map(|s| s.parse::<f64>().unwrap()).collect();
                let mut i = 0;
                while i + 1 < v.len() {
                    cf.update_convex_positive(v[i], v[i+1]);
                    i += 2;
                }
                print!(" {}", if cf.is_empty() { 1 } else { 0 });
                if !cf.is_empty() {
                    print!(" {}", double_to_hex(cf.get_last_y()));
                }
            }
            "histogram" => {
                let smin = parts.next().unwrap().parse::<f64>().unwrap();
                let smax = parts.next().unwrap().parse::<f64>().unwrap();
                let p = parts.next().unwrap().parse::<f64>().unwrap();
                let mut hist = Histogram::new();
                hist.reset(smin, smax);
                for val_s in parts {
                    let val = val_s.parse::<f64>().unwrap();
                    hist.update_histogram(val);
                }
                print!(" {}", double_to_hex(hist.get_percentile(p)));
                print!(" {} {}", hist.empty() as i32, double_to_hex(hist.get_min_x()));
                print!(" {}", double_to_hex(hist.get_max_x()));
                print!(" {}", double_to_hex(hist.get_max_y()));
            }
            "sunephemeris" => {
                let yr = parts.next().unwrap().parse::<u16>().unwrap();
                let mo = parts.next().unwrap().parse::<u8>().unwrap();
                let dy = parts.next().unwrap().parse::<u8>().unwrap();
                let hr = parts.next().unwrap().parse::<u8>().unwrap();
                let mn = parts.next().unwrap().parse::<u8>().unwrap();
                let lat = parts.next().unwrap().parse::<f64>().unwrap();
                let lon = parts.next().unwrap().parse::<f64>().unwrap();
                let tz = parts.next().unwrap().parse::<i16>().unwrap();
                let gp = GeoPoint::new(Angle::degrees(lon), Angle::degrees(lat));
                let dt = BrokenDateTime::new(yr, mo, dy, hr, mn, 0);
                let tzd = RoughTimeDelta::from_minutes(tz);
                let res = calc_sun_times(gp, dt, tzd);
                print!(" {}", double_to_hex(res.time_of_sunrise));
                print!(" {}", double_to_hex(res.time_of_sunset));
                print!(" {}", double_to_hex(res.azimuth.native_value()));
            }
            "xydata" => {
                let mut ds = XYDataStore::new();
                ds.store_reset();
                while let Some(op) = parts.next() {
                    match op {
                        "a" => {
                            let x = hex_to_double(parts.next().unwrap());
                            let y = hex_to_double(parts.next().unwrap());
                            let w = hex_to_double(parts.next().unwrap());
                            ds.store_add(x, y, w);
                        }
                        "r" => {
                            let i = parts.next().unwrap().parse::<usize>().unwrap();
                            ds.store_remove(i);
                        }
                        "b" => {
                            let cnt = parts.next().unwrap().parse::<u32>().unwrap();
                            let bx = hex_to_double(parts.next().unwrap());
                            let by = hex_to_double(parts.next().unwrap());
                            let bw = hex_to_double(parts.next().unwrap());
                            for i in 0..cnt {
                                ds.store_add(bx + (i as f64), by - 0.5 * (i as f64), bw);
                            }
                        }
                        "z" => ds.store_reset(),
                        _ => break,
                    }
                    print_xy_state(&ds);
                }
            }
            "screenclose" => {
                let p1x = parts.next().unwrap().parse::<i32>().unwrap();
                let p1y = parts.next().unwrap().parse::<i32>().unwrap();
                let p2x = parts.next().unwrap().parse::<i32>().unwrap();
                let p2y = parts.next().unwrap().parse::<i32>().unwrap();
                let p3x = parts.next().unwrap().parse::<i32>().unwrap();
                let p3y = parts.next().unwrap().parse::<i32>().unwrap();
                let off = parts.next().unwrap().parse::<i32>().unwrap();
                let res = screen_closest_point(PixelPoint::new(p1x, p1y), PixelPoint::new(p2x, p2y), PixelPoint::new(p3x, p3y), off);
                print!(" {} {}", res.x, res.y);
            }
            "rotshift" => {
                let n = parts.next().unwrap().parse::<usize>().unwrap();
                let sx = parts.next().unwrap().parse::<i32>().unwrap();
                let sy = parts.next().unwrap().parse::<i32>().unwrap();
                let angle = Angle::native(hex_to_double(parts.next().unwrap()));
                let scale = parts.next().unwrap().parse::<i32>().unwrap();
                let mut poly = Vec::with_capacity(n);
                for _ in 0..n {
                    let x = parts.next().unwrap().parse::<i32>().unwrap();
                    let y = parts.next().unwrap().parse::<i32>().unwrap();
                    poly.push(IntPoint2D::new(x, y));
                }
                polygon_rotate_shift(&mut poly, IntPoint2D::new(sx, sy), angle, scale);
                for p in poly {
                    print!(" {} {}", p.x, p.y);
                }
            }
            "quadrilateral" => {
                let ax = hex_to_double(parts.next().unwrap());
                let ay = hex_to_double(parts.next().unwrap());
                let bx = hex_to_double(parts.next().unwrap());
                let by = hex_to_double(parts.next().unwrap());
                let cx = hex_to_double(parts.next().unwrap());
                let cy = hex_to_double(parts.next().unwrap());
                let dx = hex_to_double(parts.next().unwrap());
                let dy = hex_to_double(parts.next().unwrap());
                let px = hex_to_double(parts.next().unwrap());
                let py = hex_to_double(parts.next().unwrap());
                let a = DoublePoint2D::new(ax, ay);
                let b = DoublePoint2D::new(bx, by);
                let c = DoublePoint2D::new(cx, cy);
                let d = DoublePoint2D::new(dx, dy);
                let p = DoublePoint2D::new(px, py);
                let res = map_in_quadrilateral(a, b, c, d, p);
                print!(" {} {}", double_to_hex(res.x), double_to_hex(res.y));
            }
            "vector" => {
                let b = hex_to_double(parts.next().unwrap());
                let n = hex_to_double(parts.next().unwrap());
                let v = Vector::from_bearing_norm(Angle::native(b), n);
                print!(" {} {}", double_to_hex(v.point.x), double_to_hex(v.point.y));
            }
            "lsfull" => {
                let mut ls = LeastSquares::new();
                ls.reset();
                while let Some(op) = parts.next() {
                    match op {
                        "u" => {
                            let x = hex_to_double(parts.next().unwrap());
                            let y = hex_to_double(parts.next().unwrap());
                            let w = hex_to_double(parts.next().unwrap());
                            ls.update(x, y, w);
                        }
                        "y" => { let y = hex_to_double(parts.next().unwrap()); ls.update_y(y); }
                        "z" => ls.reset(),
                        "s" => ls.store_reset(),
                        _ => break,
                    }
                    ls_state!(&ls);
                }
            }
            "cvfull" => {
                let mut cf = ConvexFilter::new();
                cf.reset();
                while let Some(op) = parts.next() {
                    match op {
                        "p" | "n" => {
                            let x = hex_to_double(parts.next().unwrap());
                            let y = hex_to_double(parts.next().unwrap());
                            if op == "p" { cf.update_convex_positive(x, y); } else { cf.update_convex_negative(x, y); }
                        }
                        "u" => {
                            let x = hex_to_double(parts.next().unwrap());
                            let y = hex_to_double(parts.next().unwrap());
                            let w = hex_to_double(parts.next().unwrap());
                            cf.update(x, y, w);
                        }
                        "y" => { let y = hex_to_double(parts.next().unwrap()); cf.update_y(y); }
                        "z" => cf.reset(),
                        "s" => cf.store_reset(),
                        _ => break,
                    }
                    ls_state!(&cf);
                    if !cf.is_empty() && cf.get_count() <= 1000 {
                        print!(" {}", double_to_hex(cf.get_last_y()));
                    }
                }
            }
            "stat" => {
                let mode = parts.next().unwrap().parse::<i32>().unwrap();
                let var_accel = hex_to_double(parts.next().unwrap());
                let n = parts.next().unwrap().parse::<usize>().unwrap();
                let max_dt = match mode { 0 => Duration::ZERO, 1 => Duration::from_secs(1_000_000_000), _ => Duration::from_secs(2) };
                let mut st = SelfTimingKalmanFilter1d::new(max_dt, var_accel);
                for _ in 0..n {
                    let z = hex_to_double(parts.next().unwrap());
                    let v = hex_to_double(parts.next().unwrap());
                    let now = parts.next().unwrap().parse::<i128>().unwrap();
                    st.update_at(z, v, now);
                    print!(" {}", double_to_hex(st.get_x_abs()));
                    print!(" {}", double_to_hex(st.get_x_vel()));
                    print!(" {}", double_to_hex(st.get_cov_abs_abs()));
                    print!(" {}", double_to_hex(st.get_cov_abs_vel()));
                    print!(" {}", double_to_hex(st.get_cov_vel_vel()));
                }
            }
            "pointx" => {
                let kind = parts.next().unwrap();
                let rdi = |p: &mut std::str::SplitWhitespace| p.next().unwrap().parse::<i64>().unwrap() as i32;
                let rdu = |p: &mut std::str::SplitWhitespace| p.next().unwrap().parse::<i64>().unwrap() as u32;
                let rdd = |p: &mut std::str::SplitWhitespace| hex_to_double(p.next().unwrap());
                let rdf = |p: &mut std::str::SplitWhitespace| hex_to_double(p.next().unwrap()) as f32;
                match kind {
                    "I" => point_ops!(IntPoint2D, i32, |a: IntPoint2D| Some(-a), parts, rdi),
                    "D" => point_ops!(DoublePoint2D, f64, |a: DoublePoint2D| Some(-a), parts, rdd),
                    "F" => point_ops!(FloatPoint2D, f32, |a: FloatPoint2D| Some(-a), parts, rdf),
                    "U" => point_ops!(UnsignedPoint2D, u32, |_a: UnsignedPoint2D| None::<UnsignedPoint2D>, parts, rdu),
                    _ => {}
                }
            }
            "covx" => {
                let sub = parts.next().unwrap().to_string();
                print!(" {}", sub);
                let dn = |v: f64| -> String { if v.is_nan() { "nan".to_string() } else { double_to_hex(v) } };
                match sub.as_str() {
                    "ang" => {
                        let sa = hex_to_double(parts.next().unwrap());
                        let sb = hex_to_double(parts.next().unwrap());
                        let x = hex_to_double(parts.next().unwrap());
                        let dd = parts.next().unwrap().parse::<u32>().unwrap();
                        let mm = parts.next().unwrap().parse::<u32>().unwrap();
                        let ss = parts.next().unwrap().parse::<u32>().unwrap();
                        let neg = parts.next().unwrap().parse::<i32>().unwrap();
                        let a = Angle::native(sa);
                        let b = Angle::native(sb);
                        print!(" {}", double_to_hex(Angle::radians(sa).native_value()));
                        print!(" {}", double_to_hex(a.radians_value()));
                        print!(" {}", double_to_hex(a.cos()));
                        print!(" {}", if a.is_positive() { 1 } else { 0 });
                        print!(" {}", double_to_hex(a.absolute_radians()));
                        print!(" {}", double_to_hex(a.flipped().native_value()));
                        { let mut f = a; f.flip(); print!(" {}", double_to_hex(f.native_value())); }
                        { let mut f = a; f -= b; print!(" {}", double_to_hex(f.native_value())); }
                        { let mut f = a; f *= x; print!(" {}", double_to_hex(f.native_value())); }
                        print!(" {}", double_to_hex((a / x).native_value()));
                        print!(" {}", double_to_hex(Angle::acos(x % 1.0).native_value()));
                        print!(" {}", double_to_hex(Angle::from_dms(dd, mm, ss, neg != 0).native_value()));
                    }
                    "fdimnan" => {
                        let a = Angle::native(hex_to_double(parts.next().unwrap()));
                        let n = Angle::native(f64::NAN);
                        print!(" {}", dn(a.fdim(n).native_value()));
                        print!(" {}", dn(n.fdim(a).native_value()));
                    }
                    "rng" => {
                        let s1 = hex_to_double(parts.next().unwrap());
                        let e1 = hex_to_double(parts.next().unwrap());
                        let s2 = hex_to_double(parts.next().unwrap());
                        let e2 = hex_to_double(parts.next().unwrap());
                        let sv = hex_to_double(parts.next().unwrap());
                        let r1 = AngleRange::new(Angle::native(s1), Angle::native(e1));
                        let r2 = AngleRange::new(Angle::native(s2), Angle::native(e2));
                        print!(" {}", if r1.is_inside_range(&r2) { 1 } else { 0 });
                        { let mut r = r1; let ok = r.extend(Angle::native(sv));
                          print!(" {} {} {}", if ok { 1 } else { 0 }, double_to_hex(r.start.native_value()), double_to_hex(r.end.native_value())); }
                        { let mut r = r1; let ok = r.intersect_with(&r2);
                          print!(" {}", if ok { 1 } else { 0 });
                          if ok { print!(" {} {}", double_to_hex(r.start.native_value()), double_to_hex(r.end.native_value())); } }
                    }
                    "cmp" => {
                        let a = parts.next().unwrap().parse::<i32>().unwrap();
                        let b = parts.next().unwrap().parse::<i32>().unwrap();
                        let c = parts.next().unwrap().parse::<i32>().unwrap();
                        print!(" {}", compare_squared(a, b, c));
                    }
                    "rot" => {
                        let sa = hex_to_double(parts.next().unwrap());
                        let x = parts.next().unwrap().parse::<i32>().unwrap();
                        let y = parts.next().unwrap().parse::<i32>().unwrap();
                        let _fr0 = FastRotation::default();
                        let fi0 = FastIntegerRotation::default();
                        let p = fi0.rotate(IntPoint2D { x, y });
                        print!(" {} {}", p.x, p.y);
                        let fi = FastIntegerRotation::from_angle(Angle::native(sa));
                        let q = fi.rotate(IntPoint2D { x, y });
                        print!(" {} {}", q.x, q.y);
                        let row = FastRowRotation::new(fi, y);
                        let r = row.rotate(x);
                        print!(" {} {}", r.x, r.y);
                        let fd = FastRotation::from_angle(Angle::native(sa));
                        let d = fd.rotate(DoublePoint2D { x: x as f64, y: y as f64 });
                        print!(" {} {}", double_to_hex(d.x), double_to_hex(d.y));
                    }
                    "avz" => {
                        let mut av = av_filter::AvFilter::<10>::new();
                        let mut wf = window_filter::WindowFilter::<10>::new();
                        for t in parts.by_ref() {
                            let v = hex_to_double(t);
                            let full = av.update(v);
                            print!(" {} {}", if full { 1 } else { 0 }, double_to_hex(av.average()));
                            wf.update(v);
                            print!(" {}", double_to_hex(wf.average()));
                        }
                        print!(" {} {}", av.capacity(), wf.capacity());
                        av.reset(); wf.reset();
                        print!(" {}", if av.update(1.0) { 1 } else { 0 });
                        wf.update(2.5);
                        print!(" {}", double_to_hex(wf.average()));
                    }
                    "dwf" => {
                        let mut dwf = DifferentialWindowFilter::<10>::new();
                        print!(" {}", double_to_hex(dwf.get_delta_x_checked()));
                        while let Some(t) = parts.next() {
                            if t == "c" { dwf.clear(); }
                            else {
                                let x = hex_to_double(t);
                                let y = hex_to_double(parts.next().unwrap());
                                dwf.push(x, y);
                            }
                            print!(" {} {}", if dwf.is_empty() { 1 } else { 0 }, double_to_hex(dwf.get_delta_x_checked()));
                        }
                    }
                    "hist" => {
                        let a = hex_to_double(parts.next().unwrap());
                        let b = hex_to_double(parts.next().unwrap());
                        let mut h = Histogram::new();
                        h.reset(a, b);
                        for t in parts.by_ref() {
                            if t == "c" { h.clear(); continue; }
                            h.update_histogram(hex_to_double(t));
                        }
                        let sl = h.get_slots();
                        print!(" {}", sl.len());
                        for i in [0usize, 1, 29, 30, 59, 60] {
                            print!(" {} {}", double_to_hex(sl[i].x), double_to_hex(sl[i].y));
                        }
                        print!(" {} {} {}", double_to_hex(h.get_min_x()), double_to_hex(h.get_max_x()), double_to_hex(h.get_max_y()));
                    }
                    "kf" => {
                        let sv = hex_to_double(parts.next().unwrap());
                        let sx = hex_to_double(parts.next().unwrap());
                        let sw = hex_to_double(parts.next().unwrap());
                        let mut kf = KalmanFilter1d::new(1.0);
                        kf.set_acceleration_variance(sv);
                        kf.reset(sx, sw);
                        print!(" {} {} {} {} {}", double_to_hex(kf.get_x_abs()), double_to_hex(kf.get_x_vel()),
                               double_to_hex(kf.get_cov_abs_abs()), double_to_hex(kf.get_cov_abs_vel()), double_to_hex(kf.get_cov_vel_vel()));
                        let mut st = SelfTimingKalmanFilter1d::new(Duration::ZERO, 1.0);
                        st.set_acceleration_variance(sv);
                        st.reset(sx, sw);
                        print!(" {} {} {} {} {}", double_to_hex(st.get_x_abs()), double_to_hex(st.get_x_vel()),
                               double_to_hex(st.get_cov_abs_abs()), double_to_hex(st.get_cov_abs_vel()), double_to_hex(st.get_cov_vel_vel()));
                    }
                    "l2d" => {
                        let v: Vec<f64> = (0..8).map(|_| hex_to_double(parts.next().unwrap())).collect();
                        let l1 = Line2D::new(DoublePoint2D { x: v[0], y: v[1] }, DoublePoint2D { x: v[2], y: v[3] });
                        let l2 = Line2D::new(DoublePoint2D { x: v[4], y: v[5] }, DoublePoint2D { x: v[6], y: v[7] });
                        print!(" {} {}", double_to_hex(dot_product(l1.get_vector(), l2.get_vector())), double_to_hex(l1.cross_product()));
                    }
                    "quad" => {
                        let v: Vec<f64> = (0..10).map(|_| hex_to_double(parts.next().unwrap())).collect();
                        let pt = |i: usize| DoublePoint2D { x: v[i], y: v[i + 1] };
                        let res = map_in_quadrilateral(pt(0), pt(2), pt(4), pt(6), pt(8));
                        print!(" {} {}", double_to_hex(res.x), double_to_hex(res.y));
                    }
                    "fdes" => {
                        let cut = parts.next().unwrap().parse::<f64>().unwrap();
                        let bes = parts.next().unwrap().parse::<i32>().unwrap();
                        let sx0 = hex_to_double(parts.next().unwrap());
                        let mut f = Filter::new();
                        let ok = f.design(cut, bes != 0);
                        print!(" {}", if ok { 1 } else { 0 });
                        if ok {
                            print!(" {}", double_to_hex(f.reset(sx0)));
                            for t in parts.by_ref() { print!(" {}", double_to_hex(f.update(hex_to_double(t)))); }
                        }
                    }
                    "sun" => {
                        let yr = parts.next().unwrap().parse::<u16>().unwrap();
                        let mo = parts.next().unwrap().parse::<u8>().unwrap();
                        let dy = parts.next().unwrap().parse::<u8>().unwrap();
                        let hr = parts.next().unwrap().parse::<u8>().unwrap();
                        let mn = parts.next().unwrap().parse::<u8>().unwrap();
                        let lat = parts.next().unwrap().parse::<f64>().unwrap();
                        let lon = parts.next().unwrap().parse::<f64>().unwrap();
                        let tz = parts.next().unwrap().parse::<i16>().unwrap();
                        let gp = GeoPoint::new(Angle::degrees(lon), Angle::degrees(lat));
                        let dt = BrokenDateTime::new(yr, mo, dy, hr, mn, 0);
                        let tzd = RoughTimeDelta::from_minutes(tz);
                        let res = calc_sun_times(gp, dt, tzd);
                        print!(" {} {} {} {} {} {} {}", dn(res.time_of_sunrise), dn(res.time_of_sunset), dn(res.azimuth.native_value()),
                               dn(res.day_length), dn(res.morning_twilight), dn(res.evening_twilight), dn(res.time_of_noon));
                        print!(" {}", dn(calc_azimuth(gp, dt, tzd).native_value()));
                    }
                    "zfnan" => {
                        let kind = parts.next().unwrap().parse::<i32>().unwrap();
                        let a = hex_to_double(parts.next().unwrap());
                        let b = hex_to_double(parts.next().unwrap());
                        let tl = hex_to_double(parts.next().unwrap());
                        let mut zf = TestZeroFinder { kind, xmin: a, xmax: b, tolerance: tl };
                        let r = zf.find_zero(f64::NAN);
                        print!(" {}", if r.is_nan() { 1 } else { 0 });
                    }
                    _ => {}
                }
            }
            "miscm" => {
                let sa = hex_to_double(parts.next().unwrap());
                let sb = hex_to_double(parts.next().unwrap());
                let sx = hex_to_double(parts.next().unwrap());
                let sq = hex_to_double(parts.next().unwrap());
                let n1 = parts.next().unwrap().parse::<u32>().unwrap() as usize;
                let n2 = parts.next().unwrap().parse::<u32>().unwrap() as usize;
                let dd = parts.next().unwrap().parse::<u32>().unwrap();
                let mm = parts.next().unwrap().parse::<u32>().unwrap();
                let ss = parts.next().unwrap().parse::<u32>().unwrap();
                let neg = parts.next().unwrap().parse::<i32>().unwrap();
                print!(" {}", double_to_hex(Angle::native(sa).fdim(Angle::native(sb)).native_value()));
                print!(" {}", double_to_hex(Angle::native(sb).fdim(Angle::native(sa)).native_value()));
                {
                    let q = Quadratic::new_a_b_c(sa, sb, sx);
                    let chk = q.check();
                    print!(" {}", if chk { 1 } else { 0 });
                    if chk {
                        print!(" {} {}", double_to_hex(q.solution_max()), double_to_hex(q.solution_min()));
                    }
                }
                for v in [constants::M_PI, constants::M_2PI, constants::M_PI_2, constants::M_SQRT2,
                          constants::M_SQRT1_2, constants::DEG_TO_RAD, constants::RAD_TO_DEG] {
                    print!(" {}", double_to_hex(v));
                }
                { let (s, c) = sin_cos(sq); print!(" {} {}", double_to_hex((s as f32) as f64), double_to_hex((c as f32) as f64)); }
                print!(" {} {} {}", fast_trig::native_to_int(sq), fast_trig::native_to_int_cos(sq), fast_trig::unsafe_radians_to_int_angle(sq));
                print!(" {} {}", fast_trig::normalize_int_angle(n1), fast_trig::int_angle_for_cos(n2));
                print!(" {}", double_to_hex(fast_trig::int_angle_to_radians(n1)));
                print!(" {} {} {} {} {}", fast_trig::INT_ANGLE_RANGE, fast_trig::INT_ANGLE_MASK, fast_trig::INT_QUARTER_CIRCLE, 0, 0);
                print!(" {}", double_to_hex(fast_trig::INT_ANGLE_MULT));
                { let a = Angle::from(angle::DMS::new(dd, mm, ss, neg != 0)); print!(" {}", double_to_hex(a.native_value())); }
            }
            "mxang" => {
                let a = Angle::native(hex_to_double(parts.next().unwrap()));
                let b = Angle::native(hex_to_double(parts.next().unwrap()));
                let k = hex_to_double(parts.next().unwrap());
                let dd = parts.next().unwrap().parse::<u32>().unwrap();
                let mm = parts.next().unwrap().parse::<u32>().unwrap();
                let ss = parts.next().unwrap().parse::<u32>().unwrap();
                let neg = parts.next().unwrap().parse::<i32>().unwrap();
                let d = double_to_hex;
                print!(" {} {}", a.is_positive() as i32, a.is_negative() as i32);
                print!(" {}", d(a.absolute_radians()));
                print!(" {}", d(a.flipped().native_value()));
                { let mut c = a; c.flip(); print!(" {}", d(c.native_value())); }
                print!(" {}", d(a.accurate_half_sin()));
                print!(" {} {} {}", d(a.cos()), d(a.sin()), d(a.tan()));
                print!(" {} {}", d(a.half().native_value()), d(a.hours()));
                print!(" {} {}", d(a.degrees_value()), d(a.radians_value()));
                print!(" {} {}", d((a / k).native_value()), d(a / b));
                print!(" {} {}", d((a * k).native_value()), d((a + b).native_value()));
                print!(" {} {}", d((a - b).native_value()), d((-a).native_value()));
                { let mut c = a; c *= k; print!(" {}", d(c.native_value())); }
                { let mut c = a; c += b; print!(" {}", d(c.native_value())); }
                { let mut c = a; c -= b; print!(" {}", d(c.native_value())); }
                print!(" {} {}", d(Angle::asin(k).native_value()), d(Angle::acos(k).native_value()));
                print!(" {}", d(Angle::from_dms(dd, mm, ss, neg != 0).native_value()));
                print!(" {}", d(Angle::radians(a.native_value()).native_value()));
                print!(" {}", d(Angle::degrees(a.native_value()).native_value()));
                print!(" {}{}{}{}{}{}", (a < b) as i32, (a <= b) as i32, (a > b) as i32, (a >= b) as i32, (a == b) as i32, (a != b) as i32);
                { let (s, c) = a.sin_cos(); print!(" {} {}", d((s as f32) as f64), d((c as f32) as f64)); }
                print!(" {} {}", d(Angle::zero().native_value()), d(Angle::full_circle().native_value()));
                print!(" {} {}", d(Angle::half_circle().native_value()), d(Angle::quarter_circle().native_value()));
                print!(" {} {}", d(a.as_bearing().native_value()), d(a.as_delta().native_value()));
                print!(" {}", d(a.reciprocal().native_value()));
            }
            "mxhist" => {
                let smin: f64 = parts.next().unwrap().parse().unwrap();
                let smax: f64 = parts.next().unwrap().parse().unwrap();
                let _n: i32 = parts.next().unwrap().parse().unwrap();
                let mut hist = Histogram::new();
                hist.reset(smin, smax);
                let dump = |hist: &Histogram| {
                    print!(" |{} {} {} {}", hist.empty() as i32, double_to_hex(hist.get_min_x()), double_to_hex(hist.get_max_x()), double_to_hex(hist.get_max_y()));
                    print!(" {} {} {}", double_to_hex(hist.get_percentile(0.0)), double_to_hex(hist.get_percentile(0.5)), double_to_hex(hist.get_percentile(1.0)));
                    let sl = hist.get_slots();
                    print!(" {}", sl.len());
                    let mut i = 0;
                    while i < sl.len() { print!(" {} {}", double_to_hex(sl[i].x), double_to_hex(sl[i].y)); i += 6; }
                    print!(" {}", double_to_hex(sl[sl.len() - 1].y));
                };
                while let Some(op) = parts.next() {
                    match op {
                        "u" => { let x = hex_to_double(parts.next().unwrap()); hist.update_histogram(x); }
                        "c" => hist.clear(),
                        "r" => { let a: f64 = parts.next().unwrap().parse().unwrap(); let b: f64 = parts.next().unwrap().parse().unwrap(); hist.reset(a, b); }
                        _ => break,
                    }
                    dump(&hist);
                }
            }
            "mxav" => {
                let mut av: AvFilter<10> = AvFilter::new();
                let mut wf: WindowFilter<10> = WindowFilter::new();
                print!(" {} {}", av.capacity(), wf.capacity());
                while let Some(op) = parts.next() {
                    match op {
                        "u" => {
                            let x = hex_to_double(parts.next().unwrap());
                            let r1 = av.update(x);
                            let r2 = wf.update(x);
                            print!(" {}{} {} {}", r1 as i32, r2 as i32, double_to_hex(av.average()), double_to_hex(wf.average()));
                        }
                        "r" => { av.reset(); wf.reset(); print!(" R"); }
                        _ => break,
                    }
                }
            }
            "mxfilt" => {
                let c = hex_to_double(parts.next().unwrap());
                let bes = parts.next().unwrap();
                let mut f = Filter::new();
                let ok = f.design(c, bes == "1");
                print!(" {}", ok as i32);
                if ok {
                    let x = hex_to_double(parts.next().unwrap());
                    print!(" {}", double_to_hex(f.reset(x)));
                    while let Some(s) = parts.next() { print!(" {}", double_to_hex(f.update(hex_to_double(s)))); }
                }
            }
            "mxrot" => {
                let ang = hex_to_double(parts.next().unwrap());
                let px = hex_to_double(parts.next().unwrap());
                let py = hex_to_double(parts.next().unwrap());
                let mul = parts.next().unwrap().parse::<i32>().unwrap();
                let dv = parts.next().unwrap().parse::<i32>().unwrap();
                let x = parts.next().unwrap().parse::<i32>().unwrap();
                let y = parts.next().unwrap().parse::<i32>().unwrap();
                let ry = parts.next().unwrap().parse::<i32>().unwrap();
                let rx = parts.next().unwrap().parse::<i32>().unwrap();
                { let f0 = FastRotation::default(); let p = f0.rotate(DoublePoint2D::new(px, py));
                  print!(" {} {}", double_to_hex(p.x), double_to_hex(p.y));
                  let f1 = FastRotation::new(); let q = f1.rotate(DoublePoint2D::new(px, py));
                  print!(" {} {}", double_to_hex(q.x), double_to_hex(q.y)); }
                { let i0 = FastIntegerRotation::default(); let p = i0.rotate(IntPoint2D::new(x, y)); let r = i0.rotate_raw(IntPoint2D::new(x, y));
                  let i1 = FastIntegerRotation::new(); let q = i1.rotate(IntPoint2D::new(x, y));
                  print!(" {} {} {} {} {} {}", p.x, p.y, r.x, r.y, q.x, q.y); }
                { let mut fi = FastIntegerRotation::from_angle(Angle::native(ang)); fi.scale(mul, dv);
                  let p = fi.rotate(IntPoint2D::new(x, y)); let r = fi.rotate_raw(IntPoint2D::new(x, y));
                  let row = FastRowRotation::new(fi, ry); let w = row.rotate(rx);
                  print!(" {} {} {} {} {} {}", p.x, p.y, r.x, r.y, w.x, w.y);
                  let mut fj = FastIntegerRotation::from_angle(Angle::native(ang)); fj.scale(mul, 1);
                  let pj = fj.rotate(IntPoint2D::new(x, y)); print!(" {} {}", pj.x, pj.y); }
                print!(" {}", compare_squared(x, y, mul * 7 + rx));
            }
            "mxline" => {
                let mut v = [0.0f64; 8];
                for z in v.iter_mut() { *z = hex_to_double(parts.next().unwrap()); }
                let l1 = Line2D::new(DoublePoint2D::new(v[0], v[1]), DoublePoint2D::new(v[2], v[3]));
                let l2 = Line2D::new(DoublePoint2D::new(v[4], v[5]), DoublePoint2D::new(v[6], v[7]));
                print!(" {} {}", double_to_hex(l1.cross_product()), double_to_hex(l2.cross_product()));
            }
            "mxvec" => {
                let x = hex_to_double(parts.next().unwrap());
                let y = hex_to_double(parts.next().unwrap());
                let k = hex_to_double(parts.next().unwrap());
                let v = Vector::new(x, y); print!(" {} {}", double_to_hex(v.x), double_to_hex(v.y));
                let mut w = Vector::from(DoublePoint2D::new(x, y)); w.x += k;
                print!(" {} {}", double_to_hex(w.x), double_to_hex(w.y));
            }
            "mxsun" => {
                let yr = parts.next().unwrap().parse::<u16>().unwrap();
                let mo = parts.next().unwrap().parse::<u8>().unwrap();
                let dy = parts.next().unwrap().parse::<u8>().unwrap();
                let hr = parts.next().unwrap().parse::<u8>().unwrap();
                let mn = parts.next().unwrap().parse::<u8>().unwrap();
                let sc = parts.next().unwrap().parse::<u8>().unwrap();
                let lat: f64 = parts.next().unwrap().parse().unwrap();
                let lon: f64 = parts.next().unwrap().parse().unwrap();
                let tz = parts.next().unwrap().parse::<i16>().unwrap();
                let gp = GeoPoint::new(Angle::degrees(lon), Angle::degrees(lat));
                let dt = BrokenDateTime::new(yr, mo, dy, hr, mn, sc);
                let tzd = RoughTimeDelta::from_minutes(tz);
                let r = calc_sun_times(gp, dt, tzd);
                for v in [r.day_length, r.morning_twilight, r.evening_twilight, r.time_of_noon, r.time_of_sunset, r.time_of_sunrise] {
                    print!(" {}", double_to_hex(v));
                }
                print!(" {}", double_to_hex((r.azimuth.native_value() as f32) as f64));
                print!(" {}", double_to_hex((calc_azimuth(gp, dt, tzd).native_value() as f32) as f64));
            }
            "mxar" => {
                let mut v = [0.0f64; 5];
                for z in v.iter_mut() { *z = hex_to_double(parts.next().unwrap()); }
                let r1 = AngleRange::new(Angle::native(v[0]), Angle::native(v[1]));
                let r2 = AngleRange::new(Angle::native(v[2]), Angle::native(v[3]));
                let val = Angle::native(v[4]);
                print!(" {} {} {}", r1.is_inside_range(&r2) as i32, r2.is_inside_range(&r1) as i32, r1.overlaps(&r2) as i32);
                { let mut c = r1; let e = c.extend(val); print!(" {} {} {}", e as i32, double_to_hex(c.start.native_value()), double_to_hex(c.end.native_value())); }
                { let mut c = r1; let e = c.intersect_with(&r2); print!(" {} {} {}", e as i32, double_to_hex(c.start.native_value()), double_to_hex(c.end.native_value())); }
                print!(" {} {}", double_to_hex(r2.get_length().native_value()), double_to_hex(r2.get_middle().native_value()));
            }
            "mxdwf" => {
                let mut d: DifferentialWindowFilter<10> = DifferentialWindowFilter::new();
                d.clear();
                while let Some(op) = parts.next() {
                    match op {
                        "p" => { let x = hex_to_double(parts.next().unwrap()); let y = hex_to_double(parts.next().unwrap()); d.push(x, y); }
                        "c" => d.clear(),
                        _ => break,
                    }
                    print!(" |{} {}", d.is_empty() as i32, double_to_hex(d.get_delta_x_checked()));
                    if !d.is_empty() {
                        print!(" {} {} {} {}", double_to_hex(d.get_first_x()), double_to_hex(d.get_last_x()), double_to_hex(d.get_delta_x()), double_to_hex(d.get_delta_y()));
                        print!(" {} {}", d.has_enough_data(0.5) as i32, double_to_hex(d.derive_average()));
                    }
                }
            }
            "zfinv" => {
                let kind = parts.next().unwrap().parse::<i32>().unwrap();
                let xmin = hex_to_double(parts.next().unwrap());
                let xmax = hex_to_double(parts.next().unwrap());
                let tol = hex_to_double(parts.next().unwrap());
                let xs = hex_to_double(parts.next().unwrap());
                let mut zf = TestZeroFinder { kind, xmin, xmax, tolerance: tol };
                print!(" {}", double_to_hex(zf.find_zero(xs)));
            }
            "kalmanv" => {
                let va = hex_to_double(parts.next().unwrap());
                let v2 = hex_to_double(parts.next().unwrap());
                let x0 = hex_to_double(parts.next().unwrap());
                let v0 = hex_to_double(parts.next().unwrap());
                let n = parts.next().unwrap().parse::<usize>().unwrap();
                let mut kf = KalmanFilter1d::new(va);
                kf.set_acceleration_variance(v2);
                kf.reset(x0, v0);
                for _ in 0..n {
                    let z = hex_to_double(parts.next().unwrap());
                    let vz = hex_to_double(parts.next().unwrap());
                    let dt = hex_to_double(parts.next().unwrap());
                    kf.update(z, vz, dt);
                    print!(" {} {} {} {} {}", double_to_hex(kf.get_x_abs()), double_to_hex(kf.get_x_vel()),
                        double_to_hex(kf.get_cov_abs_abs()), double_to_hex(kf.get_cov_abs_vel()), double_to_hex(kf.get_cov_vel_vel()));
                }
            }
            "stre" => {
                let mode = parts.next().unwrap().parse::<i32>().unwrap();
                let va = hex_to_double(parts.next().unwrap());
                let x0 = hex_to_double(parts.next().unwrap());
                let n = parts.next().unwrap().parse::<usize>().unwrap();
                let max_dt = if mode == 0 { Duration::ZERO } else { Duration::from_secs(1_000_000_000) };
                let mut st = SelfTimingKalmanFilter1d::new(max_dt, va);
                st.set_acceleration_variance(0.0);
                st.reset(x0, 0.0);
                for _ in 0..n {
                    let z = hex_to_double(parts.next().unwrap());
                    let vz = hex_to_double(parts.next().unwrap());
                    st.update(z, vz);
                    print!(" {} {} {} {} {}", double_to_hex(st.get_x_abs()), double_to_hex(st.get_x_vel()),
                        double_to_hex(st.get_cov_abs_abs()), double_to_hex(st.get_cov_abs_vel()), double_to_hex(st.get_cov_vel_vel()));
                }
            }
            "cmpsq" => {
                let a = parts.next().unwrap().parse::<i32>().unwrap();
                let b = parts.next().unwrap().parse::<i32>().unwrap();
                let c = parts.next().unwrap().parse::<i32>().unwrap();
                print!(" {}", compare_squared(a, b, c));
            }
            _ => {
                print!(" UNBEKANNT");
            }
        }
        println!();
    }
}
