// SPDX-License-Identifier: GPL-2.0-or-later
// Übersetzt aus OpenSoar/XCSoar (Copyright The XCSoar Project)
// Rust-Treiber zu vergleich/drv_k4_logger.cpp (gleiches Zeilenprotokoll).
use std::io::{self, BufRead, Write};
use std::path::PathBuf;

use basis_core::TimeStamp;
use basis_core::time::{BrokenDate, BrokenDateTime};
use device_drivers::decl::{Declaration, Waypoint, static_string};
use fluglogger::logger::Logger;
use fluglogger::logger_impl::{LoggerEnv, gps_device_name};
use fluglogger::settings::LoggerSettings;
use geo_core::GeoPoint;
use math_core::Angle;
use nmea::gps_state::MAXSATELLITES;
use nmea::info::NmeaInfo;

fn tmp_dir() -> PathBuf {
    for k in ["OSRS_TMP", "TMPDIR"] {
        if let Ok(t) = std::env::var(k)
            && !t.is_empty()
        {
            return PathBuf::from(t);
        }
    }
    PathBuf::from("/tmp")
}
fn h(s: &str) -> f64 {
    f64::from_bits(u64::from_str_radix(s, 16).unwrap())
}
fn txt(s: &str) -> Vec<u8> {
    if s == "-" {
        return Vec::new();
    }
    (0..s.len() / 2).map(|i| u8::from_str_radix(&s[2 * i..2 * i + 2], 16).unwrap()).collect()
}
fn hx(b: &[u8]) -> String {
    if b.is_empty() {
        return "-".to_string();
    }
    b.iter().map(|c| format!("{:02x}", c)).collect()
}
/// `.c_str()`: bis zum ersten NUL
fn cz(mut v: Vec<u8>) -> Vec<u8> {
    if let Some(p) = v.iter().position(|&c| c == 0) {
        v.truncate(p);
    }
    v
}
fn set_v(v: &mut nmea::validity::Validity, on: &str) {
    if on != "0" {
        v.update(TimeStamp::new(1.0));
    } else {
        v.clear();
    }
}

const NF: usize = 34;

fn make_nmea(f: &[&str], mut o: usize) -> NmeaInfo {
    let mut n = || {
        o += 1;
        f[o - 1]
    };
    let mut b = NmeaInfo::zeroed();
    b.gps.fix_quality = n().parse::<i32>().unwrap() as u8;
    b.gps.satellites_used = n().parse().unwrap();
    set_v(&mut b.gps.satellites_used_available, n());
    b.gps.hdop = h(n());
    set_v(&mut b.location_available, n());
    let lat = h(n());
    let lon = h(n());
    b.location = GeoPoint::new(Angle::degrees(lon), Angle::degrees(lat));
    set_v(&mut b.track_available, n());
    b.track = Angle::degrees(h(n()));
    set_v(&mut b.ground_speed_available, n());
    b.ground_speed = h(n());
    set_v(&mut b.airspeed_available, n());
    b.true_airspeed = h(n());
    b.indicated_airspeed = h(n());
    set_v(&mut b.gps_altitude_available, n());
    b.gps_altitude = h(n());
    set_v(&mut b.baro_altitude_available, n());
    b.baro_altitude = h(n());
    set_v(&mut b.pressure_altitude_available, n());
    b.pressure_altitude = h(n());
    set_v(&mut b.time_available, n());
    let y: u32 = n().parse().unwrap();
    let mo: u32 = n().parse().unwrap();
    let d: u32 = n().parse().unwrap();
    let hh: u32 = n().parse().unwrap();
    let mi: u32 = n().parse().unwrap();
    let ss: u32 = n().parse().unwrap();
    b.date_time_utc = BrokenDateTime::new(y, mo, d, hh, mi, ss);
    set_v(&mut b.engine_noise_level_available, n());
    b.engine_noise_level = n().parse().unwrap();
    let ids: Vec<&str> = n().split(',').collect();
    for i in 0..MAXSATELLITES {
        b.gps.satellite_ids[i] = if i < ids.len() { ids[i].parse().unwrap() } else { 0 };
    }
    set_v(&mut b.alive, n());
    b.gps.real = n() != "0";
    b.time = TimeStamp::new(h(n()));
    set_v(&mut b.gps.satellite_ids_available, n());
    b
}

/// Heutiges UTC-Datum (Tage seit 1970 -> Datum, "civil from days").
fn today_utc() -> (u32, u32, u32) {
    let secs = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).unwrap().as_secs() as i64;
    let z = secs.div_euclid(86400) + 719468;
    let era = z.div_euclid(146097);
    let doe = z.rem_euclid(146097);
    let yoe = (doe - doe / 1460 + doe / 36524 - doe / 146096) / 365;
    let y = yoe + era * 400;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let d = doy - (153 * mp + 2) / 5 + 1;
    let m = if mp < 10 { mp + 3 } else { mp - 9 };
    ((if m <= 2 { y + 1 } else { y }) as u32, m as u32, d as u32)
}

fn repl(s: &[u8], a: &[u8], b: &[u8]) -> Vec<u8> {
    let mut out = Vec::new();
    let mut i = 0;
    while i < s.len() {
        if s[i..].starts_with(a) {
            out.extend_from_slice(b);
            i += a.len();
        } else {
            out.push(s[i]);
            i += 1;
        }
    }
    out
}

fn main() {
    let stdin = io::stdin();
    let stdout = io::stdout();
    let mut so = stdout.lock();
    let (ty, tm, td) = today_utc();
    let today = format!("{:04}-{:02}-{:02}", ty, tm, td).into_bytes();
    let mut counter = 0u32;
    for line in stdin.lock().lines() {
        let line = line.unwrap();
        counter += 1;
        let dir = tmp_dir().join(format!("k4r_{}_{}", std::process::id(), counter));
        let _ = std::fs::create_dir_all(&dir);
        let logs = dir.join("logs");
        let mut env = LoggerEnv { logs_path: logs.clone(), today_utc: BrokenDate::new(ty, tm, td), gps_device_name: Vec::new() };
        let mut lg = Logger::new();
        let mut out = String::new();
        for tok in line.split(' ') {
            if tok.is_empty() {
                continue;
            }
            let f: Vec<&str> = tok.split(':').collect();
            match f[0] {
                "pt" => lg.log_point(&make_nmea(&f, 1)),
                "ev" => lg.impl_mut().log_event(&make_nmea(&f, 1), &cz(txt(f[1 + NF]))),
                "sta" => lg.log_start_event(&make_nmea(&f, 1)),
                "fin" => lg.log_finish_event(&make_nmea(&f, 1)),
                "pev" => lg.log_pilot_event(&make_nmea(&f, 1)),
                "note" => lg.logger_note(&cz(txt(f[1]))),
                "stop" => lg.stop_logger(),
                "block" => {
                    let _ = std::fs::write(&logs, b"x");
                }
                "clear" => lg.clear_buffer(),
                "touch" => {
                    let nm = repl(&txt(f[1]), b"<TODAY>", &today);
                    let _ = std::fs::create_dir_all(&logs);
                    use std::os::unix::ffi::OsStrExt;
                    let _ = std::fs::write(logs.join(std::ffi::OsStr::from_bytes(&nm)), b"x");
                }
                "start" | "gstart" => {
                    let mut o = 1;
                    let info = make_nmea(&f, o);
                    o += NF;
                    let ls = LoggerSettings { logger_id: static_string(&cz(txt(f[o])), 32), ..LoggerSettings::default() };
                    o += 1;
                    let asset = cz(txt(f[o]));
                    o += 1;
                    let port: u32 = f[o].parse().unwrap();
                    o += 1;
                    let drv = static_string(&cz(txt(f[o])), 32);
                    o += 1;
                    let sim = f[o] != "0";
                    o += 1;
                    env.gps_device_name = gps_device_name(sim, port as u8, &drv);
                    let mut decl = Declaration::new();
                    decl.pilot_name = static_string(&cz(txt(f[o])), 64);
                    decl.copilot_name = static_string(&cz(txt(f[o + 1])), 64);
                    decl.aircraft_type = static_string(&cz(txt(f[o + 2])), 32);
                    decl.aircraft_registration = static_string(&cz(txt(f[o + 3])), 32);
                    decl.competition_id = static_string(&cz(txt(f[o + 4])), 8);
                    o += 5;
                    let ntp: usize = f[o].parse().unwrap();
                    o += 1;
                    for _ in 0..ntp {
                        let nm = cz(txt(f[o]));
                        let la = h(f[o + 1]);
                        let lo = h(f[o + 2]);
                        o += 3;
                        decl.append(Waypoint { location: GeoPoint::new(Angle::degrees(lo), Angle::degrees(la)), name: nm, shortname: Vec::new(), elevation: None });
                    }
                    if f[0] == "gstart" {
                        lg.start_logger(&info, &ls, &env, &asset, &decl);
                    } else {
                        lg.impl_mut().start_logger(&info, &ls, &env, &asset, &decl);
                    }
                }
                _ => {}
            }
            out += if lg.is_logger_active() { "1 " } else { "0 " };
        }
        write!(so, "{}", out).unwrap();
        drop(lg);
        let mut names: Vec<Vec<u8>> = Vec::new();
        if let Ok(rd) = std::fs::read_dir(&logs) {
            use std::os::unix::ffi::OsStrExt;
            for e in rd.flatten() {
                let n = e.file_name().as_bytes().to_vec();
                if !n.starts_with(b".") {
                    names.push(n);
                }
            }
        }
        names.sort();
        if logs.is_file() {
            write!(so, "; logs-ist-Datei").unwrap();
            let _ = std::fs::remove_file(&logs);
        }
        for nm in &names {
            use std::os::unix::ffi::OsStrExt;
            let p = logs.join(std::ffi::OsStr::from_bytes(nm));
            let content = std::fs::read(&p).unwrap_or_default();
            write!(so, "; {} {}", hx(&repl(nm, &today, b"<TODAY>")), hx(&content)).unwrap();
            let _ = std::fs::remove_file(&p);
        }
        writeln!(so, " END").unwrap();
        let _ = std::fs::remove_dir(&logs);
        let _ = std::fs::remove_dir(&dir);
    }
}
