// SPDX-License-Identifier: GPL-2.0-or-later
// Übersetzt aus OpenSoar/XCSoar (Copyright The XCSoar Project)
// Rust-Treiber zu vergleich/drv_k24_ui.cpp (Welle k24): Gesten + Kinetik. Protokoll siehe dort.
use oberflaeche::gesture_manager::{GestureManager, PixelPoint, TrackingGestureManager};
use oberflaeche::kinetic_manager::KineticManager;
use std::fmt::Write as _;
use std::io::{self, BufRead, Write};

fn hx(g: Option<&[u8]>, out: &mut String) {
    match g {
        None => out.push('-'),
        Some(b) => {
            for c in b {
                let _ = write!(out, "{c:02x}");
            }
        }
    }
}

fn num(s: &str) -> i32 {
    s.parse().unwrap_or(0)
}

fn run(t: &[&str]) -> String {
    let mut o = String::new();
    if t.len() < 2 {
        return "BAD".to_string();
    }
    if t[0] == "ui" {
        let tr = t[1] == "t";
        let mut g = GestureManager::new();
        let mut tg = TrackingGestureManager::new();
        for tok in &t[2..] {
            let f: Vec<&str> = tok.split(',').collect();
            match f[0] {
                "S" => {
                    let p = PixelPoint { x: num(f[1]), y: num(f[2]) };
                    let thr = num(f[3]);
                    if tr { tg.start(p, thr) } else { g.start(p, thr) }
                    o.push_str("s ");
                }
                "U" => {
                    let p = PixelPoint { x: num(f[1]), y: num(f[2]) };
                    let r = if tr { tg.update(p) } else { g.update(p) };
                    let _ = write!(o, "{} ", if r { 1 } else { 0 });
                }
                "F" => {
                    if tr { hx(tg.finish(), &mut o) } else { hx(g.finish(), &mut o) }
                    o.push(' ');
                }
                _ => {}
            }
        }
        o.push_str("G=");
        if tr { hx(tg.get_gesture(), &mut o) } else { hx(g.get_gesture(), &mut o) }
        if tr {
            let _ = write!(o, " H{} P{}", if tg.has_points() { 1 } else { 0 }, tg.get_points().len());
            for p in tg.get_points() {
                let _ = write!(o, " {},{}", p.x, p.y);
            }
        }
    } else if t[0] == "kin" {
        let ms: i64 = t[1].parse().unwrap_or(0);
        let mut k = KineticManager::new(ms as f64 / 1000.0);
        for tok in &t[2..] {
            let f: Vec<&str> = tok.split(',').collect();
            if f[0] == "P" {
                let pos = k.get_position(f[1].parse().unwrap_or(0));
                let _ = write!(o, "e{} l{} v{:016x} p{} s{} ", k.end(), k.last(), k.v().to_bits(), pos, if k.is_steady() { 1 } else { 0 });
                continue;
            }
            let now: i64 = f[2].parse().unwrap_or(0);
            let x = num(f[1]);
            match f[0] {
                "D" => {
                    k.mouse_down(x, now);
                    let _ = write!(o, "l{} v{:016x} ", k.last(), k.v().to_bits());
                }
                "M" => {
                    k.mouse_move(x, now);
                    let _ = write!(o, "l{} v{:016x} ", k.last(), k.v().to_bits());
                }
                "U" => {
                    k.mouse_up(x, now);
                    let _ = write!(o, "e{} l{} v{:016x} s{} ", k.end(), k.last(), k.v().to_bits(), if k.is_steady() { 1 } else { 0 });
                }
                _ => {}
            }
        }
    } else {
        return "BAD".to_string();
    }
    o
}

fn main() {
    std::panic::set_hook(Box::new(|_| {}));
    let stdin = io::stdin();
    let mut out = io::BufWriter::new(io::stdout().lock());
    for line in stdin.lock().lines() {
        let line = line.unwrap();
        let t: Vec<&str> = line.split(' ').collect();
        let res = std::panic::catch_unwind(|| run(&t));
        match res {
            Ok(s) => writeln!(out, "{s}").unwrap(),
            Err(_) => writeln!(out, "PANIK").unwrap(),
        }
    }
}
