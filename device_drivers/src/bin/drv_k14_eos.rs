// SPDX-License-Identifier: GPL-2.0-or-later
// Übersetzt aus OpenSoar/XCSoar (Copyright The XCSoar Project)
// Prüftreiber k14 (LX Eos/Era), Rust-Seite; Zeilenformat siehe vergleich/drv_k14_eos.cpp.
mod k14_common;
use device_drivers::decl::{static_string, Declaration, RecordedFlightInfo, RecordedFlightList, Shape, Waypoint};
use device_drivers::{lx_eos_declare, lx_eos_download};
use geo_core::GeoPoint;
use k14_common::*;
use math_core::Angle;
use std::io::BufRead;

fn tmpname() -> std::path::PathBuf {
    let d = match std::env::var("TMPDIR") {
        Ok(t) if !t.is_empty() => t,
        _ => "/tmp".to_string(),
    };
    std::path::PathBuf::from(format!("{}/k14_eos_out.igc", d))
}

fn main() {
    let stdin = std::io::stdin();
    for line in stdin.lock().lines() {
        let line = line.unwrap();
        let t: Vec<&str> = line.split_whitespace().collect();
        if t.len() < 6 {
            println!("BAD");
            continue;
        }
        let mut port = new_port(t[1], t[3], t[4]);
        let mut env = new_env(t[2]);
        let mut exc = String::from("-");
        let op = t[5];
        let res: String;
        if op == "edecl" && t.len() >= 10 {
            let mut decl = Declaration::new();
            decl.pilot_name = static_string(&cz(unhex(t[6])), 64);
            decl.aircraft_type = static_string(&cz(unhex(t[7])), 32);
            decl.aircraft_registration = static_string(&cz(unhex(t[8])), 32);
            decl.competition_id = static_string(&cz(unhex(t[9])), 8);
            for w in &t[10..] {
                let mut f: Vec<&str> = w.split(':').collect();
                while f.len() < 6 {
                    f.push("-");
                }
                let loc = GeoPoint { longitude: Angle::degrees(c_strtod(f[1])), latitude: Angle::degrees(c_strtod(f[0])) };
                let elevation = if f[5] != "-" { Some(c_strtod(f[5])) } else { None };
                decl.append(Waypoint { location: loc, name: cz(unhex(f[2])), shortname: vec![], elevation });
                let tp = decl.turnpoints.last_mut().unwrap();
                tp.shape = match f[3].parse::<u32>().unwrap_or(0) {
                    0 => Shape::Cylinder,
                    1 => Shape::Sector,
                    2 => Shape::Line,
                    _ => Shape::DaecKeyhole,
                };
                tp.radius = f[4].parse::<u32>().unwrap_or(0);
            }
            res = if lx_eos_declare::declare(&mut port, &decl, &mut env) { "D1".into() } else { "D0".into() };
        } else if op == "elist" {
            let mut list = RecordedFlightList::default();
            let ok = lx_eos_download::read_flight_list(&mut port, &mut list, &mut env);
            let mut r = format!("{}:{}", if ok { "L1" } else { "L0" }, list.v.len());
            for f in &list.v {
                r.push_str(&format!(
                    ";{},{}-{}-{}/{},{}:{}:{},{}:{}:{},{}",
                    f.lx_eos_flight_id,
                    f.date.year,
                    f.date.month,
                    f.date.day,
                    f.date.day_of_week,
                    f.start_time.hour,
                    f.start_time.minute,
                    f.start_time.second,
                    f.end_time.hour,
                    f.end_time.minute,
                    f.end_time.second,
                    f.lx_eos_file_size
                ));
            }
            res = r;
        } else if op == "edl" && t.len() >= 9 {
            let ok_path = t[8] == "ok";
            let fn_ = if ok_path { tmpname() } else { std::path::PathBuf::from("/nonexistent_k14/x.igc") };
            let _ = std::fs::remove_file(&fn_);
            let mut fi = RecordedFlightInfo::new();
            fi.lx_eos_flight_id = t[6].parse::<u32>().unwrap_or(0) as u16;
            fi.lx_eos_file_size = t[7].parse::<u64>().unwrap_or(0) as u32;
            let r = lx_eos_download::download_flight(&mut port, &fi, &fn_, &mut env);
            let mut tmp = fn_.as_os_str().to_owned();
            tmp.push(".tmp");
            let tmp = std::path::PathBuf::from(tmp);
            let (okv, failed) = match run(r, &mut exc) {
                Some(ok) => (ok, false),
                None => (false, true),
            };
            let c = std::fs::read(&fn_).unwrap_or_default();
            let tail_s = format!(":{}:{}", hexs(&c), if tmp.exists() { "1" } else { "0" });
            res = if failed { format!("W{}!", tail_s) } else { format!("{}{}", if okv { "W1" } else { "W0" }, tail_s) };
            let _ = std::fs::remove_file(&fn_);
            let _ = std::fs::remove_file(&tmp);
        } else {
            res = "BADOP".into();
        }
        println!("{}", tail(&res, &exc, &port, &env));
    }
}
