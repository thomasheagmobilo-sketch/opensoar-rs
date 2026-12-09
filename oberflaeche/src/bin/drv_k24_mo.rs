// SPDX-License-Identifier: GPL-2.0-or-later
// Übersetzt aus OpenSoar/XCSoar (Copyright The XCSoar Project)
// Rust-Treiber zu vergleich/drv_k24_mo.cpp (Welle k24): Language/MOFile und Language/Table.
//
// Zeilen:  mo <Hex der .mo-Datei | -> {<Hex der Suchtexte | ->}*
//          big <n> <flip 0|1>
//          table
use oberflaeche::language_table::LANGUAGE_TABLE;
use oberflaeche::mo_file::MoFile;
use std::io::{self, BufRead, Write};

fn txt(s: &str) -> Vec<u8> {
    if s == "-" {
        return Vec::new();
    }
    (0..s.len() / 2).map(|i| u8::from_str_radix(&s[2 * i..2 * i + 2], 16).unwrap_or(0)).collect()
}

fn put32(v: &mut [u8], at: usize, x: u32, flip: bool) {
    let x = if flip { x.swap_bytes() } else { x };
    v[at..at + 4].copy_from_slice(&x.to_ne_bytes());
}

fn run(raw: &[u8], queries: &[&str]) -> String {
    let m = MoFile::new(raw);
    let mut o = format!("E{} N{}", m.error() as i32, m.count());
    if m.count() > 0 && m.count() <= 64 {
        for i in 0..m.count() as usize {
            let (a, b) = m.pair(i).unwrap();
            o += &format!(" P{}:{},{},{},{}", i, a.0, a.1, b.0, b.1);
        }
    }
    for q in queries {
        match m.lookup_range(&txt(q)) {
            None => o += " Q!",
            Some((off, len)) => o += &format!(" Q{}:{}", off, len),
        }
    }
    o
}

fn main() {
    std::panic::set_hook(Box::new(|_| {}));
    let stdin = io::stdin();
    let mut out = io::BufWriter::new(io::stdout().lock());
    for line in stdin.lock().lines() {
        let line = line.unwrap();
        if line.is_empty() {
            writeln!(out).unwrap();
            continue;
        }
        let t: Vec<&str> = line.split(' ').collect();
        // Absturz je Zeile abfangen: ein Mutant, der ausserhalb des Slice liest, liefert "PANIK" statt den Lauf abzubrechen
        let res = std::panic::catch_unwind(|| {
        match t[0] {
            "mo" => run(&txt(t[1]), &t[2..]),
            "big" => {
                let n: u32 = t[1].parse().unwrap_or(0);
                let flip = t[2] == "1";
                let size = 28 + 16 * n as usize + 1;
                let mut raw = vec![0u8; size];
                put32(&mut raw, 0, if flip { 0xde120495 } else { 0x950412de }, false);
                put32(&mut raw, 8, n, flip);
                put32(&mut raw, 12, 28, flip);
                put32(&mut raw, 16, 28 + 8 * n, flip);
                for i in 0..2 * n as usize {
                    put32(&mut raw, 28 + 8 * i, 0, flip);
                    put32(&mut raw, 32 + 8 * i, (size - 1) as u32, flip);
                }
                run(&raw, &["-", "61"])
            }
            "table" => {
                let mut o = format!("T{}", LANGUAGE_TABLE.len());
                for e in LANGUAGE_TABLE.iter() {
                    o += &format!(" {};{};{}", e.locale, e.resource, e.name);
                }
                o
            }
            _ => "?".to_string(),
        }
        })
        .unwrap_or_else(|_| "PANIK".to_string());
        writeln!(out, "{}", res).unwrap();
    }
}
