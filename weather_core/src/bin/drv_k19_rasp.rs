// SPDX-License-Identifier: GPL-2.0-or-later
// Übersetzt aus OpenSoar/XCSoar (Copyright The XCSoar Project)
// Rust-Treiber zu vergleich/drv_k19_rasp.cpp (gleiches Zeilenprotokoll).
use std::io::{self, BufRead, Write};

use basis_core::BrokenTime;
use geo_core::GeoPoint;
use math_core::Angle;
use weather_core::rasp_cache::{load_configured_rasp, RaspCache, RaspTerrain};
use weather_core::rasp_store::{RaspStore, MAX_WEATHER_TIMES, RASP_FILENAME};
use weather_core::zip_archive::{stub_last_path, stub_log_count, stub_set_missing, stub_set_names, StubArchive};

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
fn set_names(arg: &str) {
    let mut v = Vec::new();
    if arg != "-" {
        for s in arg.split(',') {
            v.push(txt(s));
        }
    }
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

/// Prüfstütze: Karte = Name; Rechteck 0..10 Grad Ost, 40..50 Grad Nord
struct Terrain {
    bad: Vec<Vec<u8>>,
    updates: u32,
    log_errors: u32,
}
impl RaspTerrain for Terrain {
    type Map = Vec<u8>;
    fn load_overview(&mut self, name: &[u8]) -> Result<Vec<u8>, ()> {
        if self.bad.iter().any(|b| b == name) { Err(()) } else { Ok(name.to_vec()) }
    }
    fn update_projection(&mut self, _map: &mut Vec<u8>) {
        self.updates += 1;
    }
    fn map_is_inside(&self, _map: &Vec<u8>, p: GeoPoint) -> bool {
        let lo = p.longitude.degrees_value();
        let la = p.latitude.degrees_value();
        (0.0..10.0).contains(&lo) && (40.0..50.0).contains(&la)
    }
    fn log_load_error(&mut self) {
        self.log_errors += 1;
    }
}

fn main() {
    let stdin = io::stdin();
    let mut out = io::BufWriter::new(io::stdout());
    for line in stdin.lock().lines() {
        let line = line.unwrap();
        let f: Vec<&str> = line.split(' ').collect();
        if f.is_empty() || f[0].is_empty() {
            continue;
        }
        let c = f[0];
        let mut o = format!("{} ", c);
        stub_set_missing(false);
        let log0 = stub_log_count();
        if c == "rc" {
            set_names(f[1]);
            let mut store = RaspStore::new(b"/k19rasp.zip".to_vec());
            store.scan_all::<StubArchive>();
            if store.get_item_count() == 0 {
                o += "0\n";
                out.write_all(o.as_bytes()).unwrap();
                continue;
            }
            let par = f[3].parse::<u32>().unwrap_or(0) % store.get_item_count();
            let mut terrain = Terrain { bad: Vec::new(), updates: 0, log_errors: 0 };
            if f[2] != "-" {
                for s in f[2].split(',') {
                    let idx: u32 = s.parse().unwrap_or(0);
                    let n = store.get_item_info(par as usize).name.c_str().to_vec();
                    terrain.bad.push(RaspStore::weather_filename(&n, idx).unwrap_or_default());
                }
            }
            let mut cache: RaspCache<Terrain> = RaspCache::new(&store, par);
            o += &format!("{} ", cache.get_parameter());
            for op in f[4].split(',') {
                if op.is_empty() {
                    continue;
                }
                let a: Vec<&str> = op[1..].split(':').collect();
                let n0 = || a[0].parse::<i32>().unwrap_or(0);
                let n1 = || a.get(1).map(|x| x.parse::<i32>().unwrap_or(0)).unwrap_or(0);
                match op.as_bytes()[0] {
                    b's' => {
                        cache.set_time(BrokenTime::new(n0() as u32, n1() as u32, 0));
                        o += "s ";
                    }
                    b'r' => {
                        let r = cache.reload::<StubArchive>(BrokenTime::new(n0() as u32, n1() as u32, 0), &mut terrain);
                        if r.is_err() {
                            o += "rX ";
                        } else {
                            match cache.get_map() {
                                None => o += "r:N  ",
                                Some(m) => o += &format!("r:M {} ", hx(m)),
                            }
                        }
                    }
                    b'z' => stub_set_missing(a[0] == "1"),
                    b'i' => {
                        let p = GeoPoint::new(Angle::degrees(n0() as f64 / 10.0), Angle::degrees(n1() as f64 / 10.0));
                        o += &format!("i{} ", cache.is_inside(&terrain, p) as i32);
                    }
                    b'g' => {
                        let t = cache.get_time();
                        o += &format!("t{}:{}:{} ", t.hour, t.minute, t.second);
                    }
                    _ => {}
                }
            }
            o += &format!("{} {}", hx(cache.get_map_name()), hv(cache.get_map_label()));
            o += &format!(" p{} l{} u{}", cache.get_parameter(), terrain.log_errors, terrain.updates);
        } else if c == "cfg" {
            set_names(f[2]);
            stub_set_missing(f[3] != "0");
            let configured = if f[1] == "N" { None } else { Some(txt(f[1])) };
            let r = load_configured_rasp::<StubArchive>(configured, |n| {
                let mut p = b"/k19data/".to_vec();
                p.extend_from_slice(n);
                p
            });
            o += &dump_rasp(&r);
            o += &format!(" l{} {}", stub_log_count() - log0, hv(&stub_last_path()));
            stub_set_missing(false);
        }
        let _ = (MAX_WEATHER_TIMES, RASP_FILENAME);
        o.push('\n');
        out.write_all(o.as_bytes()).unwrap();
    }
}
