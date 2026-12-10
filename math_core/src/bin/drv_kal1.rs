// SPDX-License-Identifier: GPL-2.0-or-later
// Übersetzt aus OpenSoar/XCSoar (Copyright The XCSoar Project)
// kal1: SelfTimingKalmanFilter1d::update_at mit eingespeister Uhr (Gegenstueck zu vergleich/drv_kal1.cpp).

use math_core::*;
use std::io::{self, BufRead};
use std::time::Duration;

fn d2h(x: f64) -> String { format!("{:016x}", x.to_bits()) }
fn h2d(s: &str) -> f64 { f64::from_bits(u64::from_str_radix(s, 16).unwrap()) }

fn main() {
    for line in io::stdin().lock().lines() {
        let line = line.unwrap();
        let mut p = line.split_whitespace();
        let cmd = p.next();
        if cmd == Some("kal2") {
            let va = h2d(p.next().unwrap());
            let n: usize = p.next().unwrap().parse().unwrap();
            let mut kf = KalmanFilter1d::new(va);
            let mut out = String::new();
            for _ in 0..n {
                match p.next().unwrap() {
                    "u" => {
                        let z = h2d(p.next().unwrap());
                        let v = h2d(p.next().unwrap());
                        let dt = h2d(p.next().unwrap());
                        kf.update(z, v, dt);
                    }
                    "r" => { let x = h2d(p.next().unwrap()); let v = h2d(p.next().unwrap()); kf.reset(x, v); }
                    "a" => { let v = h2d(p.next().unwrap()); kf.set_acceleration_variance(v); }
                    _ => {}
                }
                out.push_str(&format!(" {} {} {} {} {}", d2h(kf.get_x_abs()), d2h(kf.get_x_vel()),
                    d2h(kf.get_cov_abs_abs()), d2h(kf.get_cov_abs_vel()), d2h(kf.get_cov_vel_vel())));
            }
            println!("{}", out);
            continue;
        }
        if cmd != Some("kal1") { println!("UNBEKANNT"); continue; }
        let mode: i32 = p.next().unwrap().parse().unwrap();
        let va = h2d(p.next().unwrap());
        let n: usize = p.next().unwrap().parse().unwrap();
        let max_dt = match mode {
            0 => Duration::ZERO,
            1 => Duration::from_secs(1_000_000_000),
            2 => Duration::from_secs(2),
            _ => Duration::from_nanos(i64::MAX as u64),
        };
        let mut st = SelfTimingKalmanFilter1d::new(max_dt, va);
        let mut out = String::new();
        for _ in 0..n {
            match p.next().unwrap() {
                "u" => {
                    let z = h2d(p.next().unwrap());
                    let v = h2d(p.next().unwrap());
                    let t: i128 = p.next().unwrap().parse().unwrap();
                    st.update_at(z, v, t);
                }
                "r" => { let x = h2d(p.next().unwrap()); let v = h2d(p.next().unwrap()); st.reset(x, v); }
                "a" => { let v = h2d(p.next().unwrap()); st.set_acceleration_variance(v); }
                _ => {}
            }
            out.push_str(&format!(" {} {} {} {} {}", d2h(st.get_x_abs()), d2h(st.get_x_vel()),
                d2h(st.get_cov_abs_abs()), d2h(st.get_cov_abs_vel()), d2h(st.get_cov_vel_vel())));
        }
        println!("{}", out);
    }
}
