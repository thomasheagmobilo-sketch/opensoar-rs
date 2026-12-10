// SPDX-License-Identifier: GPL-2.0-or-later
// Übersetzt aus OpenSoar/XCSoar (Copyright The XCSoar Project)
// Rust-Treiber zu vergleich/drv_k24_misc.cpp (Welle k24): BallastDumpManager + Markers. Protokoll siehe dort.
use basis_core::time::BrokenDateTime;
use engine_glide::glide_solvers::glide_polar::GlidePolar;
use geo_core::GeoPoint;
use math_core::Angle;
use oberflaeche::ballast_dump_manager::BallastDumpManager;
use oberflaeche::markers::mark_location;
use std::fmt::Write as _;
use std::io::{self, BufRead, Write};

fn dbl(h: &str) -> f64 {
    f64::from_bits(u64::from_str_radix(h, 16).unwrap_or(0))
}

fn run(t: &[&str], dir: &std::path::Path) -> String {
    let mut o = String::new();
    if t[0] == "bal" && t.len() >= 7 {
        let mut gp = GlidePolar::new(dbl(t[1]), dbl(t[2]), dbl(t[3]));
        gp.set_reference_mass(dbl(t[4]), false);
        gp.set_ballast_ratio(dbl(t[5]));
        gp.set_wing_area(dbl(t[6]));
        let mut m = BallastDumpManager::new();
        macro_rules! show {
            () => {
                let _ = write!(o, "e{} b{:016x} l{:016x} m{:016x} ", if m.is_enabled() { 1 } else { 0 }, gp.get_ballast().to_bits(), gp.get_ballast_litres().to_bits(), gp.get_total_mass().to_bits());
            };
        }
        for tok in &t[7..] {
            let f: Vec<&str> = tok.split(',').collect();
            match f[0] {
                "A" => {
                    if m.is_enabled() {
                        o.push_str("- ");
                        continue;
                    }
                    m.start(f[1].parse().unwrap_or(0));
                    show!();
                }
                "B" => {
                    if !m.is_enabled() {
                        o.push_str("- ");
                        continue;
                    }
                    m.stop();
                    show!();
                }
                "E" => {
                    m.set_enabled(f[1] == "1", f[2].parse().unwrap_or(0));
                    show!();
                }
                "U" => {
                    if !m.is_enabled() {
                        o.push_str("- ");
                        continue;
                    }
                    let r = m.update(&mut gp, f[2].parse().unwrap_or(0), f[1].parse().unwrap_or(0));
                    let _ = write!(o, "r{} ", if r { 1 } else { 0 });
                    show!();
                }
                _ => {}
            }
        }
    } else if t[0] == "mark" && t.len() >= 9 {
        let marks = dir.join("xcsoar-marks.txt");
        let _ = std::fs::remove_file(&marks);
        let p = |i: usize| t[i].parse::<i64>().unwrap_or(0);
        let bt = BrokenDateTime::from_parts(p(1) as u16, p(2) as u8, p(3) as u8, p(4) as u8, p(5) as u8, p(6) as u8, -1);
        let gpnt = GeoPoint::new(Angle::degrees(dbl(t[7])), Angle::degrees(dbl(t[8])));
        let rep = if t.len() > 9 { p(9) } else { 1 };
        for _ in 0..rep {
            mark_location(dir, &gpnt, &bt);
        }
        match std::fs::read(&marks) {
            Ok(s) if !s.is_empty() => {
                for c in s {
                    let _ = write!(o, "{c:02x}");
                }
            }
            _ => o.push('-'),
        }
    } else {
        return "BAD".to_string();
    }
    o
}

fn main() {
    std::panic::set_hook(Box::new(|_| {}));
    let base = std::env::var("TMPDIR").unwrap_or_else(|_| "/tmp".to_string());
    let dir = std::path::PathBuf::from(format!("{base}/k24_rs_{}", std::process::id()));
    let _ = std::fs::create_dir_all(&dir);
    let stdin = io::stdin();
    let mut out = io::BufWriter::new(io::stdout().lock());
    for line in stdin.lock().lines() {
        let line = line.unwrap();
        let t: Vec<&str> = line.split(' ').collect();
        let res = std::panic::catch_unwind(|| run(&t, &dir));
        match res {
            Ok(s) => writeln!(out, "{s}").unwrap(),
            Err(_) => writeln!(out, "PANIK").unwrap(),
        }
    }
    let _ = std::fs::remove_file(dir.join("xcsoar-marks.txt"));
    let _ = std::fs::remove_dir(&dir);
}
