// SPDX-License-Identifier: GPL-2.0-or-later
// Übersetzt aus OpenSoar/XCSoar (Copyright The XCSoar Project)
// Rust-Treiber zu vergleich/drv_k22_bport.cpp (gleiches Zeilenprotokoll).
use device_drivers::buffered_port::BufferedPort;
use device_drivers::port::{reset_clock, PortError};
use std::cell::Cell;
use std::io::{BufRead, Write};
use std::rc::Rc;

fn main() {
    reset_clock();
    let ret = Rc::new(Cell::new(true));
    let calls = Rc::new(Cell::new(0u32));
    let bytes = Rc::new(Cell::new(0usize));
    let (r2, c2, b2) = (ret.clone(), calls.clone(), bytes.clone());
    let mut p = BufferedPort::new(Box::new(move |s: &[u8]| {
        c2.set(c2.get() + 1);
        b2.set(b2.get() + s.len());
        r2.get()
    }));
    let stdin = std::io::stdin();
    let mut out = std::io::BufWriter::new(std::io::stdout().lock());
    for line in stdin.lock().lines() {
        let line = line.unwrap();
        let mut it = line.split_whitespace();
        let Some(c) = it.next() else { continue };
        let a = it.next().unwrap_or("");
        let before = device_drivers::port::clock_now();
        let res: String = match c {
            "d" => {
                let v: Vec<u8> = if a == "-" { vec![] } else { (0..a.len() / 2).map(|i| u8::from_str_radix(&a[2 * i..2 * i + 2], 16).unwrap_or(0)).collect() };
                format!("D {}", if p.data_received(&v) { 1 } else { 0 })
            }
            "r" => {
                let mut v = vec![0u8; a.parse::<usize>().unwrap_or(0)];
                let n = p.read(&mut v);
                v.truncate(n);
                if v.is_empty() { "R -".to_string() } else { format!("R {}", v.iter().map(|b| format!("{:02x}", b)).collect::<String>()) }
            }
            "w" => match p.wait_read(a.parse::<i64>().unwrap_or(0).saturating_mul(1_000_000)) {
                Ok(()) => "OK".to_string(),
                Err(PortError::Cancelled) => "C".to_string(),
                Err(PortError::Timeout(m)) => format!("T:{}", m),
                Err(PortError::Runtime(m)) => format!("X:{}", m),
            },
            "f" => {
                p.flush();
                "F".to_string()
            }
            "s" => format!("S {}", if p.stop_rx_thread() { 1 } else { 0 }),
            "g" => format!("G {}", if p.start_rx_thread() { 1 } else { 0 }),
            "h" => {
                ret.set(a.parse::<i32>().unwrap_or(0) != 0);
                "H".to_string()
            }
            _ => "?".to_string(),
        };
        let after = device_drivers::port::clock_now();
        let dt = (after - before) / 1_000_000;
        writeln!(out, "{} | avail={} run={} hcalls={} hbytes={} dt={}", res, p.available(), p.is_running() as i32, calls.get(), bytes.get(), dt).unwrap();
        out.flush().unwrap();
    }
}
