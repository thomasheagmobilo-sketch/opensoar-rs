// SPDX-License-Identifier: GPL-2.0-or-later
// Übersetzt aus OpenSoar/XCSoar (Copyright The XCSoar Project)
// Rust-Treiber zu vergleich/drv_k25_menudata.cpp (Menu/MenuData.cpp), gleiches Zeilenprotokoll.
use dateileser::treiber::txt;
use eingabe::menu_data::Menu;
use std::io::{self, BufRead, Write};

fn main() {
    let stdin = io::stdin();
    let mut out = io::BufWriter::new(io::stdout());
    for line in stdin.lock().lines() {
        let line = line.unwrap();
        let mut m = Menu::new();
        let mut o = String::new();
        for cmd in line.split_whitespace() {
            let arg = cmd.get(2..).unwrap_or("");
            match cmd.as_bytes()[0] {
                b'c' => {
                    m.clear();
                    o.push_str("C ");
                }
                b'a' => {
                    let p: Vec<&str> = arg.split(':').collect();
                    let label = if p[0] == "N" { None } else { Some(txt(p[0])) };
                    m.add(label.as_deref(), p[1].parse().unwrap(), p[2].parse().unwrap());
                    o.push_str("A ");
                }
                b'f' => o.push_str(&format!("F{} ", m.find_by_event(arg.parse().unwrap()))),
                b'l' => {
                    let it = m.get(arg.parse().unwrap());
                    o.push_str(&format!("L{}/{}/", it.event, it.is_defined() as i32));
                    match &it.label {
                        None => o.push('N'),
                        Some(l) if l.is_empty() => o.push('-'),
                        Some(l) => l.iter().for_each(|c| o.push_str(&format!("{c:02x}"))),
                    }
                    o.push(' ');
                }
                b'd' => o.push_str(&format!("D{} ", m.get(arg.parse().unwrap()).is_dynamic() as i32)),
                _ => {}
            }
        }
        let _ = writeln!(out, "{o}");
    }
}
