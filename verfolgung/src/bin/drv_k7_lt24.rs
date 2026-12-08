// SPDX-License-Identifier: GPL-2.0-or-later
// Übersetzt aus OpenSoar/XCSoar (Copyright The XCSoar Project)

//! Rust-Treiber k7_lt24 (Gegenstück zu vergleich/drv_k7_lt24.cpp).

use math_core::Angle;
use std::io::{self, BufRead};
use verfolgung::livetrack24::*;

#[path = "../../bin_common/k7.rs"]
mod k7;
use k7::*;

const VERSION: &[u8] = b"7.43-k7";

fn tail(url: Vec<u8>, res: Result<(), Vec<u8>>) -> String {
    match res {
        Ok(()) => format!("{}|ok", hex(&url)),
        Err(e) => format!("{}|err:{}", hex(&url), hex(&e)),
    }
}

fn main() {
    let stdin = io::stdin();
    for line in stdin.lock().lines() {
        let line = line.unwrap();
        let t: Vec<&str> = line.split_whitespace().collect();
        if t.is_empty() {
            continue;
        }
        let out = match t[0] {
            "sid" => format!("{:08x}", generate_session_id(h64(t[1]) as u32 as i32)),
            "sidu" => format!("{:08x}", generate_session_id_with_user(h64(t[1]) as u32 as i32, h64(t[2]) as u32)),
            cmd => {
                let mut c = Client::new();
                c.set_server(&unhex(t[1]));
                let sid = |i: usize| h64(t[i]) as u32;
                match cmd {
                    "login" => {
                        let url = c.login_url(&unhex(t[2]), &unhex(t[3]));
                        match Client::parse_user_id(&unhex(t[4])) {
                            Ok(v) => format!("{}|ok:{}", hex(&url), v),
                            Err(e) => format!("{}|err:{}", hex(&url), hex(e.as_bytes())),
                        }
                    }
                    "start" => {
                        let url = c.start_tracking_url(sid(2), &unhex(t[3]), &unhex(t[4]), atoi(t[5]) as u32, &unhex(t[6]), VERSION);
                        tail(url, Client::parse_send_response(&unhex(t[7])))
                    }
                    "pos" => {
                        let url = c.send_position_url(
                            sid(2),
                            t[3].parse().unwrap(),
                            mkgp(hd(t[4]), hd(t[5])),
                            t[6].parse().unwrap(),
                            t[7].parse().unwrap(),
                            Angle::degrees(hd(t[8])),
                            t[9].parse().unwrap(),
                        );
                        tail(url, Client::parse_send_response(&unhex(t[10])))
                    }
                    "end" => {
                        let url = c.end_tracking_url(sid(2), t[3].parse().unwrap());
                        tail(url, Client::parse_send_response(&unhex(t[4])))
                    }
                    _ => "?".to_string(),
                }
            }
        };
        println!("{}", out);
    }
}
