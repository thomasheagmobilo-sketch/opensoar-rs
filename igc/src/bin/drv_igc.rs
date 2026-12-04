// SPDX-License-Identifier: GPL-2.0-or-later
// Übersetzt aus OpenSoar/XCSoar (Copyright The XCSoar Project)
// Rust-Treiber zu vergleich/drv_igc.cpp (gleiches Zeilenprotokoll).
use std::io::{self, BufRead, Write};
use std::os::fd::AsRawFd;
use std::path::PathBuf;

/// Temp-Ordner fuer Dateibefehle: OSRS_TMP (Android hat kein /tmp), sonst /tmp
fn tmp_dir() -> PathBuf {
    match std::env::var("OSRS_TMP") {
        Ok(t) if !t.is_empty() => PathBuf::from(t),
        _ => PathBuf::from("/tmp"),
    }
}

use basis_core::time::{BrokenDate, BrokenDateTime, BrokenTime};
use geo_core::GeoPoint;
use igc::generator::{format_igc_location, format_igc_task_timestamp, format_igc_task_turn_point};
use igc::igc_fix::{FixQuality, GpsStateIgc, IgcFix, NmeaInfoIgc};
use igc::igc_parser::*;
use igc::igc_string::copy_igc_string;
use igc::md5::Md5;
use igc::igc_writer::OPENSOAR_VERSION_STRING_OLD;
use igc::{GRecord, IgcDeclarationHeader, IgcDeclarationTurnpoint, IgcExtension, IgcExtensions, IgcHeader, IgcWriter};
use igc::igc_declaration::StaticString256;
use math_core::Angle;

fn h(s: &str) -> f64 {
    f64::from_bits(u64::from_str_radix(s, 16).unwrap())
}
fn d(x: f64) -> String {
    format!("{:016x}", x.to_bits())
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
fn bd(x: &BrokenDate) -> String {
    format!("{} {} {}", x.year, x.month, x.day)
}
fn bt(x: &BrokenTime) -> String {
    format!("{} {} {}", x.hour, x.minute, x.second)
}
fn gp(g: &GeoPoint) -> String {
    format!("{} {}", d(g.latitude.native_value()), d(g.longitude.native_value()))
}
fn geo(lat: f64, lon: f64) -> GeoPoint {
    GeoPoint::new(Angle::degrees(lon), Angle::degrees(lat))
}
fn fix_out(f: &IgcFix) -> String {
    format!(
        "{} {} {} {} {} {} {} {} {} {} {} {} {} {} {}",
        bt(&f.time), gp(&f.location), f.gps_valid as i32, f.gps_altitude, f.pressure_altitude,
        f.enl, f.rpm, f.hdm, f.hdt, f.trm, f.trt, f.gsp, f.ias, f.tas, f.siu
    )
}
/// `c_str()` eines Textarguments: bis zum ersten NUL.
fn on(s: &str) -> bool {
    s != "0"
}

fn make_nmea(f: &[&str], mut o: usize) -> NmeaInfoIgc {
    let mut n = || {
        o += 1;
        f[o - 1]
    };
    let fix_quality = FixQuality::from_u8(n().parse::<i32>().unwrap() as u8);
    let satellites_used: i32 = n().parse().unwrap();
    let satellites_used_available = on(n());
    let hdop = h(n());
    let location_available = on(n());
    let lat = h(n());
    let lon = h(n());
    let track_available = on(n());
    let track = Angle::degrees(h(n()));
    let ground_speed_available = on(n());
    let ground_speed = h(n());
    let airspeed_available = on(n());
    let true_airspeed = h(n());
    let indicated_airspeed = h(n());
    let gps_altitude_available = on(n());
    let gps_altitude = h(n());
    let baro_altitude_available = on(n());
    let baro_altitude = h(n());
    let pressure_altitude_available = on(n());
    let pressure_altitude = h(n());
    let time_available = on(n());
    let y: u32 = n().parse().unwrap();
    let mo: u32 = n().parse().unwrap();
    let dd: u32 = n().parse().unwrap();
    let hh: u32 = n().parse().unwrap();
    let mi: u32 = n().parse().unwrap();
    let ss: u32 = n().parse().unwrap();
    let engine_noise_level_available = on(n());
    let engine_noise_level: u32 = n().parse().unwrap();
    let ids: Vec<&str> = n().split(',').collect();
    let mut satellite_ids = [0i32; GpsStateIgc::MAXSATELLITES];
    for i in 0..GpsStateIgc::MAXSATELLITES {
        satellite_ids[i] = if i < ids.len() { ids[i].parse().unwrap() } else { 0 };
    }
    NmeaInfoIgc {
        gps: GpsStateIgc { fix_quality, satellites_used, satellites_used_available, satellite_ids, hdop },
        location_available,
        location: geo(lat, lon),
        track_available,
        track,
        ground_speed_available,
        ground_speed,
        airspeed_available,
        true_airspeed,
        indicated_airspeed,
        gps_altitude_available,
        gps_altitude,
        baro_altitude_available,
        baro_altitude,
        pressure_altitude,
        pressure_altitude_available,
        time_available,
        date_time_utc: BrokenDateTime::new(y, mo, dd, hh, mi, ss),
        engine_noise_level_available,
        engine_noise_level,
    }
}

fn make_fix(f: &[&str], o: usize) -> IgcFix {
    let mut x = IgcFix::new();
    x.time = BrokenTime::new(f[o].parse().unwrap(), f[o + 1].parse().unwrap(), f[o + 2].parse().unwrap());
    x.location = geo(h(f[o + 3]), h(f[o + 4]));
    x.gps_valid = on(f[o + 5]);
    x.pressure_altitude = f[o + 6].parse().unwrap();
    x.gps_altitude = f[o + 7].parse().unwrap();
    x
}

fn u(s: &str) -> u32 {
    s.parse().unwrap()
}

fn main() {
    let stdin = io::stdin();
    let out = io::stdout();
    let mut out = io::BufWriter::new(out.lock());
    for line in stdin.lock().lines() {
        let line = line.unwrap();
        let t: Vec<&str> = line.split_whitespace().collect();
        if t.is_empty() {
            continue;
        }
        let c = t[0];
        let mut o = format!("{} ", c);
        match c {
            "header" => {
                let mut hd = IgcHeader::zeroed();
                let r = igc_parse_header(&txt(t[1]), &mut hd);
                o += &format!("{} {} {} {}", r as i32, hx(&hd.manufacturer), hx(&hd.id), hd.flight);
            }
            "date" => {
                let mut dt = BrokenDate::invalid();
                let r = igc_parse_date_record(&txt(t[1]), &mut dt);
                o += &format!("{} {}", r as i32, bd(&dt));
            }
            "ext" => {
                let mut e = IgcExtensions::new();
                if t[1] != "0" {
                    e.append(IgcExtension { start: 9, finish: 10, code: *b"ABC\0" });
                }
                let r = igc_parse_extensions(&txt(t[2]), &mut e);
                o += &format!("{} {} {}", r as i32, e.len(), e.is_empty() as i32);
                for x in e.iter() {
                    o += &format!(" {} {} {}", x.start, x.finish, hx(&x.code));
                }
            }
            "loc" => {
                let mut g = geo(1.0, 2.0);
                let r = igc_parse_location(&txt(t[1]), &mut g);
                o += &format!("{} {}", r as i32, gp(&g));
            }
            "time" => {
                let mut x = BrokenTime::new(1, 2, 3);
                let r = igc_parse_time(&txt(t[1]), &mut x);
                o += &format!("{} {}", r as i32, bt(&x));
            }
            "fix" => {
                let mut e = IgcExtensions::new();
                let ri = igc_parse_extensions(&txt(t[1]), &mut e);
                let mut f = IgcFix::new();
                let r = igc_parse_fix(&txt(t[2]), &e, &mut f);
                o += &format!("{} {} {} {}", ri as i32, r as i32, e.len(), fix_out(&f));
            }
            "dechdr" => {
                let mut hd = IgcDeclarationHeader {
                    datetime: BrokenDateTime::invalid(),
                    flight_date: BrokenDate::invalid(),
                    task_id: [b'x'; 4],
                    num_turnpoints: if t.len() > 2 { t[2].parse().unwrap() } else { 7777 },
                    task_name: StaticString256::default(),
                };
                let r = igc_parse_declaration_header(&txt(t[1]), &mut hd);
                o += &format!(
                    "{} {} {} {} {} {} {}",
                    r as i32, bd(&hd.datetime.date), bt(&hd.datetime.time), bd(&hd.flight_date),
                    hx(&hd.task_id), hd.num_turnpoints, hx(&hd.task_name.0)
                );
            }
            "dectp" => {
                let mut tp = IgcDeclarationTurnpoint { location: geo(1.0, 2.0), name: StaticString256::default() };
                let r = igc_parse_declaration_turnpoint(&txt(t[1]), &mut tp);
                o += &format!("{} {} {}", r as i32, gp(&tp.location), hx(&tp.name.0));
            }
            "gts" => {
                let dt = BrokenDateTime::new(u(t[1]), u(t[2]), u(t[3]), u(t[4]), u(t[5]), u(t[6]));
                o += &hx(&format_igc_task_timestamp(&dt, u(t[7])));
            }
            "gloc" => {
                let g = geo(h(t[1]), h(t[2]));
                let mut b = Vec::new();
                format_igc_location(&mut b, &g);
                o += &hx(&b);
            }
            "gtp" => {
                let g = geo(h(t[1]), h(t[2]));
                o += &hx(&format_igc_task_turn_point(64, &g, &txt(t[3])));
            }
            "igcstr" => {
                let s = txt(t[1]);
                let cap: usize = t[2].parse().unwrap();
                let mut buf = vec![0u8; cap];
                let n = copy_igc_string(&mut buf, &s);
                o += &hx(&buf[..n]);
            }
            "grec" => {
                let mut g = GRecord::new();
                g.initialize();
                for x in t[1].split(',') {
                    o += &(g.append_record_to_buffer(&txt(x)) as i32).to_string();
                }
                g.finalize_buffer();
                o += &format!(" {}", g.get_digest());
            }
            "wbroken" => {
                let (r, wr) = io::pipe().unwrap();
                drop(r);
                let path = PathBuf::from(format!("/dev/fd/{}", wr.as_raw_fd()));
                let mut res = String::new();
                let mut signed = false;
                {
                    let mut w = IgcWriter::create(&path).unwrap();
                    for tok in &t[1..] {
                        res += if apply_op(&mut w, tok, &mut signed).is_ok() { "0" } else { "1" };
                    }
                    res += if w.flush().is_ok() { "0" } else { "1" };
                }
                o += &res;
            }
            "wopen" => {
                o += if IgcWriter::create(&PathBuf::from("/nonexistent_covd_dir/x.igc")).is_ok() { "0" } else { "1" };
            }
            "md5" => {
                let s = txt(t[1]);
                let bl: usize = t[2].parse().unwrap();
                let mut m = Md5::new();
                for c in s.chunks(bl) {
                    m.append_slice(c);
                }
                m.finalize();
                o += &m.get_digest();
            }
            "gfile" => {
                let path = tmp_dir().join(format!("drv_igc_rs_g_{}.dat", std::process::id()));
                std::fs::write(&path, txt(t[1])).unwrap();
                o += &gfile_ops(&path, t[2] != "0");
                let _ = std::fs::remove_file(&path);
            }
            "gbig" => {
                let path = tmp_dir().join(format!("drv_igc_rs_b_{}.dat", std::process::id()));
                let mut data = Vec::new();
                if t[3] != "0" {
                    data.extend_from_slice(b"LXCSabc\nGBBBBBBBBBBBBBBBB\n");
                }
                data.extend(std::iter::repeat(b'A').take(t[1].parse().unwrap()));
                if t[2] != "0" {
                    data.extend_from_slice(b"\nGCCCCCCCCCCCCCCCC\n");
                }
                std::fs::write(&path, data).unwrap();
                o += &gfile_ops(&path, false);
                let _ = std::fs::remove_file(&path);
            }
            "gmiss" => o += &gfile_ops(&PathBuf::from("/nonexistent_covd_dir/x.igc"), true),
            "gdir" => o += &gfile_ops(&tmp_dir(), true),
            "gpipe" => {
                let (r, wr) = io::pipe().unwrap();
                drop(r);
                let path = PathBuf::from(format!("/dev/fd/{}", wr.as_raw_fd()));
                let mut g = GRecord::new();
                g.initialize();
                o += if g.append_grecord_to_file(&path).is_ok() { "A:ok" } else { "A:err" };
            }
            "gfilev" => {
                let content = txt(t[1]);
                let path = tmp_dir().join(format!("drv_igc_rs_g{}.igc", std::process::id()));
                std::fs::write(&path, &content).unwrap();
                let ver = |path: &PathBuf| -> String {
                    let mut g = GRecord::new();
                    g.initialize();
                    match g.verify_grecord_in_file(path) { Ok(()) => "ok".to_string(), Err(e) => format!("fehler:{}", e) }
                };
                o += &format!("{} ", ver(&path));
                let r = (|| -> io::Result<()> {
                    let mut g = GRecord::new();
                    g.initialize();
                    g.load_file_to_buffer(&path)?;
                    g.finalize_buffer();
                    g.append_grecord_to_file(&path)
                })();
                if let Err(e) = r { o += &format!("append-fehler:{} ", e); }
                o += &format!("{} ", ver(&path));
                o += &hx(&std::fs::read(&path).unwrap_or_default());
                let _ = std::fs::remove_file(&path);
            }
            "writer" => o += &run_writer(&t),
            "version" => o += &hx(OPENSOAR_VERSION_STRING_OLD),
            _ => o += "UNBEKANNT",
        }
        writeln!(out, "{}", o).unwrap();
    }
}

fn pad_op<W: Write>(w: &mut IgcWriter<W>, mut n: usize) -> io::Result<()> {
    // fuellt den Ausgabepuffer um genau n Byte (Notizzeilen: n_text + 5 Byte)
    if n < 5 {
        return Ok(());
    }
    while n > 260 {
        w.logger_note(&[b'A'; 240])?;
        n -= 245;
    }
    w.logger_note(&vec![b'A'; n - 5])
}

fn apply_op<W: Write>(w: &mut IgcWriter<W>, tok: &str, signed: &mut bool) -> io::Result<()> {
    let f: Vec<&str> = tok.split(':').collect();
    let dt = |o: usize| BrokenDateTime::new(u(f[o]), u(f[o + 1]), u(f[o + 2]), u(f[o + 3]), u(f[o + 4]), u(f[o + 5]));
    match f[0] {
        "hdr" => w.write_header(&dt(1), &txt(f[7]), &txt(f[8]), &txt(f[9]), &txt(f[10]), &txt(f[11]), &txt(f[12]), &txt(f[13]), on(f[14])),
        "sdecl" => w.start_declaration(&dt(1), f[7].parse().unwrap()),
        "adecl" => w.add_declaration(&geo(h(f[1]), h(f[2])), &txt(f[3])),
        "edecl" => w.end_declaration(),
        "note" => w.logger_note(&txt(f[1])),
        "ptfix" => {
            let x = make_fix(&f, 1);
            w.log_point_fix(&x, f[9].parse().unwrap(), f[10].parse().unwrap())
        }
        "evfix" => {
            let x = make_fix(&f, 1);
            w.log_event_fix(&x, f[9].parse().unwrap(), f[10].parse().unwrap(), &txt(f[11]))
        }
        "pt" => {
            let b = make_nmea(&f, 1);
            w.log_point(&b)
        }
        "ev" => {
            let b = make_nmea(&f, 1);
            w.log_event(&b, &txt(f[f.len() - 1]))
        }
        "empf" => w.log_empty_f_record(&BrokenTime::new(u(f[1]), u(f[2]), u(f[3]))),
        "fr" => {
            let v: Vec<&str> = f[4].split(',').collect();
            let mut ids = [0i32; GpsStateIgc::MAXSATELLITES];
            for i in 0..GpsStateIgc::MAXSATELLITES {
                ids[i] = if i < v.len() { v[i].parse().unwrap() } else { 0 };
            }
            w.log_f_record(&BrokenTime::new(u(f[1]), u(f[2]), u(f[3])), &ids)
        }
        "sign" => {
            *signed = true;
            w.sign()
        }
        "pad" => pad_op(w, f[1].parse().unwrap()),
        _ => Ok(()),
    }
}

fn run_writer(t: &[&str]) -> String {
    let path = tmp_dir().join(format!("drv_igc_rs_{}.igc", std::process::id()));
    let mut signed = false;
    {
        let mut w = IgcWriter::create(&path).unwrap();
        for tok in &t[1..] {
            apply_op(&mut w, tok, &mut signed).unwrap();
        }
        w.flush().unwrap();
    }
    let mut res = String::new();
    if !signed {
        let r = (|| -> io::Result<()> {
            let mut g = GRecord::new();
            g.initialize();
            g.load_file_to_buffer(&path)?;
            g.finalize_buffer();
            g.append_grecord_to_file(&path)
        })();
        if let Err(e) = r {
            res += &format!("append-fehler:{} ", e);
        }
    }
    let verdict = {
        let mut g = GRecord::new();
        g.initialize();
        match g.verify_grecord_in_file(&path) {
            Ok(()) => "ok".to_string(),
            Err(e) => format!("fehler:{}", e),
        }
    };
    res += &format!("{} ", verdict);
    let data = std::fs::read(&path).unwrap_or_default();
    res += &hx(&data);
    let _ = std::fs::remove_file(&path);
    res
}

fn gfile_ops(path: &std::path::Path, do_append: bool) -> String {
    let cls = |e: &io::Error| -> &'static str {
        match e.to_string().as_str() {
            "G record too large" => "gross",
            "Invalid G record" => "ungueltig",
            _ => "io",
        }
    };
    let mut r = String::new();
    {
        let mut g = GRecord::new();
        g.initialize();
        match g.load_file_to_buffer(path) {
            Ok(()) => {
                g.finalize_buffer();
                r += &format!("L:{} ", g.get_digest());
            }
            Err(_) => r += "L:err ",
        }
    }
    match GRecord::read_grecord_from_file(path, 129) {
        Ok(v) => r += &format!("R:ok:{} ", hx(&v)),
        Err(e) => r += &format!("R:{} ", cls(&e)),
    }
    let verify = |r: &mut String, tag: &str| {
        let mut g = GRecord::new();
        g.initialize();
        match g.verify_grecord_in_file(path) {
            Ok(()) => *r += &format!("{}:ok ", tag),
            Err(e) => *r += &format!("{}:{} ", tag, cls(&e)),
        }
    };
    verify(&mut r, "V");
    if do_append {
        let mut g = GRecord::new();
        g.initialize();
        r += if g.append_grecord_to_file(path).is_ok() { "A:ok " } else { "A:err " };
        verify(&mut r, "V2");
    }
    r
}
