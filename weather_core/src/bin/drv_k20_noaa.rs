// SPDX-License-Identifier: GPL-2.0-or-later
// Übersetzt aus OpenSoar/XCSoar (Copyright The XCSoar Project)
// Rust-Treiber zu vergleich/drv_k20_noaa.cpp (gleiches Zeilenprotokoll, Welle k20).
use std::collections::HashMap;
use std::io::{self, BufRead, Write};

use weather_core::metar::ParsedMetar;
use weather_core::noaa_store::NoaaStore;
use weather_core::noaa_updater::{update_item, update_store, NoaaFetcher};

fn d(x: f64) -> String {
    if x.is_nan() { "nan".to_string() } else { format!("{:016x}", x.to_bits()) }
}
fn txt(s: &str) -> Vec<u8> {
    if s == "-" || s == "N" {
        return Vec::new();
    }
    (0..s.len() / 2).map(|i| u8::from_str_radix(&s[2 * i..2 * i + 2], 16).unwrap_or(0)).collect()
}
fn hx(b: &[u8]) -> String {
    if b.is_empty() {
        return "-".to_string();
    }
    b.iter().map(|c| format!("{:02x}", c)).collect()
}
/// Werte über 300 Bytes: Länge + FNV-1a-64
fn hv(b: &[u8]) -> String {
    if b.len() <= 300 {
        return hx(b);
    }
    let mut h: u64 = 1469598103934665603;
    for &c in b {
        h ^= c as u64;
        h = h.wrapping_mul(1099511628211);
    }
    format!("L{}:{:016x}", b.len(), h)
}

fn dump_parsed(p: &ParsedMetar) -> String {
    format!(
        "{} {} {} {} {}{}{}{}{}{}{} {} {} {} {} {} {} {} {} {}",
        hx(p.icao_code.c_str()),
        p.day_of_month,
        p.hour,
        p.minute,
        p.name_available as i32,
        p.qnh_available as i32,
        p.wind_available as i32,
        p.temperatures_available as i32,
        p.visibility_available as i32,
        p.location_available as i32,
        p.cavok as i32,
        hx(p.name.c_str()),
        d(p.qnh.get_hecto_pascal()),
        d(p.wind.bearing.native_value()),
        d(p.wind.norm),
        d(p.temperature),
        d(p.dew_point),
        p.visibility,
        d(p.location.longitude.native_value()),
        d(p.location.latitude.native_value())
    )
}

fn dump_dt(t: &basis_core::BrokenDateTime) -> String {
    format!("{}.{}.{}/{}:{}:{}", t.date.year, t.date.month, t.date.day, t.time.hour, t.time.minute, t.time.second)
}

fn dump(st: &NoaaStore) -> String {
    let mut o = String::from(" |");
    for i in &st.stations {
        o += &format!(" [{}:{}{}{}", hx(i.get_code_t()), i.metar_available as i32, i.parsed_metar_available as i32, i.taf_available as i32);
        if i.metar_available {
            o += &format!(" M {} {} {}", dump_dt(&i.metar.last_update), hv(i.metar.content.c_str()), hv(i.metar.decoded.c_str()));
        }
        if i.parsed_metar_available {
            o += &format!(" P {}", dump_parsed(&i.parsed_metar));
        }
        if i.taf_available {
            o += &format!(" T {} {}", dump_dt(&i.taf.last_update), hv(i.taf.content.c_str()));
        }
        o += "]";
    }
    o
}

#[derive(Default)]
struct Net {
    map: HashMap<String, (bool, Vec<u8>)>,
}

impl NoaaFetcher for Net {
    fn get_metar(&mut self, code: &[u8]) -> Option<Vec<u8>> {
        let k = format!("m{}", String::from_utf8_lossy(code));
        match self.map.get(&k) {
            Some((true, b)) => Some(b.clone()),
            _ => None,
        }
    }
    fn get_taf(&mut self, code: &[u8]) -> Option<Vec<u8>> {
        let k = format!("t{}", String::from_utf8_lossy(code));
        match self.map.get(&k) {
            Some((true, b)) => Some(b.clone()),
            _ => None,
        }
    }
}

fn run(line: &str) -> String {
    let mut it = line.split_whitespace();
    it.next();
    let now: i64 = it.next().unwrap().parse().unwrap();
    let prof = it.next().unwrap().to_string();
    let nops: usize = it.next().unwrap().parse().unwrap();
    let mut profile: Option<Vec<u8>> = if prof != "N" { Some(txt(&prof)) } else { None };
    let mut net = Net::default();
    let mut st = NoaaStore::new();
    let mut o = String::new();
    for k in 0..nops {
        let op = it.next().unwrap();
        o += &format!("{}{}", if k > 0 { " # " } else { "" }, op);
        match op {
            "loads" => {
                let h = txt(it.next().unwrap());
                o += &format!(" {}", st.load_from_string(&h) as i32);
            }
            "load" => {
                o += &format!(" {}", st.load_from_profile(profile.as_deref()) as i32);
            }
            "save" => {
                let v = st.save_to_profile();
                o += &format!(" {}", hx(&v));
                profile = Some(v);
            }
            "add" => {
                let c = txt(it.next().unwrap());
                if c.len() == 4 {
                    let mut code = [0u8; 5];
                    code[..4].copy_from_slice(&c);
                    if NoaaStore::is_valid_code(&code) {
                        st.add_station(&code);
                    }
                }
            }
            "net" => {
                let t = it.next().unwrap();
                let c = String::from_utf8_lossy(&txt(it.next().unwrap())).to_string();
                let ok = it.next().unwrap() == "ok";
                let h = txt(it.next().unwrap());
                net.map.insert(format!("{}{}", t, c), (ok, h));
            }
            "upd" => {
                let idx: usize = it.next().unwrap().parse().unwrap();
                let r = match st.stations.get_mut(idx) {
                    Some(item) => update_item(item, &mut net, now),
                    None => false,
                };
                o += &format!(" {}", r as i32);
            }
            "updall" => {
                o += &format!(" {}", update_store(&mut st, &mut net, now) as i32);
            }
            _ => {}
        }
        o += &dump(&st);
    }
    o
}

fn main() {
    let stdin = io::stdin();
    let mut so = io::stdout().lock();
    for line in stdin.lock().lines() {
        let line = line.unwrap();
        match line.split_whitespace().next() {
            None => {
                let _ = writeln!(so);
            }
            Some("noaa") => {
                let _ = writeln!(so, "{}", run(&line));
            }
            Some(_) => {
                let _ = writeln!(so, "?");
            }
        }
    }
}
