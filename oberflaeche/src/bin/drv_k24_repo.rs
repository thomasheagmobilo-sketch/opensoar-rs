// SPDX-License-Identifier: GPL-2.0-or-later
// Übersetzt aus OpenSoar/XCSoar (Copyright The XCSoar Project)
// Rust-Treiber zu vergleich/drv_k24_repo.cpp (Welle k24): Repository/Parser + FileRepository.
use oberflaeche::file_repository::{parse_file_repository, FileRepository, NLineReader};
use std::io::{self, BufRead, Write};

fn txt(s: &str) -> Vec<u8> {
    if s == "-" {
        return Vec::new();
    }
    (0..s.len() / 2).map(|i| u8::from_str_radix(&s[2 * i..2 * i + 2], 16).unwrap_or(0)).collect()
}

fn hx(b: &[u8]) -> String {
    if b.is_empty() {
        "-".to_string()
    } else {
        b.iter().map(|c| format!("{c:02x}")).collect()
    }
}

struct MemReader {
    lines: Vec<Vec<u8>>,
    i: usize,
}

impl MemReader {
    fn new(data: &[u8]) -> Self {
        let mut lines = Vec::new();
        let mut p = 0;
        while p < data.len() {
            match data[p..].iter().position(|&c| c == b'\n') {
                None => {
                    lines.push(data[p..].to_vec());
                    break;
                }
                Some(q) => {
                    lines.push(data[p..p + q].to_vec());
                    p += q + 1;
                }
            }
        }
        MemReader { lines, i: 0 }
    }
}

impl NLineReader for MemReader {
    fn read_line(&mut self) -> Option<Vec<u8>> {
        let l = self.lines.get(self.i)?.clone();
        self.i += 1;
        Some(l)
    }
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
        if t[0] == "repo" {
            let mut repo = FileRepository::default();
            let mut r = MemReader::new(&txt(t[1]));
            let ok = parse_file_repository(&mut repo, &mut r);
            let mut o = format!("R{} N{}", ok as i32, repo.files.len());
            for f in &repo.files {
                let h: String = f.sha256_hash.iter().map(|c| format!("{c:02x}")).collect();
                o += &format!(
                    " F{}|{}|{}|{}|{}|{}-{}-{}/{}|{}",
                    hx(&f.name),
                    hx(&f.description),
                    hx(&f.uri),
                    hx(&f.area),
                    f.file_type as u8,
                    f.update_date.year,
                    f.update_date.month,
                    f.update_date.day,
                    f.update_date.day_of_week,
                    h
                );
            }
            for q in &t[2..] {
                match repo.find_by_name(&txt(q)) {
                    None => o += " Q!",
                    Some(f) => o += &format!(" Q{}|{}", hx(&f.name), hx(&f.uri)),
                }
            }
            o
        } else {
            "?".to_string()
        }
        })
        .unwrap_or_else(|_| "PANIK".to_string());
        writeln!(out, "{}", res).unwrap();
    }
}
