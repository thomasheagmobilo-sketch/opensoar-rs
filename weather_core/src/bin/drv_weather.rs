// SPDX-License-Identifier: GPL-2.0-or-later
// Übersetzt aus OpenSoar/XCSoar (Copyright The XCSoar Project)
// Rust-Treiber zu vergleich/drv_weather.cpp (gleiches Zeilenprotokoll).
use std::io::{self, BufRead, Write};

use basis_core::units::units::set_config;
use basis_core::{Unit, UnitSetting};
use weather_core::formatter_units::{format_distance, format_distance_smart, format_pressure, format_speed, format_temperature};
use basis_core::AtmosphericPressure;
use weather_core::metar::{Metar, ParsedMetar};
use weather_core::metar_parser;
use weather_core::noaa_formatter;
use weather_core::noaa_store::{Item, NoaaStore};
use weather_core::rasp_store::{RaspStore, MAX_WEATHER_TIMES};
use weather_core::rasp_style::{NUM_COLOR_RAMP_LEVELS, RASP_STYLES};
use weather_core::zip_archive::{stub_last_path, stub_log_count, stub_set_missing, stub_set_names, StubArchive};

fn d(x: f64) -> String {
    if x.is_nan() { "nan".to_string() } else { format!("{:016x}", x.to_bits()) }
}
fn txt(s: &str) -> Vec<u8> {
    if s == "-" {
        return Vec::new();
    }
    (0..s.len() / 2).map(|i| u8::from_str_radix(&s[2 * i..2 * i + 2], 16).unwrap_or(0)).collect()
}
fn hx(b: &[u8]) -> String {
    if b.is_empty() {
        return "-".to_string();
    }
    let mut s = String::with_capacity(b.len() * 2);
    for c in b {
        s.push_str(&format!("{:02x}", c));
    }
    s
}
/// Werte über 300 Bytes: Länge + FNV-1a-64
fn hv(b: &[u8]) -> String {
    if b.len() <= 300 {
        return hx(b);
    }
    let mut hh: u64 = 1469598103934665603;
    for &c in b {
        hh ^= c as u64;
        hh = hh.wrapping_mul(1099511628211);
    }
    format!("L{}:{:016x}", b.len(), hh)
}
fn pstr(p: Option<&str>) -> String {
    match p {
        None => "N".to_string(),
        Some(s) => hv(s.as_bytes()),
    }
}
fn u10(s: &str) -> u32 {
    s.parse::<u32>().unwrap_or(0)
}
fn i10(s: &str) -> i32 {
    s.parse::<i32>().unwrap_or(0)
}

fn dump_parsed(p: &ParsedMetar) -> String {
    let mut o = String::new();
    o += &hx(p.icao_code.c_str());
    o += " ";
    o += &format!("{} {} {} ", p.day_of_month, p.hour, p.minute);
    o += &format!(
        "{}{}{}{}{}{}{} ",
        p.name_available as i32,
        p.qnh_available as i32,
        p.wind_available as i32,
        p.temperatures_available as i32,
        p.visibility_available as i32,
        p.location_available as i32,
        p.cavok as i32
    );
    o += &hx(p.name.c_str());
    o += " ";
    o += &d(p.qnh.get_hecto_pascal());
    o += " ";
    o += &d(p.wind.bearing.native_value());
    o += " ";
    o += &d(p.wind.norm);
    o += " ";
    o += &d(p.temperature);
    o += " ";
    o += &d(p.dew_point);
    o += " ";
    o += &format!("{} ", p.visibility);
    o += &d(p.location.longitude.native_value());
    o += " ";
    o += &d(p.location.latitude.native_value());
    o
}

fn set_names(arg: &str) {
    let v: Vec<Vec<u8>> = if arg == "-" { Vec::new() } else { arg.split(',').map(txt).collect() };
    stub_set_names(v);
}

fn dump_rasp(r: &RaspStore) -> String {
    let mut o = format!("{}", r.get_item_count());
    for i in 0..r.get_item_count() as usize {
        let m = r.get_item_info(i);
        o += &format!(" {}:{}:{}:", hx(m.name.c_str()), pstr(m.label), pstr(m.help));
        for k in 0..24 {
            let mut n = 0u32;
            for b in 0..4 {
                if m.times[4 * k + b] {
                    n |= 1 << b;
                }
            }
            o += &format!("{:x}", n);
        }
    }
    o
}

#[allow(clippy::field_reassign_with_default)] // Ablauf wie C++
fn main() {
    let stdin = io::stdin();
    let stdout = io::stdout();
    let mut out = io::BufWriter::new(stdout.lock());
    let mut line = Vec::new();
    let mut inp = stdin.lock();
    loop {
        line.clear();
        let n = inp.read_until(b'\n', &mut line).unwrap();
        if n == 0 {
            break;
        }
        if line.last() == Some(&b'\n') {
            line.pop();
        }
        let cmdline = String::from_utf8_lossy(&line).to_string();
        let f: Vec<&str> = cmdline.split(' ').collect();
        if f.is_empty() || f[0].is_empty() {
            continue;
        }
        let c = f[0];
        let mut o = format!("{} ", c);
        match c {
            "metar" => {
                let mut m = Metar::default();
                m.clear();
                m.content.assign(&txt(f[1]));
                m.decoded.assign(&txt(f[2]));
                let mut p = ParsedMetar::default();
                let r = metar_parser::parse(&m, &mut p);
                o += &format!("{} ", r as i32);
                o += &dump_parsed(&p);
            }
            "fmt" => {
                let mut u = UnitSetting::defaults();
                u.set_defaults();
                u.distance_unit = Unit::from_u8(i10(f[1]) as u8);
                u.wind_speed_unit = Unit::from_u8(i10(f[2]) as u8);
                u.temperature_unit = Unit::from_u8(i10(f[3]) as u8);
                u.pressure_unit = Unit::from_u8(i10(f[4]) as u8);
                set_config(u);
                let mut it = Item::default();
                it.metar_available = f[5] != "0";
                let pmode = i10(f[6]);
                it.taf_available = f[7] != "0";
                it.metar.content.assign(&txt(f[8]));
                it.metar.decoded.assign(&txt(f[9]));
                it.taf.content.assign(&txt(f[10]));
                if pmode == 1 {
                    it.parsed_metar_available = metar_parser::parse(&it.metar, &mut it.parsed_metar);
                } else if pmode == 2 {
                    metar_parser::parse(&it.metar, &mut it.parsed_metar);
                    it.parsed_metar_available = true;
                } else if pmode == 3 {
                    it.parsed_metar_available = true;
                }
                o += &hv(&noaa_formatter::format(&it));
            }
            "fmtd" | "fmts" | "fmtt" | "fmtp" | "fmtds" => {
                set_config(UnitSetting::defaults());
                let un = Unit::from_u8(i10(f[1]) as u8);
                let v = f64::from_bits(u64::from_str_radix(f[2], 16).unwrap_or(0));
                let inc = f[3] != "0";
                let b = match f[0] {
                    "fmtd" => format_distance(v, un, inc, i10(f[4])),
                    "fmts" => format_speed(v, un, inc, f[4] != "0"),
                    "fmtt" => format_temperature(v, un, inc),
                    "fmtp" => format_pressure(AtmosphericPressure::hecto_pascal(v), un, inc),
                    _ => {
                        let th = |x: &str| f64::from_bits(u64::from_str_radix(x, 16).unwrap_or(0));
                        let (t, r) = format_distance_smart(v, un, inc, th(f[4]), th(f[5]));
                        o += &format!("{} ", r as i32);
                        t
                    }
                };
                o += &hx(&b);
            }
            "store" => {
                let mut st = NoaaStore::new();
                for tok in &f[1..] {
                    let t: Vec<&str> = tok.split(':').collect();
                    let ty = t[0].as_bytes()[0];
                    let a = if t.len() > 1 { t[1] } else { "" };
                    if ty == b'v' {
                        o += &format!("v{}", NoaaStore::is_valid_code(&txt(a)) as i32);
                    } else if ty == b'a' {
                        let code = txt(a);
                        if NoaaStore::is_valid_code(&code) {
                            let i = st.add_station(&code);
                            o += &format!("a{}", i);
                        } else {
                            o += "x";
                        }
                    } else if ty == b'e' {
                        let n = u10(a);
                        if n < st.count() {
                            st.erase(n as usize);
                            o += &format!("e{}", n);
                        } else {
                            o += "x";
                        }
                    }
                    o += " ";
                }
                o += &format!("{}", st.count());
                for i in &st.stations {
                    o += &format!(" {}:{}{}{}", hx(i.get_code_t()), i.metar_available as i32, i.parsed_metar_available as i32, i.taf_available as i32);
                }
            }
            "style" => {
                let i = u10(f[1]) as usize;
                let s = &RASP_STYLES[i];
                o += &format!("{} {} {} ", pstr(s.name), s.height_scale, s.do_water as i32);
                for k in 0..NUM_COLOR_RAMP_LEVELS {
                    let r = &s.color_ramp[k];
                    o += &format!("{}:{}:{}:{} ", r.h, r.color[0], r.color[1], r.color[2]);
                }
            }
            "rasp" => {
                stub_set_missing(f[2] != "0");
                set_names(f[3]);
                let before = stub_log_count();
                let p = txt(f[1]);
                let mut r = RaspStore::new(p);
                r.scan_all::<StubArchive>();
                o += &dump_rasp(&r);
                o += &format!(" log{} {}", stub_log_count() - before, hv(&stub_last_path()));
                stub_set_missing(false);
            }
            "rasp2" => {
                stub_set_missing(false);
                set_names(f[2]);
                let before = stub_log_count();
                let mut r = RaspStore::new(txt(f[1]));
                r.scan_all::<StubArchive>();
                o += &dump_rasp(&r);
                o += " ";
                stub_set_missing(true);
                set_names(f[3]);
                r.scan_all::<StubArchive>();
                o += &dump_rasp(&r);
                o += &format!(" log{}", stub_log_count() - before);
                stub_set_missing(false);
            }
            "rnear" => {
                stub_set_missing(false);
                set_names(f[1]);
                let mut r = RaspStore::new(b"/x".to_vec());
                r.scan_all::<StubArchive>();
                if r.get_item_count() == 0 {
                    o += "0";
                } else {
                    let item = (u10(f[2]) % r.get_item_count()) as usize;
                    let t = (u10(f[3]) as usize) % MAX_WEATHER_TIMES;
                    o += &format!("{} {} {} {} ", r.get_item_count(), item, t, 0);
                    o += &format!("{} ", r.get_nearest_time(item, t));
                    let mut cnt = 0u32;
                    let mut sum = 0u32;
                    r.for_each_time(item, |bt| {
                        cnt += 1;
                        sum = sum.wrapping_mul(31).wrapping_add(bt.hour as u32 * 60 + bt.minute as u32);
                    });
                    o += &format!("{} {}", cnt, sum);
                }
            }
            "tafclear" => {
                use weather_core::metar::Taf;
                let mut t = Taf::default();
                t.last_update.date.year = i10(f[1]) as u16;
                t.last_update.date.month = i10(f[2]) as u8;
                t.last_update.date.day = i10(f[3]) as u8;
                t.last_update.date.day_of_week = i10(f[4]) as i8;
                t.last_update.time.hour = i10(f[5]) as u8;
                t.last_update.time.minute = i10(f[6]) as u8;
                t.last_update.time.second = i10(f[7]) as u8;
                t.content.assign(&txt(f[8]));
                o += &format!("{} {} ", t.content.length(), hv(t.content.c_str()));
                t.clear();
                o += &format!(
                    "{} {} {} {} {} {} {} {} {}",
                    t.last_update.date.year,
                    t.last_update.date.month,
                    t.last_update.date.day,
                    t.last_update.date.day_of_week,
                    t.last_update.time.hour,
                    t.last_update.time.minute,
                    t.last_update.time.second,
                    t.content.length(),
                    hv(t.content.c_str())
                );
            }
            "sstr" => {
                let mut s8 = weather_core::static_string::StaticString::<8>::new();
                s8.set_ascii(&txt(f[1]));
                o += &format!("{} {}", s8.length(), hx(s8.c_str()));
            }
            "rtime" => {
                let t = RaspStore::index_to_time(u10(f[1]));
                o += &format!("{} {} {}", t.hour, t.minute, t.second);
            }
            "rfile" => {
                let p = txt(f[1]);
                match RaspStore::weather_filename(&p, u10(f[2])) {
                    Some(v) => o += &format!("1 {}", hv(&v)),
                    None => o += "0 ",
                }
            }
            _ => {}
        }
        writeln!(out, "{}", o).unwrap();
    }
}
