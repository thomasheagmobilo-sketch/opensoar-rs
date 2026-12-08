// SPDX-License-Identifier: GPL-2.0-or-later
// Übersetzt aus OpenSoar/XCSoar (Copyright The XCSoar Project)
// Rust-Treiber zu vergleich/drv_k21_queue.cpp (gleiches Zeilenprotokoll).
use eingabe::input_queue::InputQueues;
use std::io::{self, BufRead, Write};

fn main() {
    let stdin = io::stdin();
    let mut out = io::BufWriter::new(io::stdout());
    let mut q = InputQueues::new();
    for line in stdin.lock().lines() {
        let line = line.unwrap();
        let (op, arg) = match line.find(' ') {
            Some(p) => (&line[..p], &line[p + 1..]),
            None => (line.as_str(), ""),
        };
        let n = profile_core::number_parser::parse_unsigned(arg.as_bytes(), 10).0;
        let mut calls = String::new();
        match op {
            "clr" => q.clear_queues(),
            "nmea" => {
                q.process_nmea(n);
            }
            "gce" => {
                q.process_glide_computer(n);
            }
            "do" => {
                let mut g = Vec::new();
                let mut nm = Vec::new();
                // Die Aufrufe beider Arten stehen im Original in der Reihenfolge ihres Auftretens: erst alle GCE, dann alle NMEA
                q.do_queued_events(|id| g.push(id), |id| nm.push(id));
                for id in g {
                    calls.push_str(&format!(" g{}", id as i32));
                }
                for id in nm {
                    calls.push_str(&format!(" n{}", id as i32));
                }
            }
            _ => {}
        }
        let j = |a: &[i32]| a.iter().map(|x| x.to_string()).collect::<Vec<_>>().join(" ");
        let _ = writeln!(out, "Q{} | {} | {}", calls, j(&q.gce_queue), j(&q.nmea_queue));
    }
}
