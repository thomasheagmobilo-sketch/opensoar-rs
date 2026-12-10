// SPDX-License-Identifier: GPL-2.0-or-later
// Übersetzt aus OpenSoar/XCSoar (Copyright The XCSoar Project)
// Rust-Treiber zu vergleich/drv_k22_text.cpp (gleiches Zeilenprotokoll).
use std::io::{self, BufRead, Write};

use basis_core::escape_backslash::unescape_backslash;
use basis_core::system_load::SystemLoad;

fn txt(s: &str) -> Vec<u8> {
    if s == "-" {
        return Vec::new();
    }
    (0..s.len() / 2).map(|i| u8::from_str_radix(&s[2 * i..2 * i + 2], 16).unwrap_or(0)).collect()
}

fn hx(b: &[u8]) -> String {
    if b.is_empty() {
        return "-".to_string();
    }
    b.iter().map(|c| format!("{:02x}", c)).collect()
}

fn main() {
    let dir = std::env::var("TMPDIR").ok().filter(|s| !s.is_empty()).unwrap_or_else(|| "/tmp".to_string());
    let file = format!("{}/k22_stat.{}", dir, std::process::id());
    let mut sl = SystemLoad::new();
    let stdin = io::stdin();
    let mut out = io::BufWriter::new(io::stdout().lock());
    for line in stdin.lock().lines() {
        let line = line.unwrap();
        let mut it = line.split_whitespace();
        let (Some(cmd), Some(arg)) = (it.next(), it.next()) else { continue };
        match cmd {
            "esc" => {
                let r = unescape_backslash(&txt(arg));
                writeln!(out, "{}", hx(&r)).unwrap();
            }
            "load" => {
                let path = if arg == "M" {
                    format!("{}.fehlt", file)
                } else if arg == "D" {
                    dir.clone()
                } else {
                    std::fs::write(&file, txt(arg)).unwrap();
                    file.clone()
                };
                match sl.cpu_from_path(std::path::Path::new(&path)) {
                    Some(p) => writeln!(out, "{}", p).unwrap(),
                    None => writeln!(out, "N").unwrap(),
                }
            }
            _ => {}
        }
    }
    let _ = std::fs::remove_file(&file);
}
