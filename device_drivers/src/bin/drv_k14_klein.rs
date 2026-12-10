// SPDX-License-Identifier: GPL-2.0-or-later
// Übersetzt aus OpenSoar/XCSoar (Copyright The XCSoar Project)
// Prüftreiber k14 (klein), Rust-Seite; Zeilenformat siehe vergleich/drv_k14_klein.cpp.
mod k14_common;
use device_drivers::cai_gps_nav::{self, CaiGpsNavDevice};
use device_drivers::vega_volatile::VolatileData;
use k14_common::*;
use std::io::BufRead;

fn main() {
    let stdin = std::io::stdin();
    for line in stdin.lock().lines() {
        let line = line.unwrap();
        let t: Vec<&str> = line.split_whitespace().collect();
        if t.len() < 5 {
            println!("BAD");
            continue;
        }
        let mut port = new_port(t[1], t[3], t[4]);
        let mut env = new_env(t[2]);
        let arg = |k: usize| -> &str { if 5 + k < t.len() { t[5 + k] } else { "0" } };
        let mut res = String::new();
        let mut exc = String::from("-");
        match t[0] {
            "cairegs" => res = format!("{}|{}|{:x}|{}", cai_gps_nav::NAME, cai_gps_nav::DISPLAY_NAME, cai_gps_nav::FLAGS, 1),
            "caien" => {
                let r = CaiGpsNavDevice::new(&mut port).enable_nmea(&mut env);
                match run(r, &mut exc) {
                    Some(v) => res = b(v).to_string(),
                    None => res.push('x'),
                }
            }
            "vegacopy" => {
                let mut v = VolatileData::default();
                v.copy_from(c_strtod(arg(0)), c_strtod(arg(1)), arg(2) != "0");
                res = format!("{},{},{}", v.stf, v.terrain_altitude, v.circling as i32);
            }
            "vegadef" => {
                let v = VolatileData::default();
                res = format!("{},{},{},{},{}", v.mc, v.qnh, v.terrain_altitude, v.stf, v.circling as i32);
            }
            "vegasend" => {
                let v = VolatileData {
                    mc: arg(0).parse().unwrap_or(0),
                    qnh: arg(1).parse().unwrap_or(0),
                    terrain_altitude: arg(2).parse().unwrap_or(0),
                    stf: arg(3).parse().unwrap_or(0),
                    circling: arg(4) != "0",
                };
                match run(v.send_to(&mut port, &mut env), &mut exc) {
                    Some(_) => res = "ok".into(),
                    None => res.push('x'),
                }
            }
            _ => res = "?".into(),
        }
        println!("{}", tail(&res, &exc, &port, &env));
    }
}
