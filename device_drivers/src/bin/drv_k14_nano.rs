// SPDX-License-Identifier: GPL-2.0-or-later
// Übersetzt aus OpenSoar/XCSoar (Copyright The XCSoar Project)
// Prüftreiber k14 (LXNAV Nano), Rust-Seite; Zeilenformat siehe vergleich/drv_k14_nano.cpp.
mod k14_common;
use basis_core::time::broken_date_time::BrokenDateTime;
use device_drivers::decl::{static_string, Declaration, RecordedFlightInfo, RecordedFlightList, Waypoint};
use device_drivers::{nano_declare, nano_logger};
use geo_core::GeoPoint;
use k14_common::*;
use math_core::Angle;
use std::io::BufRead;

fn tmpname() -> std::path::PathBuf {
    let d = match std::env::var("TMPDIR") {
        Ok(t) if !t.is_empty() => t,
        _ => "/tmp".to_string(),
    };
    std::path::PathBuf::from(format!("{}/k14_nano_out.igc", d))
}

fn dump_list(l: &RecordedFlightList) -> String {
    let mut r = format!(":{}", l.v.len());
    for f in &l.v {
        r.push_str(&format!(
            ";{},{}-{}-{},{}:{}:{},{}:{}:{}",
            hexs(&f.nano_filename[..f.nano_filename.iter().position(|&b| b == 0).unwrap_or(16)]),
            f.date.year,
            f.date.month,
            f.date.day,
            f.start_time.hour,
            f.start_time.minute,
            f.start_time.second,
            f.end_time.hour,
            f.end_time.minute,
            f.end_time.second
        ));
    }
    r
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
        let mut res = String::new();
        let mut exc = String::from("-");
        let op = t[5];
        if op == "decl" && t.len() >= 11 {
            let now: i64 = t[6].parse().unwrap_or(0);
            let mut decl = Declaration::new();
            decl.pilot_name = static_string(&cz(unhex(t[7])), 64);
            decl.copilot_name = static_string(&cz(unhex(t[8])), 64);
            decl.aircraft_type = static_string(&cz(unhex(t[9])), 32);
            decl.aircraft_registration = static_string(&cz(unhex(t[10])), 32);
            decl.competition_id = static_string(&cz(unhex(t[11])), 8);
            for w in &t[12..] {
                let mut f: Vec<&str> = w.split(':').collect();
                while f.len() < 3 {
                    f.push("-");
                }
                let loc = GeoPoint { longitude: Angle::degrees(c_strtod(f[1])), latitude: Angle::degrees(c_strtod(f[0])) };
                decl.append(Waypoint { location: loc, name: cz(unhex(f[2])), shortname: vec![], elevation: None });
            }
            let r = nano_declare::declare_at(&mut port, &decl, &mut env, &BrokenDateTime::from_unix_time(now));
            match run(r, &mut exc) {
                Some(ok) => res = if ok { "D1".into() } else { "D0".into() },
                None => res.push('!'),
            }
        } else if op == "list" {
            let mut list = RecordedFlightList::default();
            let r = nano_logger::read_flight_list(&mut port, &mut list, &mut env);
            match run(r, &mut exc) {
                Some(ok) => res = format!("{}{}", if ok { "L1" } else { "L0" }, dump_list(&list)),
                None => res = format!("L{}!", dump_list(&list)),
            }
        } else if op == "dl" && t.len() >= 8 {
            let ok_path = t[7] == "ok";
            let fn_ = if ok_path { tmpname() } else { std::path::PathBuf::from("/nonexistent_k14/x.igc") };
            let _ = std::fs::remove_file(&fn_);
            let mut fi = RecordedFlightInfo::new();
            let nm = unhex(t[6]);
            let n = nm.len().min(15);
            fi.nano_filename[..n].copy_from_slice(&nm[..n]);
            let r = nano_logger::download_flight(&mut port, &fi, &fn_, &mut env);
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
