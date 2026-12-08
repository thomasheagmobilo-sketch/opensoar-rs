// SPDX-License-Identifier: GPL-2.0-or-later
// Übersetzt aus OpenSoar/XCSoar (Copyright The XCSoar Project)
// Prüftreiber k14 (DumpPort), Rust-Seite; Zeilenformat siehe vergleich/drv_k14_dump.cpp.
mod k14_common;
use device_drivers::dump_port::DumpPort;
use device_drivers::port::*;
use k14_common::*;
use std::io::BufRead;
use std::time::Duration;

fn main() {
    let stdin = std::io::stdin();
    for line in stdin.lock().lines() {
        let line = line.unwrap();
        let t: Vec<&str> = line.split_whitespace().collect();
        if t.len() < 5 {
            println!("BAD");
            continue;
        }
        let mut dp = DumpPort::new(new_port(t[1], t[3], t[4]));
        let mut env = new_env(t[2]);
        let mut res = String::new();
        let mut exc = String::from("-");
        for c in &t[5..] {
            if !res.is_empty() {
                res.push(';');
            }
            let num = |off: usize| -> u64 { c[off..].parse().unwrap_or(0) };
            let r: PResult<()> = (|| {
                if c.starts_with('w') && !c.starts_with("wr") && !c.starts_with("wc") {
                    let d = unhex(&c[1..]);
                    let n = dp.write(&d)?;
                    res.push_str(&format!("W{}", n));
                } else if c.starts_with("rd") {
                    let mut buf = vec![0u8; num(2) as usize];
                    let n = dp.read(&mut buf)?;
                    res.push_str(&format!("R{}:{}", n, hexs(&buf[..n])));
                } else if c.starts_with("wr") {
                    dp.wait_read_raw(num(2) as i64 * MS)?;
                    res.push_str("WR");
                } else if *c == "ll" {
                    for _ in 0..3002 {
                        match dp.wait_read_raw(MS) {
                            Err(device_drivers::port::PortError::Timeout(_)) => {}
                            r => r?,
                        }
                    }
                    res.push_str("WL");
                } else if *c == "dr" {
                    res.push_str(if dp.drain() { "D1" } else { "D0" });
                } else if *c == "fl" {
                    dp.flush();
                    res.push_str("FL");
                } else if *c == "gb" {
                    res.push_str(&format!("B{}", dp.get_baudrate()));
                } else if c.starts_with("sb") {
                    dp.set_baudrate(num(2) as u32);
                    res.push_str("SB");
                } else if *c == "sx" {
                    res.push_str(if dp.stop_rx_thread() { "X1" } else { "X0" });
                } else if *c == "st" {
                    res.push_str(if dp.start_rx_thread() { "S1" } else { "S0" });
                } else if *c == "gs" {
                    res.push_str(&format!("GS{}", dp.get_state() as i32));
                } else if *c == "wc" {
                    res.push_str(if dp.wait_connected(&mut env)? { "C1" } else { "C0" });
                } else if *c == "d0" {
                    dp.disable();
                    res.push_str("OFF");
                } else if *c == "ef" {
                    dp.enable_forever();
                    res.push_str("ON");
                } else if c.starts_with("et") {
                    dp.enable_temporarily(Duration::from_millis(num(2)));
                    res.push_str("ET");
                } else if *c == "ie" {
                    res.push_str(if dp.is_enabled() { "E1" } else { "E0" });
                }
                Ok(())
            })();
            if run(r, &mut exc).is_none() {
                res.push('!');
                break;
            }
        }
        let logtxt: String = dp.log.iter().map(|l| format!("{}\n", l)).collect();
        res.push_str(&format!(" LOG:{}", hexs(logtxt.as_bytes())));
        println!("{}", tail(&res, &exc, &dp.port, &env));
    }
}
