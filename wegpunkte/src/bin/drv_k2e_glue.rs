// SPDX-License-Identifier: GPL-2.0-or-later
// Übersetzt aus OpenSoar/XCSoar (Copyright The XCSoar Project)
// Treiber zu vergleich/drv_k2e_glue.cpp: gleiches Zeilenprotokoll (Rust-Gegenstück).
#[allow(unused_imports)] // gemeinsame Einbindung, jeder Treiber braucht nur einen Teil
#[path = "../../k2e_common/mod.rs"]
mod common;
use common::*;
use engine_trace_wp::waypoint::{RadioFrequency, WaypointType};
use profile_core::ProfileMap;
use profile_core::local_path::set_single_data_path;
use wegpunkte::home_glue::{HomeTerrain, StartupSink, save_home, set_home};
use wegpunkte::lastused::LastUsedWaypoints;
use wegpunkte::map_file::{open_configured_file, open_in_map_file, open_map_file};
use wegpunkte::settings::{PlacesOfInterestSettings, TeamCodeSettings};
use wegpunkte::waypoint_glue::{GlueLog, load_waypoints, save_waypoint, save_waypoints};

/// Aufzeichnung wie ref/k2e_stubs.cpp: "S:", "F:", "E:msg|what", "E:what", je Eintrag ein Zeilenende
#[derive(Default)]
struct RecLog {
    s: Vec<u8>,
}
impl GlueLog for RecLog {
    fn log_string(&mut self, msg: &[u8]) {
        self.s.extend_from_slice(b"S:");
        self.s.extend_from_slice(msg);
        self.s.push(b'\n');
    }
    fn log_format(&mut self, msg: &[u8]) {
        self.s.extend_from_slice(b"F:");
        self.s.extend_from_slice(msg);
        self.s.push(b'\n');
    }
    fn log_error(&mut self, err: &IoError, msg: Option<&[u8]>) {
        self.s.extend_from_slice(b"E:");
        if let Some(m) = msg {
            self.s.extend_from_slice(m);
            self.s.push(b'|');
        }
        self.s.extend_from_slice(err.what());
        self.s.push(b'\n');
    }
}

fn logtxt(l: &RecLog) -> String {
    format!(" L:{}", tohex(&scrub(&l.s)))
}

struct Synth {
    mode: i32,
    center: GeoPoint,
}
impl TerrainLookup for Synth {
    fn get_terrain_height(&self, location: &GeoPoint) -> TerrainHeight {
        SynthTerrain { mode: self.mode }.get_terrain_height(location)
    }
}
impl HomeTerrain for Synth {
    fn get_terrain_center(&self) -> GeoPoint {
        self.center
    }
}

#[derive(Default)]
struct Startup {
    calls: i32,
    loc: Option<GeoPoint>,
    alt: f64,
}
impl StartupSink for Startup {
    fn set_startup_location(&mut self, location: &GeoPoint, altitude: f64) {
        self.calls += 1;
        self.loc = Some(*location);
        self.alt = altitude;
    }
}

fn make_wp(it: &mut std::str::SplitWhitespace) -> Waypoint {
    let a: Vec<&str> = (0..15).map(|_| it.next().unwrap()).collect();
    let mut w = Waypoint::new(geo_native(h2d(a[0]), h2d(a[1])));
    w.elevation = h2d(a[2]);
    w.has_elevation = a[3].parse::<i32>().unwrap() != 0;
    w.type_ = WaypointType::from_index(a[4].parse().unwrap());
    w.origin = origin_from(a[5].parse().unwrap());
    w.name = unhex(a[6]);
    w.shortname = unhex(a[7]);
    w.comment = unhex(a[8]);
    let f: i32 = a[9].parse().unwrap();
    w.flags.turn_point = f & 1 != 0;
    w.flags.home = f & 2 != 0;
    w.flags.start_point = f & 4 != 0;
    w.flags.finish_point = f & 8 != 0;
    w.flags.watched = f & 16 != 0;
    let dir: i32 = a[10].parse().unwrap();
    if dir >= 0 {
        w.runway.set_direction_degrees(dir as u32);
    }
    let len: i64 = a[11].parse().unwrap();
    if len >= 0 {
        w.runway.set_length(len as u32);
    }
    let fr: i64 = a[12].parse().unwrap();
    if fr >= 0 {
        w.radio_frequency = RadioFrequency::from_kilo_hertz(fr as u32);
    }
    w.details = unhex(a[13]);
    w.original_id = a[14].parse().unwrap();
    w.id = 0;
    w
}

fn dump_profile(m: &ProfileMap) -> String {
    let mut v: Vec<(Vec<u8>, Vec<u8>)> = m.iter().map(|(k, v)| (k.clone(), v.clone())).collect();
    v.sort();
    let mut o = format!(" pm{}", v.len());
    for (k, val) in v {
        o.push_str(&format!(" {}={}", tohex(&k), tohex(&scrub(&val))));
    }
    o
}

fn replace_d(s: &[u8]) -> Vec<u8> {
    let d = dir();
    let mut r = Vec::new();
    let mut i = 0;
    while i < s.len() {
        if s[i..].starts_with(b"@D@") {
            r.extend_from_slice(d.as_bytes());
            i += 3;
        } else {
            r.push(s[i]);
            i += 1;
        }
    }
    r
}

/// files: "-" oder name:art:spec,...  profile: "-" oder key:valhex,...
fn setup_files_profile(files: &str, prof: &str) -> ProfileMap {
    let d = dir();
    if files != "-" {
        for it in files.split(',') {
            let c1 = it.find(':').unwrap();
            let c2 = it[c1 + 1..].find(':').unwrap() + c1 + 1;
            let name = String::from_utf8(unhex(&it[..c1])).unwrap();
            let art = it.as_bytes()[c1 + 1];
            let p = format!("{}/{}", d, name);
            if art == b'd' {
                let _ = std::fs::create_dir(&p);
            } else {
                wfile(&p, &spec(&it[c2 + 1..]));
                if art == b'u' {
                    setmode(&p, 0);
                }
            }
        }
    }
    set_single_data_path(d.as_bytes());
    let mut pm = ProfileMap::new();
    if prof != "-" {
        for it in prof.split(',') {
            let c = it.find(':').unwrap();
            pm.set(&unhex(&it[..c]), &replace_d(&unhex(&it[c + 1..])));
        }
    }
    pm
}

fn op_load(it: &mut std::str::SplitWhitespace) -> String {
    let tm: i32 = it.next().unwrap().parse().unwrap();
    let files = it.next().unwrap();
    let prof = it.next().unwrap();
    let pm = setup_files_profile(files, prof);
    let terrain = Synth { mode: if tm > 0 { tm - 1 } else { 0 }, center: geo_native(0.0, 0.0) };
    let mut wps = Waypoints::new();
    let mut pr = RecProgress::default();
    let mut log = RecLog::default();
    let t: Option<&dyn TerrainLookup> = if tm > 0 { Some(&terrain) } else { None };
    let f = load_waypoints(&mut wps, &pm, t, &mut pr, &mut log);
    format!("{} P:{}{} |{}", if f { "found" } else { "none" }, pr.seq, logtxt(&log), dump_all(&wps))
}

fn op_poi(it: &mut std::str::SplitWhitespace) -> String {
    let hw: i32 = it.next().unwrap().parse().unwrap();
    let hla: i32 = it.next().unwrap().parse().unwrap();
    let hlon = it.next().unwrap();
    let hlat = it.next().unwrap();
    let hea: i32 = it.next().unwrap().parse().unwrap();
    let hel = it.next().unwrap();
    let mut poi = PlacesOfInterestSettings {
        home_waypoint: hw,
        home_location_available: hla != 0,
        home_location: geo_native(h2d(hlon), h2d(hlat)),
        home_elevation_available: hea != 0,
        home_elevation: h2d(hel),
    };
    poi.clear_home();
    format!(
        "PO: hw={} hla={} hl={},{} hea={} he={}",
        poi.home_waypoint,
        poi.home_location_available as i32,
        d2h(poi.home_location.longitude.native_value()),
        d2h(poi.home_location.latitude.native_value()),
        poi.home_elevation_available as i32,
        d2h(poi.home_elevation)
    )
}

fn op_home(it: &mut std::str::SplitWhitespace, last: &mut LastUsedWaypoints) -> String {
    let n: u32 = it.next().unwrap().parse().unwrap();
    let mut wps = Waypoints::new();
    for _ in 0..n {
        let w = make_wp(it);
        wps.append_new(w);
    }
    wps.optimise();
    let hw: i32 = it.next().unwrap().parse().unwrap();
    let hla: i32 = it.next().unwrap().parse().unwrap();
    let hlon = it.next().unwrap();
    let hlat = it.next().unwrap();
    let hea: i32 = it.next().unwrap().parse().unwrap();
    let hel = it.next().unwrap();
    let tref: i32 = it.next().unwrap().parse().unwrap();
    let reset: i32 = it.next().unwrap().parse().unwrap();
    let dev: i32 = it.next().unwrap().parse().unwrap();
    let tm: i32 = it.next().unwrap().parse().unwrap();
    let clon = it.next().unwrap();
    let clat = it.next().unwrap();
    let mut poi = PlacesOfInterestSettings {
        home_waypoint: hw,
        home_location_available: hla != 0,
        home_location: geo_native(h2d(hlon), h2d(hlat)),
        home_elevation_available: hea != 0,
        home_elevation: h2d(hel),
    };
    let mut team = TeamCodeSettings { team_code_reference_waypoint: tref };
    let nlu: u32 = it.next().unwrap().parse().unwrap();
    for _ in 0..nlu {
        let id: u32 = it.next().unwrap().parse().unwrap();
        last.add(id);
    }
    let terrain = Synth { mode: if tm > 0 { tm - 1 } else { 0 }, center: geo_native(h2d(clon), h2d(clat)) };
    let mut su = Startup::default();
    let mut log = RecLog::default();
    {
        let t: Option<&dyn HomeTerrain> = if tm > 0 { Some(&terrain) } else { None };
        let d: Option<&mut dyn StartupSink> = if dev != 0 { Some(&mut su) } else { None };
        set_home(&mut wps, t, &mut poi, &mut team, last, d, &mut log, reset != 0);
    }
    let (slon, slat) = match su.loc {
        Some(l) => (d2h(l.longitude.native_value()), d2h(l.latitude.native_value())),
        None => (d2h(0.0), d2h(0.0)),
    };
    let mut o = format!(
        "H: hw={} hla={} hl={},{} hea={} he={} team={} start={},{},{},{} lu:",
        poi.home_waypoint,
        poi.home_location_available as i32,
        d2h(poi.home_location.longitude.native_value()),
        d2h(poi.home_location.latitude.native_value()),
        poi.home_elevation_available as i32,
        d2h(poi.home_elevation),
        team.team_code_reference_waypoint,
        su.calls,
        slon,
        slat,
        d2h(su.alt)
    );
    for id in last.get_list() {
        o.push_str(&format!(" {}", id));
    }
    o.push_str(&logtxt(&log));
    let mut pm = ProfileMap::new();
    save_home(&mut pm, &poi, &team);
    o.push_str(&dump_profile(&pm));
    o.push_str(" |");
    o.push_str(&dump_all(&wps));
    o
}

#[repr(C)]
struct RLimit {
    cur: u64,
    max: u64,
}
unsafe extern "C" {
    fn getrlimit(res: i32, lim: *mut RLimit) -> i32;
    fn setrlimit(res: i32, lim: *const RLimit) -> i32;
    fn signal(sig: i32, handler: usize) -> usize;
}

/// RLIMIT_FSIZE (1) setzen und den alten weichen Wert liefern; SIGXFSZ (25) wird ignoriert, damit der Schreibaufruf EFBIG meldet
fn fsize_limit(new: Option<u64>) -> u64 {
    let mut old = RLimit { cur: 0, max: 0 };
    // SAFETY: einfache libc-Aufrufe mit gültigen Zeigern auf lokale Strukturen
    unsafe {
        getrlimit(1, &mut old);
        signal(25, 1);
        if let Some(n) = new {
            setrlimit(1, &RLimit { cur: n, max: old.max });
        }
    }
    old.cur
}

fn op_save(it: &mut std::str::SplitWhitespace) -> String {
    let state: i32 = it.next().unwrap().parse().unwrap();
    let n: u32 = it.next().unwrap().parse().unwrap();
    let mut wps = Waypoints::new();
    let mut v: Vec<Waypoint> = Vec::new();
    for _ in 0..n {
        let w = make_wp(it);
        v.push(w.clone());
        wps.append_new(w);
    }
    wps.optimise();
    let ops = it.next().unwrap();
    let d = dir();
    let target = format!("{}/user.cup", d);
    match state {
        1 => wfile(&target, b"OLD"),
        2 => {
            let _ = std::fs::create_dir(&target);
        }
        3 => {
            let _ = std::fs::create_dir(format!("{}.tmp", target));
        }
        4 => {
            wfile(&target, b"OLD");
            setmode(&target, 0o444);
        }
        6 => {
            wfile(&target, b"OLD");
            wfile(&format!("{}.tmp", target), b"STALE");
        }
        _ => {}
    }
    if state == 5 {
        setmode(&d, 0o555);
    }
    let old_fsize = fsize_limit(if state == 10 { Some(10) } else { None });
    set_single_data_path(d.as_bytes());
    let mut log = RecLog::default();
    let mut o = String::new();
    for e in ops.split(',') {
        if e.is_empty() {
            continue;
        }
        let c = e.as_bytes()[0] as char;
        if c == 's' {
            match save_waypoints(&wps, &mut log) {
                Ok(()) => o.push_str(" s"),
                Err(x) => o.push_str(&format!(" s:{}", exc(&x))),
            }
        } else if c == 'a' {
            let i: usize = e[1..].parse().unwrap();
            if i < v.len() {
                match save_waypoint(&v[i]) {
                    Ok(()) => o.push_str(" a"),
                    Err(x) => o.push_str(&format!(" a:{}", exc(&x))),
                }
            }
        }
    }
    if state == 10 {
        fsize_limit(Some(old_fsize));
    }
    if state == 5 {
        setmode(&d, 0o755);
    }
    format!("{}{} |{}", o, logtxt(&log), listing())
}

fn op_cfg(it: &mut std::str::SplitWhitespace) -> String {
    let files = it.next().unwrap();
    let prof = it.next().unwrap();
    let what = it.next().unwrap();
    let pm = setup_files_profile(files, prof);
    let mut o = String::new();
    let arg = unhex(&what[1..]);
    match what.as_bytes()[0] {
        b'c' => match open_configured_file(&pm, &arg) {
            Err(e) => o.push_str(&format!("X:{}", exc(&e))),
            Ok(None) => o.push_str("none"),
            Ok(Some(mut r)) => {
                o.push_str(&format!("file sz={}", r.get_size()));
                read_loop(&mut |b| bs_read(&mut r, b), &[4096], &mut o);
            }
        },
        b'm' => match open_map_file(&pm) {
            Err(e) => o.push_str(&format!("X:{}", exc(&e))),
            Ok(None) => o.push_str("none"),
            Ok(Some(a)) => {
                o.push_str("archive");
                for n in a.names().iter().take(300).take_while(|n| !n.is_empty()) {
                    o.push_str(&format!(" N:{}", tohex(n)));
                }
            }
        },
        _ => match open_in_map_file(&pm, &arg, |r| {
            let mut s = format!("zip sz={}", r.get_size());
            read_loop(&mut |b| r.read(b), &[4096], &mut s);
            s
        }) {
            Err(e) => o.push_str(&format!("X:{}", exc(&e))),
            Ok(None) => o.push_str("none"),
            Ok(Some(s)) => o.push_str(&s),
        },
    }
    o
}

fn main() {
    let stdin = io::stdin();
    let stdout = io::stdout();
    let mut out = stdout.lock();
    let mut last = LastUsedWaypoints::new();
    for line in stdin.lock().lines() {
        let line = line.unwrap();
        let mut it = line.split_whitespace();
        let op = it.next().unwrap_or("");
        mkcase();
        let r = match op {
            "load" => op_load(&mut it),
            "home" => op_home(&mut it, &mut last),
            "save" => op_save(&mut it),
            "poi" => op_poi(&mut it),
            "cfg" => op_cfg(&mut it),
            _ => "?".to_string(),
        };
        writeln!(out, "{}", r).unwrap();
        rmcase();
    }
}
