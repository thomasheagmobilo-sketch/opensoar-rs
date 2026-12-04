// SPDX-License-Identifier: GPL-2.0-or-later
// Übersetzt aus OpenSoar/XCSoar (Copyright The XCSoar Project)
// Rust-Treiber zu vergleich/drv_profile.cpp (gleiches Zeilenprotokoll).
use std::fs;
use std::io::{self, Read, Write};
use std::path::PathBuf;

use geo_core::GeoPoint;
use math_core::Angle;
use profile_core::cstr::*;
use profile_core::file::{load_file, save_file};
use profile_core::key_value_file::{kv_write, KeyValueFileReader};
use profile_core::line_reader::BufferedReader;
use profile_core::local_path::*;
use profile_core::number_parser::*;
use profile_core::truncate_string::{copy_truncate_string, copy_truncate_string_chars};
use profile_core::utf8::*;
use profile_core::profile_current as cur;
use profile_core::ProfileMap;

fn h(s: &str) -> f64 {
    f64::from_bits(u64::from_str_radix(s, 16).unwrap())
}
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
fn num<T: std::str::FromStr + Default>(s: &str) -> T {
    s.parse::<T>().unwrap_or_default()
}
/// strtol(.., 10) auf Text-Zahlen des Treibers (nur Dezimal, mit Vorzeichen)
fn l10(s: &str) -> i64 {
    strtol(s.as_bytes(), 0, 10).0
}
fn ul10(s: &str) -> u64 {
    strtoul(s.as_bytes(), 0, 10).0
}
fn dump(m: &ProfileMap) -> String {
    let mut o = format!("{}", m.len());
    for (k, v) in m.iter() {
        o += &format!(" {} {}", hv(k), hv(v));
    }
    o
}
fn pp(p: &Option<Vec<u8>>) -> String {
    match p {
        None => "N".to_string(),
        Some(v) => hv(v),
    }
}
fn sg(v: i32) -> i32 {
    v.signum()
}
fn geo(lon: f64, lat: f64) -> GeoPoint {
    GeoPoint::new(Angle::degrees(lon), Angle::degrees(lat))
}

struct Scratch {
    dir: PathBuf,
}
impl Scratch {
    fn path(&self, n: &str) -> Vec<u8> {
        use std::os::unix::ffi::OsStrExt;
        self.dir.join(n).as_os_str().as_bytes().to_vec()
    }
    fn p(&self, n: &str) -> PathBuf {
        self.dir.join(n)
    }
}

fn buf_x(n: usize) -> Vec<u8> {
    vec![b'X'; n]
}

fn main() {
    let dir = match std::env::var("PROFILE_DRV_DIR") {
        Ok(v) if !v.is_empty() => PathBuf::from(v),
        _ => {
            let base = if std::path::Path::new("/data/local/tmp/osrs").exists() { "/data/local/tmp/osrs" } else { "/tmp" };
            PathBuf::from(format!("{}/profile_drv_{}", base, std::process::id()))
        }
    };
    let _ = fs::create_dir_all(&dir);
    let sc = Scratch { dir };
    set_single_data_path(b"/pd");
    let mut input = Vec::new();
    io::stdin().lock().read_to_end(&mut input).unwrap();
    let out = io::stdout();
    let mut out = io::BufWriter::new(out.lock());
    for raw in input.split(|&c| c == b'\n') {
        let line = String::from_utf8_lossy(raw).to_string();
        let f: Vec<&str> = line.split(' ').collect();
        if f.is_empty() || f[0].is_empty() {
            continue;
        }
        let c = f[0];
        let mut o = format!("{} ", c);
        match c {
            "load" => {
                fs::write(sc.p("a.dat"), txt(f[1])).unwrap();
                let mut m = ProfileMap::new();
                match load_file(&mut m, &sc.path("a.dat")) {
                    Ok(()) => o += &format!("ok {} {}", dump(&m), m.is_modified() as i32),
                    Err(_) => o += "err",
                }
            }
            "loadx" => {
                let lp = sc.p("lx.dat");
                let _ = fs::remove_dir(&lp);
                let _ = fs::remove_file(&lp);
                if f[1] == "1" {
                    let _ = fs::create_dir(&lp);
                }
                let mut m = ProfileMap::new();
                match load_file(&mut m, &sc.path("lx.dat")) {
                    Ok(()) => o += &format!("ok {}", dump(&m)),
                    Err(_) => o += "err",
                }
                let _ = fs::remove_dir(&lp);
            }
            "getall" => {
                fs::write(sc.p("a.dat"), txt(f[1])).unwrap();
                let mut m = ProfileMap::new();
                if load_file(&mut m, &sc.path("a.dat")).is_err() {
                    o += "err";
                } else {
                    let key = txt(f[2]);
                    let bs: usize = num(f[3]);
                    let k = key.as_slice();
                    let r = m.get_int(k);
                    o += &format!("i{}:{} ", r.is_some() as i32, r.unwrap_or(0));
                    let r = m.get_short(k);
                    o += &format!("s{}:{} ", r.is_some() as i32, r.unwrap_or(0));
                    let r = m.get_bool(k);
                    o += &format!("b{}:{} ", r.is_some() as i32, r.unwrap_or(false) as i32);
                    let r = m.get_unsigned(k);
                    o += &format!("u{}:{} ", r.is_some() as i32, r.unwrap_or(0));
                    let r = m.get_u16(k);
                    o += &format!("w{}:{} ", r.is_some() as i32, r.unwrap_or(0));
                    let r = m.get_u8(k);
                    o += &format!("y{}:{} ", r.is_some() as i32, r.unwrap_or(0));
                    let r = m.get_double(k);
                    o += &format!("d{}:{} ", r.is_some() as i32, d(r.unwrap_or(0.0)));
                    let mut buf = buf_x(bs);
                    let r = m.get_buf(k, &mut buf);
                    o += &format!("t{}:{} ", r as i32, hv(&buf));
                    let r = m.get_enum(k);
                    o += &format!("e{}:{} ", r.is_some() as i32, r.unwrap_or(0));
                    let g0 = geo(7.0, 8.0);
                    let (ok, g) = match m.get_geo_point(k) {
                        Some(g) => (1, g),
                        None => (0, g0),
                    };
                    o += &format!("g{}:{}:{} ", ok, d(g.longitude.native_value()), d(g.latitude.native_value()));
                    o += &format!("p:{} ", pp(&m.get_path(k)));
                    o += &format!("q:{} ", pp(&m.get_path_base(k)));
                    let pv = if f[4] == "N" { None } else { Some(txt(f[4])) };
                    o += &format!("r:{}", m.get_path_is_equal(k, pv.as_deref()) as i32);
                }
            }
            "set" => {
                fs::write(sc.p("a.dat"), txt(f[1])).unwrap();
                let mut m = ProfileMap::new();
                let mut bad = false;
                if f[1] != "-" && load_file(&mut m, &sc.path("a.dat")).is_err() {
                    o += "err";
                    bad = true;
                }
                if !bad {
                    for tok in &f[2..] {
                        let t: Vec<&str> = tok.split(':').collect();
                        let ty = t[0].as_bytes()[0];
                        let key = if t.len() > 1 { txt(t[1]) } else { Vec::new() };
                        let a = if t.len() > 2 { t[2] } else { "" };
                        let k = key.as_slice();
                        match ty {
                            b's' => m.set(k, &txt(a)),
                            b'i' => m.set_int(k, l10(a) as i32),
                            b'l' => m.set_long(k, l10(a)),
                            b'u' => m.set_unsigned(k, ul10(a) as u32),
                            b'b' => m.set_bool(k, a != "0"),
                            b'd' => m.set_double(k, h(a)),
                            b'e' => m.set_enum(k, l10(a) as i32),
                            b'g' => m.set_geo_point(k, &geo(h(t[3]), h(a))),
                            b'p' => {
                                if a == "N" {
                                    m.set_path(k, None)
                                } else {
                                    m.set_path(k, Some(&txt(a)))
                                }
                            }
                            b'r' => m.remove(k),
                            b'm' => m.set_modified(k != b"0" && !k.is_empty()),
                            _ => {}
                        }
                        o += &format!("{}", m.is_modified() as i32);
                    }
                    o += " ";
                    match save_file(&mut m, &sc.path("b.dat")) {
                        Ok(()) => o += &format!("ok {} {}", m.is_modified() as i32, hv(&fs::read(sc.p("b.dat")).unwrap_or_default())),
                        Err(_) => o += "err",
                    }
                }
            }
            "round" => {
                fs::write(sc.p("a.dat"), txt(f[1])).unwrap();
                let mut m = ProfileMap::new();
                if load_file(&mut m, &sc.path("a.dat")).is_err() || save_file(&mut m, &sc.path("b.dat")).is_err() {
                    o += "err";
                } else {
                    o += &format!("{} ", hv(&fs::read(sc.p("b.dat")).unwrap_or_default()));
                    let mut m2 = ProfileMap::new();
                    if load_file(&mut m2, &sc.path("b.dat")).is_err() {
                        o += "err2";
                    } else {
                        o += &dump(&m2);
                    }
                }
            }
            "lines" => {
                let data = txt(f[1]);
                let mut r = BufferedReader::new(&data);
                let mut v = Vec::new();
                while let Some(l) = r.read_line() {
                    v.push(c_str(&l).to_vec());
                }
                o += &format!("{}", v.len());
                for x in &v {
                    o += &format!(" {}", hv(x));
                }
            }
            "kvread" => {
                let data = txt(f[1]);
                let split: u8 = ul10(f[2]) as u8;
                let mut r = BufferedReader::new(&data);
                let mut kv = KeyValueFileReader::new(&mut r);
                let mut v = Vec::new();
                while let Some(p) = kv.read(split) {
                    v.push(p);
                }
                o += &format!("{}", v.len());
                for p in &v {
                    o += &format!(" {} {}", hv(&p.key), hv(&p.value));
                }
            }
            "kvw" => {
                let mut b = Vec::new();
                kv_write(&mut b, &txt(f[1]), &txt(f[2]));
                o += &hv(&b);
            }
            "glob" => {
                for tok in &f[1..] {
                    let t: Vec<&str> = tok.split(':').collect();
                    let ty = t[0].as_bytes()[0];
                    let key = if t.len() > 1 { txt(t[1]) } else { Vec::new() };
                    let k = key.as_slice();
                    match ty {
                        b's' => cur::set(k, &txt(t[2])),
                        b'i' => cur::set_int(k, l10(t[2]) as i32),
                        b'b' => cur::set_bool(k, t[2] != "0"),
                        b'd' => cur::set_double(k, h(t[2])),
                        b'm' => cur::MAP.with_borrow_mut(|m| m.set_modified(t[1] != "0")),
                        b'v' => cur::DEVICE_PORTS.with_borrow_mut(|m| m.set_modified(t[1] != "0")),
                        b'S' => cur::set_modified(t[1] != "0"),
                        b'l' => cur::set_long(k, l10(t[2])),
                        b'u' => cur::set_unsigned(k, ul10(t[2]) as u32),
                        b'e' => cur::set_enum(k, l10(t[2]) as i32),
                        b'A' => {
                            let bs: usize = t[2].parse().unwrap_or(1);
                            let ob = |r: bool| r as i32;
                            let mut q = String::from("[");
                            let v = cur::get_int(k);
                            q += &format!("i{}:{} ", ob(v.is_some()), v.unwrap_or(0));
                            let v = cur::get_short(k);
                            q += &format!("s{}:{} ", ob(v.is_some()), v.unwrap_or(0));
                            let v = cur::get_bool(k);
                            q += &format!("b{}:{} ", ob(v.is_some()), v.unwrap_or(false) as i32);
                            let v = cur::get_unsigned(k);
                            q += &format!("u{}:{} ", ob(v.is_some()), v.unwrap_or(0));
                            let v = cur::get_u16(k);
                            q += &format!("w{}:{} ", ob(v.is_some()), v.unwrap_or(0));
                            let v = cur::get_u8(k);
                            q += &format!("y{}:{} ", ob(v.is_some()), v.unwrap_or(0));
                            let v = cur::get_double(k);
                            q += &format!("d{}:{} ", ob(v.is_some()), d(v.unwrap_or(0.0)));
                            let mut buf = vec![b'X'; bs];
                            let r = cur::get_buf(k, &mut buf);
                            q += &format!("t{}:{} ", ob(r), hv(&buf));
                            let v = cur::get_enum(k);
                            q += &format!("e{}:{}]", ob(v.is_some()), v.unwrap_or(0));
                            o += &q;
                        }
                        b'x' => o += &format!("[x{}]", cur::exists(k) as i32),
                        b'C' => cur::clear(),
                        b'g' => {
                            let r = cur::get_or(k, Some(b"dflt")).unwrap();
                            o += &format!("[{}]", hv(&r));
                        }
                        _ => {}
                    }
                    o += &format!(
                        "{}{}{}",
                        cur::is_modified() as i32,
                        cur::MAP.with_borrow(|m| m.is_modified()) as i32,
                        cur::DEVICE_PORTS.with_borrow(|m| m.is_modified()) as i32
                    );
                }
            }
            "glob2" => {
                for tok in &f[1..] {
                    let t: Vec<&str> = tok.split(':').collect();
                    let ty = t[0];
                    let key = txt(t[1]);
                    let k = key.as_slice();
                    match ty {
                        "gi" => { let v = cur::get_int(k); o += &format!("[i{},{}]", v.is_some() as i32, v.unwrap_or(-77)); }
                        "gs" => { let v = cur::get_short(k); o += &format!("[s{},{}]", v.is_some() as i32, v.unwrap_or(-77)); }
                        "gb" => { let v = cur::get_bool(k); o += &format!("[b{},{}]", v.is_some() as i32, v.unwrap_or(false) as i32); }
                        "gu" => { let v = cur::get_unsigned(k); o += &format!("[u{},{}]", v.is_some() as i32, v.unwrap_or(77)); }
                        "g16" => { let v = cur::get_u16(k); o += &format!("[w{},{}]", v.is_some() as i32, v.unwrap_or(77)); }
                        "g8" => { let v = cur::get_u8(k); o += &format!("[y{},{}]", v.is_some() as i32, v.unwrap_or(77)); }
                        "gd" => { let v = cur::get_double(k); o += &format!("[d{},{:016x}]", v.is_some() as i32, v.unwrap_or(-77.5).to_bits()); }
                        "gk" => {
                            let cap: usize = t[2].parse().unwrap();
                            let mut buf = vec![b'Z'; cap + 1];
                            let r = cur::get_buf(k, &mut buf[..cap]);
                            let n = buf.iter().position(|&b| b == 0).unwrap_or(buf.len());
                            o += &format!("[k{},{}]", r as i32, hv(&buf[..n]));
                        }
                        "ge" => { let v = cur::get_enum(k); o += &format!("[e{},{}]", v.is_some() as i32, v.unwrap_or(-77)); }
                        "sl" => cur::set_long(k, l10(t[2])),
                        "su" => cur::set_unsigned(k, t[2].parse::<u64>().unwrap() as u32),
                        "se" => cur::set_enum(k, l10(t[2]) as i32),
                        "si" => cur::set_int(k, l10(t[2]) as i32),
                        "sd" => cur::set_double(k, h(t[2])),
                        "ss" => cur::set(k, &txt(t[2])),
                        _ => {}
                    }
                }
            }
            "lpath" => {
                let a = if f.len() > 2 { txt(f[2]) } else { Vec::new() };
                let st = |p: Vec<u8>| Some(p);
                match f[1] {
                    "setp" => {
                        if !a.is_empty() {
                            set_primary_data_path(&a);
                        }
                        o += &format!("{} {}", hv(&get_primary_data_path()), hv(&get_cache_path()));
                    }
                    "sets" => {
                        if !a.is_empty() {
                            set_single_data_path(&a);
                        }
                        o += &format!("{} {}", hv(&get_primary_data_path()), hv(&get_cache_path()));
                    }
                    "deinit0" => { deinitialise_data_path(); o += &pp(&Some(get_cache_path())); }  // covb-Fassung (ohne Neusetzen von /pd)
                    "expand" => o += &pp(&st(expand_local_path(&a))),
                    "contract" => o += &pp(&contract_local_path(&a)),
                    "local" => o += &pp(&st(local_path(&a))),
                    "relative" => o += &pp(&relative_path(&a)),
                    "deinit" => {
                        deinitialise_data_path();
                        set_single_data_path(b"/pd");
                        o += &format!("{} {}", hv(&get_primary_data_path()), hv(&get_cache_path()));
                    }
                    "base" => o += &pp(&path_get_base(&a)),
                    "plus" => o += &pp(&st(path_plus(&a, &txt(f[3])))),
                    _ => {}
                }
            }
            "brd" => {
                fs::write(sc.p("a.dat"), txt(f[1])).unwrap();
                let bytes = fs::read(sc.p("a.dat")).unwrap();
                let mut br = BufferedReader::new(&bytes);
                let mut n = 0u32;
                while let Some(l) = br.read_line() {
                    o += &format!("{}:{} ", br.line_number(), hv(c_str(&l)));
                    n += 1;
                }
                o += &format!("end {} {}", n, br.line_number());
            }
            "lempty" => {
                fs::write(sc.p("a.dat"), txt(f[1])).unwrap();
                let mut m = ProfileMap::new();
                match load_file(&mut m, &sc.path("a.dat")) {
                    Ok(()) => o += &format!("{}", m.is_empty() as i32),
                    Err(_) => o += "err",
                }
            }
            "savex" => {
                let mode: i32 = f[1].parse().unwrap_or(0);
                let op = sc.p("b.dat");
                let tp = sc.p("b.dat.tmp");
                let _ = fs::remove_dir(&tp);
                let _ = fs::remove_dir(&op);
                let _ = fs::remove_file(&op);
                let _ = fs::remove_file(&tp);
                if mode & 1 != 0 {
                    let _ = fs::create_dir(&tp);
                }
                if mode & 2 != 0 {
                    let _ = fs::create_dir(&op);
                }
                let mut m = ProfileMap::new();
                m.set(&txt(f[2]), &txt(f[3]));
                match save_file(&mut m, &sc.path("b.dat")) {
                    Ok(()) => o += &format!("ok {} {}", m.is_modified() as i32, hv(&fs::read(&op).unwrap_or_default())),
                    Err(_) => o += &format!("err {} {}", m.is_modified() as i32, hv(&fs::read(&op).unwrap_or_default())),
                }
                let _ = fs::remove_dir(&tp);
                let _ = fs::remove_dir(&op);
                let _ = fs::remove_file(&op);
                let _ = fs::remove_file(&tp);
            }
            "u8truncv" => o += &format!("{}", truncate_string_utf8_view(&txt(f[1]), ul10(f[2]) as usize)),
            "u8valid" => {
                let s = txt(f[1]);
                o += &format!("{} {}", validate_utf8_cstr(&s) as i32, validate_utf8(&s) as i32);
            }
            "u8seq" => {
                let s = txt(f[1]);
                o += &format!("{} {}", sequence_length_utf8_char(at(&s, 0)), sequence_length_utf8(&s));
            }
            "u8len" => o += &format!("{}", length_utf8(&txt(f[1]))),
            "u8crop" => {
                let mut b = txt(f[1]);
                b.push(0);
                let e = crop_incomplete_utf8(&mut b);
                let n = b.len() - 1;
                o += &format!("{} {}", e, hv(&b[..n]));
            }
            "u8trunc" => {
                let s = txt(f[1]);
                let (mc, mb): (usize, usize) = (ul10(f[2]) as usize, ul10(f[3]) as usize);
                o += &format!("{} {}", truncate_string_utf8_view(&s, mc), truncate_string_utf8(&s, mc, mb));
            }
            "u8copy" => {
                let s = txt(f[1]);
                let bs: usize = num(f[2]);
                let tr = ul10(f[3]) as usize;
                let mut b = buf_x(bs);
                let e = copy_truncate_string_utf8(&mut b, &s, tr);
                o += &format!("{} {}", e, hv(&b));
            }
            "u8next" => {
                let s = txt(f[1]);
                match next_utf8(&s) {
                    None => o += "N",
                    Some((v, e)) => o += &format!("{} {}", v, e),
                }
            }
            "l1u8" => {
                let s = txt(f[1]);
                let bs: usize = num(f[2]);
                let show = |r: Latin1Result, b: &[u8]| -> String {
                    match r {
                        Latin1Result::Source => "S".to_string(),
                        Latin1Result::TooSmall => "N".to_string(),
                        Latin1Result::Buffer(n) => format!("B{}:{}", n, hv(&b[..n])),
                    }
                };
                let mut b = buf_x(bs);
                let r = latin1_to_utf8_cstr(&s, &mut b);
                o += &show(r, &b);
                o += " ";
                let mut b = buf_x(bs);
                let r = latin1_to_utf8_view(&s, &mut b);
                o += &show(r, &b);
            }
            "l1c" => {
                let mut b = Vec::new();
                latin1_to_utf8_char(ul10(f[1]) as u8, &mut b);
                o += &hv(&b);
            }
            "uni" => {
                let mut b = Vec::new();
                unicode_to_utf8(ul10(f[1]) as u32, &mut b);
                o += &hv(&b);
            }
            "ctrunc" => {
                let s = txt(f[1]);
                let bs: usize = num(f[2]);
                let mut b = buf_x(bs);
                let e = copy_truncate_string(&mut b, &s);
                o += &format!("{} {}", e, hv(&b));
            }
            "ctruncn" => {
                let s = txt(f[1]);
                let bs: usize = num(f[2]);
                let tr = ul10(f[3]) as usize;
                let mut b = buf_x(bs);
                let e = copy_truncate_string_chars(&mut b, &s, tr);
                o += &format!("{} {}", e, hv(&b));
            }
            "num" => {
                let s = txt(f[3]);
                let base: u32 = num(f[2]);
                let k = f[1].as_bytes()[0];
                let e;
                match k {
                    b'd' => {
                        let (v, x) = parse_double(&s);
                        e = x;
                        o += &d(v);
                    }
                    b'i' => {
                        let (v, x) = parse_int(&s, base);
                        e = x;
                        o += &format!("{}", v);
                    }
                    b'u' => {
                        let (v, x) = parse_unsigned(&s, base);
                        e = x;
                        o += &format!("{}", v);
                    }
                    b'L' => {
                        let (v, x) = parse_int64(&s, base);
                        e = x;
                        o += &format!("{}", v);
                    }
                    _ => {
                        let (v, x) = parse_uint64(&s, base);
                        e = x;
                        o += &format!("{}", v);
                    }
                }
                o += &format!(" {}", e);
            }
            "sapi" => {
                let a = txt(f[2]);
                let b = if f.len() > 3 { txt(f[3]) } else { Vec::new() };
                let n: usize = if f.len() > 4 { num(f[4]) } else { 0 };
                let off = |r: Option<usize>| -> String { r.map_or("N".to_string(), |x| x.to_string()) };
                let b0 = b.first().copied().unwrap_or(0);
                let nn = n.min(a.len() + 1);
                // `a` als Puffer mit abschließendem NUL für die n-Varianten
                let mut an = a.clone();
                an.push(0);
                match f[1] {
                    "len" => o += &format!("{}", string_length(&a)),
                    "empty" => o += &format!("{}", string_is_empty(&a) as i32),
                    "find" => o += &off(string_find(&a, &b)),
                    "findc" => o += &off(string_find_char(&a, b0)),
                    "findcn" => o += &off(string_find_char_n(&an, b0, nn)),
                    "findl" => o += &off(string_find_last(&a, b0)),
                    "findln" => o += &off(string_find_last_n(&an, b0, nn)),
                    "findany" => o += &off(string_find_any(&a, &b)),
                    "cmp" => o += &format!("{}", sg(string_compare(&a, &b))),
                    "cmpn" => o += &format!("{}", sg(string_compare_n(&a, &b, n))),
                    "eq" => o += &format!("{}", string_is_equal(&a, &b) as i32),
                    "eqn" => o += &format!("{}", string_is_equal_n(&a, &b, n) as i32),
                    "eqi" => o += &format!("{}", string_is_equal_ignore_case(&a, &b) as i32),
                    "eqin" => o += &format!("{}", string_is_equal_ignore_case_n(&a, &b, n) as i32),
                    "eqiv" => o += &format!("{}", (a.len() == b.len() && string_is_equal_ignore_case_n(&a, &b, b.len())) as i32),
                    "collate" => o += &format!("{}", sg(string_collate(&a, &b))),
                    "starts" => o += &format!("{}", string_starts_with(&a, &b) as i32),
                    "after" => o += &off(string_after_prefix(&a, &b)),
                    "startsi" => o += &format!("{}", string_starts_with_ignore_case(&a, &b) as i32),
                    "dup" => o += &hv(&duplicate_string(&a)),
                    "cpy" => {
                        let mut dd = buf_x(a.len() + 8);
                        unsafe_copy_string(&mut dd, &a);
                        o += &hv(&dd);
                    }
                    "cpyp" => {
                        let mut dd = buf_x(a.len() + 8);
                        let e = unsafe_copy_string_p(&mut dd, &a);
                        o += &format!("{} {}", e, hv(&dd));
                    }
                    _ => {}
                }
            }
            _ => o += "UNBEKANNT",
        }
        o.push('\n');
        out.write_all(o.as_bytes()).unwrap();
    }
    out.flush().unwrap();
    let _ = fs::remove_dir_all(&sc.dir);
}
