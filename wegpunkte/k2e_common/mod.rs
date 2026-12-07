// SPDX-License-Identifier: GPL-2.0-or-later
// Übersetzt aus OpenSoar/XCSoar (Copyright The XCSoar Project)
// Gemeinsame Hilfen der k2e-Treiber (Rust-Gegenstück zu vergleich/k2e_common.hpp).
#![allow(dead_code)] // je Treiber wird nur ein Teil genutzt


pub use engine_trace_wp::waypoint::{Waypoint, WaypointOrigin, Waypoints};
pub use geo_core::GeoPoint;
pub use math_core::Angle;
pub use std::io::{self, BufRead, Write};
pub use terrain_core::types::TerrainHeight;
pub use wegpunkte::buffered_reader::ByteSource;
pub use wegpunkte::factory::{TerrainLookup, WaypointFactory};
pub use wegpunkte::file_output_stream::{BufferedOutputStream, FileOutputStream, Mode};
pub use wegpunkte::file_reader::FileReader;
pub use wegpunkte::io_error::{ErrKind, IoError};
pub use wegpunkte::progress_reader::{ProgressListener, ProgressReader};
pub use wegpunkte::reader::{
    WaypointFileType, read_waypoint_file_path, read_waypoint_file_path_type, read_waypoint_file_zip,
};
pub use wegpunkte::zzip::{ZipArchive, ZipReader};

pub fn h2d(s: &str) -> f64 {
    f64::from_bits(u64::from_str_radix(s, 16).unwrap())
}
pub fn d2h(d: f64) -> String {
    format!("{:016x}", d.to_bits())
}
pub fn unhex(s: &str) -> Vec<u8> {
    let b = s.as_bytes();
    let mut r = Vec::new();
    let mut i = 1;
    while i + 2 <= b.len() {
        r.push(u8::from_str_radix(&s[i..i + 2], 16).unwrap());
        i += 2;
    }
    r
}
pub fn tohex(s: &[u8]) -> String {
    let mut r = String::from("x");
    for c in s {
        r.push_str(&format!("{:02x}", c));
    }
    r
}
pub fn geo_native(lon: f64, lat: f64) -> GeoPoint {
    GeoPoint::new(Angle::native(lon), Angle::native(lat))
}

pub struct SynthTerrain {
    pub mode: i32,
}

impl TerrainLookup for SynthTerrain {
    fn get_terrain_height(&self, location: &GeoPoint) -> TerrainHeight {
        let a = (location.longitude.native_value() * 1e5).floor() as i64;
        let b = (location.latitude.native_value() * 1e5).floor() as i64;
        if (self.mode & 1) != 0 && (((a + b) % 5) + 5) % 5 == 0 {
            return TerrainHeight::INVALID;
        }
        if (self.mode & 2) != 0 && ((a % 7) + 7) % 7 == 0 {
            return TerrainHeight::new(-30500);
        }
        let h = (((a * 7 + b * 13) % 4001) + 4001) % 4001 - 500;
        TerrainHeight::new(h as i16)
    }
}

pub fn dumpwp(w: &Waypoint) -> String {
    let mut o = String::new();
    o.push_str(&format!(
        "{{{}:{}:{}:{}:{}:{}:",
        w.id,
        w.original_id,
        tohex(&w.name),
        tohex(&w.shortname),
        tohex(&w.comment),
        tohex(&w.details)
    ));
    let list = |l: &Vec<Vec<u8>>| -> String {
        if l.is_empty() { "-".to_string() } else { l.iter().map(|s| tohex(s)).collect::<Vec<_>>().join(",") }
    };
    o.push_str(&list(&w.files_embed));
    o.push(':');
    o.push_str(&list(&w.files_external));
    o.push_str(&format!(
        ":{}:{}:{}:{}:{}:{}{}{}{}{}:",
        d2h(w.location.longitude.native_value()),
        d2h(w.location.latitude.native_value()),
        w.has_elevation as u8,
        if w.has_elevation { d2h(w.elevation) } else { "-".to_string() },
        w.type_ as u8,
        w.flags.turn_point as u8,
        w.flags.home as u8,
        w.flags.start_point as u8,
        w.flags.finish_point as u8,
        w.flags.watched as u8
    ));
    if w.runway.is_direction_defined() {
        o.push_str(&format!("{}/{}", w.runway.get_direction_degrees(), d2h(w.runway.get_direction().native_value())));
    } else {
        o.push('-');
    }
    o.push(':');
    if w.runway.is_length_defined() {
        o.push_str(&w.runway.get_length().to_string());
    } else {
        o.push('-');
    }
    let fr: i64 = if w.radio_frequency.is_defined() { w.radio_frequency.get_kilo_hertz() as i64 } else { -1 };
    o.push_str(&format!(":{}:{}}}", fr, w.origin as u8));
    o
}

pub fn dump_all(wps: &Waypoints) -> String {
    let mut o = format!(" n{}", wps.size());
    for p in wps.iter() {
        o.push(' ');
        o.push_str(&dumpwp(&p.0.borrow()));
    }
    o
}

pub fn origin_from(i: u32) -> WaypointOrigin {
    match i {
        0 => WaypointOrigin::None,
        1 => WaypointOrigin::User,
        2 => WaypointOrigin::Primary,
        3 => WaypointOrigin::Additional,
        4 => WaypointOrigin::Watched,
        _ => WaypointOrigin::Map,
    }
}

thread_local! {
    static DIR: std::cell::RefCell<String> = const { std::cell::RefCell::new(String::new()) };
}

pub fn dir() -> String {
    DIR.with(|d| d.borrow().clone())
}

pub fn scrub(s: &[u8]) -> Vec<u8> {
    let d = dir();
    if d.is_empty() {
        return s.to_vec();
    }
    let db = d.as_bytes();
    let mut r = Vec::new();
    let mut i = 0;
    while i < s.len() {
        if s[i..].starts_with(db) {
            r.extend_from_slice(b"@D@");
            i += db.len();
        } else {
            r.push(s[i]);
            i += 1;
        }
    }
    r
}

pub fn exc(e: &IoError) -> String {
    let w = tohex(&scrub(e.what()));
    match e.kind {
        ErrKind::System(n) => format!("SYS:{}:{}", n, w),
        ErrKind::Runtime => format!("RT:{}", w),
    }
}

pub fn spec(t: &str) -> Vec<u8> {
    if let Some(r) = t.strip_prefix('g') {
        let (l, s) = r.split_once(':').unwrap();
        let len: usize = l.parse().unwrap();
        let seed: u64 = s.parse().unwrap();
        return (0..len as u64).map(|i| ((i * 131 + seed * 17 + (i >> 8)) & 255) as u8).collect();
    }
    unhex(t)
}

pub fn chunks(t: &str) -> Vec<usize> {
    if t == "-" || t.is_empty() {
        return vec![4096];
    }
    let v: Vec<usize> = t[1..].split(',').filter(|x| !x.is_empty()).map(|x| x.parse().unwrap()).collect();
    if v.is_empty() { vec![4096] } else { v }
}

pub fn fnv(mut h: u64, p: &[u8]) -> u64 {
    for &b in p {
        h ^= b as u64;
        h = h.wrapping_mul(1099511628211);
    }
    h
}

pub fn wfile(p: &str, d: &[u8]) {
    let _ = std::fs::write(p, d);
}

pub fn read_loop(read: &mut dyn FnMut(&mut [u8]) -> Result<usize, IoError>, ch: &[usize], o: &mut String) {
    let mut total = 0usize;
    let mut h = 1469598103934665603u64;
    for (ci, it) in (0..400).enumerate() {
        let want = ch[ci.min(ch.len() - 1)];
        let mut buf = vec![0u8; want.max(1)];
        let n = match read(&mut buf[..want]) {
            Ok(n) => n,
            Err(e) => {
                o.push_str(&format!(" X:{}", exc(&e)));
                return;
            }
        };
        if it < 40 {
            o.push_str(&format!(" r{}>{}", want, n));
        }
        h = fnv(h, &buf[..n]);
        total += n;
        if n == 0 {
            break;
        }
    }
    o.push_str(&format!(" len={} h={:016x}", total, h));
}

// ByteSource -> Ergebnis (Fehler der Quelle als Err)
pub fn bs_read(s: &mut dyn ByteSource, dest: &mut [u8]) -> Result<usize, IoError> {
    let n = s.read(dest);
    match s.take_error() {
        Some(e) => Err(e),
        None => Ok(n),
    }
}

#[derive(Default)]
pub struct RecProgress {
    pub seq: String,
}
impl ProgressListener for RecProgress {
    fn set_progress_range(&mut self, r: u32) {
        self.seq.push_str(&format!(" R{}", r));
    }
    fn set_progress_position(&mut self, p: u32) {
        self.seq.push_str(&format!(" P{}", p));
    }
}

pub fn tmpbase() -> String {
    std::env::var("OSRS_TMP")
        .ok()
        .filter(|s| !s.is_empty())
        .or_else(|| std::env::var("TMPDIR").ok().filter(|s| !s.is_empty()))
        .unwrap_or_else(|| "/tmp".to_string())
}

pub fn mkcase() {
    use std::sync::atomic::{AtomicU32, Ordering};
    static N: AtomicU32 = AtomicU32::new(0);
    let p = format!("{}/k2er_{}_{}", tmpbase(), std::process::id(), N.fetch_add(1, Ordering::SeqCst));
    std::fs::create_dir_all(&p).unwrap();
    DIR.with(|d| *d.borrow_mut() = p);
}

pub fn setmode(p: &str, m: u32) {
    use std::os::unix::fs::PermissionsExt;
    let _ = std::fs::set_permissions(p, std::fs::Permissions::from_mode(m));
}

pub fn rmcase() {
    let d = dir();
    setmode(&d, 0o755);
    let _ = std::fs::remove_dir_all(&d);
}

pub fn listing() -> String {
    use std::os::unix::fs::PermissionsExt;
    let d = dir();
    let mut names: Vec<String> = match std::fs::read_dir(&d) {
        Ok(rd) => rd.filter_map(|e| e.ok()).map(|e| e.file_name().to_string_lossy().to_string()).collect(),
        Err(_) => return "nodir".to_string(),
    };
    names.sort();
    let mut o = String::new();
    for n in names {
        let p = format!("{}/{}", d, n);
        o.push_str(&format!(" {}:", tohex(n.as_bytes())));
        let md = match std::fs::symlink_metadata(&p) {
            Ok(m) => m,
            Err(_) => {
                o.push('?');
                continue;
            }
        };
        if md.is_dir() {
            o.push('d');
            continue;
        }
        if md.file_type().is_symlink() {
            o.push('l');
            continue;
        }
        o.push_str(&format!("f{:o}:{}:", md.permissions().mode() & 0o777, md.len()));
        let h = match std::fs::read(&p) {
            Ok(b) => fnv(1469598103934665603, &b),
            Err(_) => 1469598103934665603,
        };
        o.push_str(&format!("{:016x}", h));
    }
    o
}

