// SPDX-License-Identifier: GPL-2.0-or-later
// Übersetzt aus OpenSoar/XCSoar (Copyright The XCSoar Project)
// Rust-Treiber zu vergleich/drv_k21_linie.cpp (gleiches Zeilenprotokoll).
use dateileser::treiber::{hx, txt};
use eingabe::line_splitter::PortLineSplitter;
use std::io::{self, BufRead, Write};

fn main() {
    let stdin = io::stdin();
    let mut out = io::BufWriter::new(io::stdout());
    let mut sp = PortLineSplitter::new();
    for line in stdin.lock().lines() {
        let line = line.unwrap();
        if line == "n" {
            sp = PortLineSplitter::new();
            let _ = writeln!(out, "N");
            continue;
        }
        let d = txt(&line[2..]);
        let mut lines: Vec<String> = Vec::new();
        let r = sp.data_received(&d, |l| {
            lines.push(hx(l));
            l.first() != Some(&b'X')
        });
        let _ = writeln!(out, "{} {}", r as i32, if lines.is_empty() { "-".to_string() } else { lines.join(",") });
    }
}
