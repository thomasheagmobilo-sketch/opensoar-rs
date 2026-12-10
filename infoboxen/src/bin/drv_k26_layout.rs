// SPDX-License-Identifier: GPL-2.0-or-later
// Übersetzt aus OpenSoar/XCSoar (Copyright The XCSoar Project)
// Rust-Treiber zu vergleich/drv_k26_layout.cpp (InfoBoxes/InfoBoxLayout.cpp).
use infoboxen::layout::{calculate, get_border, PixelRect};
use std::io::{BufRead, Write};

fn main() {
    let stdin = std::io::stdin();
    let mut out = std::io::BufWriter::new(std::io::stdout().lock());
    for line in stdin.lock().lines() {
        let line = line.unwrap();
        let t: Vec<&str> = line.split_whitespace().collect();
        if t.is_empty() {
            continue;
        }
        match t[0] {
            "L" => {
                let n: Vec<i64> = t[1..6].iter().map(|x| x.parse().unwrap()).collect();
                let rc = PixelRect::new(n[0] as i32, n[1] as i32, n[2] as i32, n[3] as i32);
                let l = calculate(rc, n[4] as u8);
                write!(
                    out,
                    "{} {} {} {} {} {} {} {} {} {} {} {} {}",
                    l.geometry as u8 as i32,
                    i32::from(l.landscape),
                    l.control_width,
                    l.control_height,
                    l.count,
                    l.vario.left,
                    l.vario.top,
                    l.vario.right,
                    l.vario.bottom,
                    l.remaining.left,
                    l.remaining.top,
                    l.remaining.right,
                    l.remaining.bottom
                )
                .unwrap();
                for p in &l.positions[..l.count as usize] {
                    write!(out, " {},{},{},{}", p.left, p.top, p.right, p.bottom).unwrap();
                }
                writeln!(out, " {}", i32::from(l.has_vario())).unwrap();
            }
            "B" => {
                let g: i64 = t[1].parse().unwrap();
                let q: i64 = t[2].parse().unwrap();
                let i: u32 = t[3].parse().unwrap();
                writeln!(out, "{}", get_border(g as u8, q != 0, i)).unwrap();
            }
            _ => {
                writeln!(out, "FEHLER Op {}", t[0]).unwrap();
                return;
            }
        }
    }
}
