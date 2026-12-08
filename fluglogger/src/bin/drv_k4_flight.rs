// SPDX-License-Identifier: GPL-2.0-or-later
// Übersetzt aus OpenSoar/XCSoar (Copyright The XCSoar Project)
// Rust-Treiber zu vergleich/drv_k4_flight.cpp (gleiches Zeilenprotokoll).
use std::io::{self, BufRead, Write};
use std::path::PathBuf;

use basis_core::TimeStamp;
use basis_core::time::{BrokenDate, BrokenDateTime, BrokenTime};
use device_drivers::decl::{RecordedFlightInfo, RecordedFlightList};
use fluglogger::external_logger::{flight_list_line, get_flight_number, read_igc_meta_data};
use fluglogger::f_record::LoggerFRecord;
use fluglogger::flight_logger::{FlightFlags, FlightLogger};
use fluglogger::flight_parser::{FlightInfo, FlightParser};
use fluglogger::igc_filename::{format_igc_filename, format_igc_filename_long};
use fluglogger::nmea_logger::NmeaLogger;
use fluglogger::settings::LoggerSettings;
use igc::igc_header::IgcHeader;
use nmea::gps_state::{GpsState, MAXSATELLITES};
use nmea::info::NmeaInfo;
use profile_core::line_reader::BufferedReader;

const STAMP: &str = "20000101-000000";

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
fn cz(b: &[u8]) -> Vec<u8> {
    let n = b.iter().position(|&c| c == 0).unwrap_or(b.len());
    b[..n].to_vec()
}
fn set_v(v: &mut nmea::validity::Validity, on: &str) {
    if on != "0" {
        v.update(TimeStamp::new(1.0));
    } else {
        v.clear();
    }
}
fn d3(d: &BrokenDate) -> String {
    format!("{}.{}.{}", d.year, d.month, d.day)
}
fn t3(t: &BrokenTime) -> String {
    format!("{}:{}:{}", t.hour, t.minute, t.second)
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

fn main() {
    let stdin = io::stdin();
    let stdout = io::stdout();
    let mut so = stdout.lock();
    let (ty, tm, td) = today_utc();
    let mut counter = 0u32;
    for line in stdin.lock().lines() {
        let line = line.unwrap();
        counter += 1;
        let dir = tmp_dir().join(format!("k4fr_{}_{}", std::process::id(), counter));
        let _ = std::fs::create_dir_all(&dir);
        let logs = dir.join("logs");
        let flog = dir.join("flug.log");
        let mut out = String::new();
        {
            let mut fl = FlightLogger::new();
            fl.set_path(flog.clone());
            let mut nl = NmeaLogger::new();
            let mut fr = LoggerFRecord::new();
            let mut list = RecordedFlightList::default();
            for tok in line.split(' ') {
                if tok.is_empty() {
                    continue;
                }
                let f: Vec<&str> = tok.split(':').collect();
                match f[0] {
                    "tick" => {
                        let mut b = NmeaInfo::zeroed();
                        b.gps.replay = f[1] != "0";
                        b.gps.simulator = f[2] != "0";
                        set_v(&mut b.time_available, f[3]);
                        let p = |i: usize| -> u32 { f[i].parse().unwrap() };
                        b.date_time_utc = BrokenDateTime::new(p(4), p(5), p(6), p(7), p(8), p(9));
                        b.time = TimeStamp::new(h(f[10]));
                        fl.tick(&b, FlightFlags { flying: f[11] != "0", on_ground: f[12] != "0" });
                    }
                    "flreset" => fl.reset(),
                    "badpath" => fl.set_path(dir.join("nodir").join("flug.log")),
                    "seed" => {
                        use std::io::Write as _;
                        let mut o = std::fs::OpenOptions::new().append(true).create(true).open(&flog).unwrap();
                        o.write_all(&txt(f[1])).unwrap();
                    }
                    "block" => {
                        let _ = std::fs::write(&logs, b"x");
                    }
                    "nenable" => {
                        nl.enable();
                        out += "e ";
                    }
                    "ntoggle" => nl.toggle_enabled(),
                    "nlog" => nl.log(&logs, STAMP, &cz(&txt(f[1]))),
                    "name" => {
                        let p = |i: usize| -> u32 { f[i].parse().unwrap() };
                        let d = BrokenDate::new(p(1), p(2), p(3));
                        let id = cz(&txt(f[5]));
                        let mf = cz(&txt(f[6]));
                        let n = p(7);
                        let b1 = format_igc_filename(&d, p(4) as u8, &id, n);
                        let b2 = format_igc_filename_long(&d, &mf, &id, n);
                        out += &format!("name {} {} ", hx(&cz(&b1)), hx(&cz(&b2)));
                    }
                    "fr" => fr.reset(),
                    "fu" => {
                        let mut g = GpsState::default();
                        set_v(&mut g.satellite_ids_available, f[1]);
                        set_v(&mut g.satellites_used_available, f[2]);
                        g.satellites_used = f[3].parse().unwrap();
                        let ids: Vec<&str> = f[4].split(',').collect();
                        for i in 0..MAXSATELLITES {
                            g.satellite_ids[i] = if i < ids.len() { ids[i].parse().unwrap() } else { 0 };
                        }
                        out += if fr.update(&g, TimeStamp::new(h(f[5])), f[6] != "0") { "F1 " } else { "F0 " };
                    }
                    "defaults" => {
                        let s = LoggerSettings::default();
                        out += &format!(
                            "def {} {} {} {} {} {} ",
                            s.enable_flight_logger as i32,
                            s.enable_nmea_logger as i32,
                            s.time_step_cruise,
                            s.time_step_circling,
                            s.auto_logger as i32,
                            s.crew_mass_template
                        );
                        out += &format!("{} {} {} ", hx(&s.logger_id), hx(&s.pilot_name), hx(&s.copilot_name));
                    }
                    "parse" => {
                        let data = txt(f[1]);
                        let mut parser = FlightParser::new(BufferedReader::new(&data));
                        for _ in 0..300 {
                            let mut fi = FlightInfo {
                                date: BrokenDate::new(0, 0, 0),
                                start_time: BrokenTime::new(0, 0, 0),
                                end_time: BrokenTime::new(0, 0, 0),
                            };
                            let r = parser.read(&mut fi);
                            out += &format!("{} {} {} {} ", if r { "P1" } else { "P0" }, d3(&fi.date), t3(&fi.start_time), t3(&fi.end_time));
                            if !r {
                                break;
                            }
                        }
                    }
                    "meta" => {
                        let mut hd = IgcHeader::zeroed();
                        let mut d = BrokenDate::invalid();
                        if f.len() > 2 {
                            d = BrokenDate::new(f[2].parse().unwrap(), f[3].parse().unwrap(), f[4].parse().unwrap());
                        }
                        let data = if f[1] == "x" { None } else { Some(txt(f[1])) };
                        read_igc_meta_data(data.as_deref(), &mut hd, &mut d, BrokenDate::new(ty, tm, td));
                        let ds = if d.year as u32 == ty && d.month as u32 == tm && d.day as u32 == td { "TODAY".to_string() } else { d3(&d) };
                        out += &format!("meta {} {} {} {} ", hx(&cz(&hd.manufacturer)), hx(&cz(&hd.id)), hd.flight, ds);
                    }
                    "fadd" => {
                        let p = |i: usize| -> u32 { f[i].parse().unwrap() };
                        let mut r = RecordedFlightInfo::new();
                        r.date = BrokenDate::new(p(1), p(2), p(3));
                        r.start_time = BrokenTime::new(p(4), p(5), p(6));
                        r.end_time = BrokenTime::new(p(7), p(8), p(9));
                        if !list.full() {
                            list.append(r);
                        }
                    }
                    "fnum" => {
                        for r in &list.v {
                            out += &format!("n{} {} ", get_flight_number(&list, r), hx(flight_list_line(r).as_bytes()));
                        }
                    }
                    _ => {}
                }
            }
        }
        out += &format!("; flug {}", hx(&std::fs::read(&flog).unwrap_or_default()));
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
            out += "; logs-ist-Datei";
            let _ = std::fs::remove_file(&logs);
        }
        for nm in &names {
            use std::os::unix::ffi::OsStrExt;
            let p = logs.join(std::ffi::OsStr::from_bytes(nm));
            let content = std::fs::read(&p).unwrap_or_default();
            let shown = if nm == format!("{STAMP}.nmea").as_bytes() { "<STAMP>.nmea".to_string() } else { hx(nm) };
            out += &format!("; {} {}", shown, hx(&content));
            let _ = std::fs::remove_file(&p);
        }
        writeln!(so, "{} END", out).unwrap();
        let _ = std::fs::remove_file(&flog);
        let _ = std::fs::remove_dir(&logs);
        let _ = std::fs::remove_dir(&dir);
    }
}
