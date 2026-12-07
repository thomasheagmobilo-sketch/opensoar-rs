// SPDX-License-Identifier: GPL-2.0-or-later
// Übersetzt aus OpenSoar/XCSoar (Copyright The XCSoar Project)
// Treiber zu vergleich/drv_k2b_wp.cpp: gleiches Zeilenprotokoll.

use engine_task::shapes::fai_triangle_point_validator::FAITrianglePointValidator;
use engine_trace_wp::waypoint::{RadioFrequency, Waypoint, WaypointOrigin, WaypointType, Waypoints};
use geo_core::GeoPoint;
use math_core::Angle;
use std::io::{self, BufRead, Write};
use terrain_core::types::TerrainHeight;
use wegpunkte::buffered_reader::{BufferedReader, SliceSource};
use wegpunkte::cupparser::{cup_next_column, cup_split_columns};
use wegpunkte::cupwriter::{write_cup, write_cup_all};
use wegpunkte::details;
use wegpunkte::factory::{TerrainLookup, WaypointFactory};
use wegpunkte::filter::{TypeFilter, WaypointFilter};
use wegpunkte::lastused::LastUsedWaypoints;
use wegpunkte::list::{WaypointList, WaypointListBuilder};
use wegpunkte::reader::{WaypointFileType, determine_waypoint_file_type, read_waypoint_file};
use wegpunkte::seeyou::parse_see_you;
use wegpunkte::string_converter::{Charset, StringConverter};

fn h2d(s: &str) -> f64 {
    f64::from_bits(u64::from_str_radix(s, 16).unwrap())
}
fn d2h(d: f64) -> String {
    format!("{:016x}", d.to_bits())
}
fn unhex(s: &str) -> Vec<u8> {
    let b = s.as_bytes();
    let mut r = Vec::new();
    let mut i = 1;
    while i + 2 <= b.len() {
        r.push(u8::from_str_radix(&s[i..i + 2], 16).unwrap());
        i += 2;
    }
    r
}
fn tohex(s: &[u8]) -> String {
    let mut r = String::from("x");
    for c in s {
        r.push_str(&format!("{:02x}", c));
    }
    r
}
fn geo_native(lon: f64, lat: f64) -> GeoPoint {
    GeoPoint::new(Angle::native(lon), Angle::native(lat))
}

struct SynthTerrain {
    mode: i32,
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

fn dumpwp(w: &Waypoint) -> String {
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

fn dump_all(wps: &Waypoints) -> String {
    let mut o = format!(" n{}", wps.size());
    for p in wps.iter() {
        o.push(' ');
        o.push_str(&dumpwp(&p.0.borrow()));
    }
    o
}

fn origin_from(i: u32) -> WaypointOrigin {
    match i {
        0 => WaypointOrigin::None,
        1 => WaypointOrigin::User,
        2 => WaypointOrigin::Primary,
        3 => WaypointOrigin::Additional,
        4 => WaypointOrigin::Watched,
        _ => WaypointOrigin::Map,
    }
}

fn rd(it: &mut std::str::SplitWhitespace) -> String {
    let ty: u32 = it.next().unwrap().parse().unwrap();
    let origin: u32 = it.next().unwrap().parse().unwrap();
    let mode: u32 = it.next().unwrap().parse().unwrap();
    let data = unhex(it.next().unwrap());
    let mut wps = Waypoints::new();
    let terrain = SynthTerrain { mode: if mode > 0 { (mode - 1) as i32 } else { 0 } };
    let factory = WaypointFactory::new(origin_from(origin), if mode > 0 { Some(&terrain) } else { None });
    let mut src = SliceSource::new(&data);
    let mut reader = BufferedReader::new(&mut src);
    let ft = match ty {
        0 => WaypointFileType::Unknown,
        1 => WaypointFileType::WinPilot,
        2 => WaypointFileType::SeeYou,
        3 => WaypointFileType::Zander,
        4 => WaypointFileType::OziExplorer,
        5 => WaypointFileType::Fs,
        _ => WaypointFileType::CompeGps,
    };
    let res = if read_waypoint_file(&mut reader, ft, &mut wps, factory).is_ok() { "OK" } else { "EXC" };
    format!("{}{}", res, dump_all(&wps))
}

fn ft(it: &mut std::str::SplitWhitespace) -> String {
    let name = unhex(it.next().unwrap());
    let cx = it.next().unwrap();
    let content = if cx == "-" { None } else { Some(unhex(cx)) };
    let t = determine_waypoint_file_type(&name, || {
        content.as_ref().map(|c| c[..c.len().min(4096)].to_vec())
    });
    format!("t{}", t as u8)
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

fn cw(it: &mut std::str::SplitWhitespace) -> String {
    let n: u32 = it.next().unwrap().parse().unwrap();
    let origin: u32 = it.next().unwrap().parse().unwrap();
    let mut wps = Waypoints::new();
    let mut out: Vec<u8> = Vec::new();
    for _ in 0..n {
        let w = make_wp(it);
        write_cup(&mut out, &w);
        wps.append_new(w);
    }
    write_cup_all(&mut out, &wps, origin_from(origin));
    format!("c{}", tohex(&out))
}

fn sc(it: &mut std::str::SplitWhitespace) -> String {
    let cs: i32 = it.next().unwrap().parse().unwrap();
    let mode: i32 = it.next().unwrap().parse().unwrap();
    let mut conv = StringConverter::new(match cs {
        0 => Charset::Auto,
        1 => Charset::Utf8,
        _ => Charset::IsoLatin1,
    });
    let mut o = String::from("s");
    for _ in 0..2 {
        let d = unhex(it.next().unwrap());
        let r = if mode == 0 { conv.convert_cstr(&d) } else { conv.convert(&d) };
        o.push(' ');
        match r {
            Ok(v) => o.push_str(&tohex(&v)),
            Err(_) => o.push_str("EXC"),
        }
    }
    o
}

fn cp(it: &mut std::str::SplitWhitespace) -> String {
    let n: usize = it.next().unwrap().parse().unwrap();
    let line = unhex(it.next().unwrap());
    let mut cols: Vec<&[u8]> = vec![&[]; n];
    cup_split_columns(&line, &mut cols);
    let mut o = String::from("p");
    for c in &cols {
        o.push(' ');
        o.push_str(&tohex(c));
    }
    let mut sv: &[u8] = &line;
    o.push_str(" |");
    for _ in 0..20 {
        let c = cup_next_column(&mut sv);
        o.push(' ');
        o.push_str(&tohex(c));
        if sv.is_empty() {
            break;
        }
    }
    o
}

fn lu(it: &mut std::str::SplitWhitespace, state: &mut LastUsedWaypoints) -> String {
    let n: u32 = it.next().unwrap().parse().unwrap();
    for _ in 0..n {
        let id: u32 = it.next().unwrap().parse().unwrap();
        state.add(id);
    }
    let mut o = String::from("l");
    for id in state.get_list() {
        o.push_str(&format!(" {}", id));
    }
    o
}

fn read_seeyou(wps: &mut Waypoints, data: &[u8], origin: u32) {
    let factory = WaypointFactory::new(origin_from(origin), None);
    let mut src = SliceSource::new(data);
    let mut reader = BufferedReader::new(&mut src);
    let _ = parse_see_you(&factory, wps, &mut reader);
}

/// k2e2: Daten mit Kopf "WP\n" werden als WinPilot-Datei gelesen (Start-/Zielpunkt-Flags)
fn read_fl(wps: &mut Waypoints, data: &[u8]) {
    if !data.starts_with(b"WP\n") {
        read_seeyou(wps, data, 1);
        return;
    }
    let factory = WaypointFactory::new(origin_from(1), None);
    let mut src = SliceSource::new(&data[3..]);
    let mut reader = BufferedReader::new(&mut src);
    let _ = read_waypoint_file(&mut reader, WaypointFileType::WinPilot, wps, factory);
}

fn dt(it: &mut std::str::SplitWhitespace) -> String {
    let sx = unhex(it.next().unwrap());
    let d = unhex(it.next().unwrap());
    let mut wps = Waypoints::new();
    read_seeyou(&mut wps, &sx, 1);
    let mut src = SliceSource::new(&d);
    let mut reader = BufferedReader::new(&mut src);
    let res = if details::read_file(&mut reader, &mut wps).is_ok() { "OK" } else { "EXC" };
    format!("d{}{}", res, dump_all(&wps))
}

fn fl(it: &mut std::str::SplitWhitespace) -> String {
    let sx = unhex(it.next().unwrap());
    let nx = unhex(it.next().unwrap());
    let dist = h2d(it.next().unwrap());
    let dir = h2d(it.next().unwrap());
    let ftype: u8 = it.next().unwrap().parse().unwrap();
    let lon = h2d(it.next().unwrap());
    let lat = h2d(it.next().unwrap());
    let sortmode: u32 = it.next().unwrap().parse().unwrap();
    let uniq: u32 = it.next().unwrap().parse().unwrap();
    let tindex: u32 = it.next().unwrap().parse().unwrap();
    let mut wps = Waypoints::new();
    read_fl(&mut wps, &sx);
    wps.optimise();
    let mut filter = WaypointFilter::default();
    filter.clear();
    filter.set_name(&nx);
    filter.distance = dist;
    filter.direction = Angle::native(dir);
    filter.type_index = TypeFilter::from_index(ftype);
    let loc = geo_native(lon, lat);
    let mut list = WaypointList::new();
    let validator = FAITrianglePointValidator::new(None, tindex);
    let builder = WaypointListBuilder::new(&filter, loc, validator);
    builder.visit(&wps, &mut list);
    let mut o = format!("f{}", list.items.len());
    if sortmode == 1 {
        list.sort_by_distance(&loc);
    } else if sortmode == 2 {
        list.sort_by_name();
    }
    if uniq != 0 {
        list.make_unique();
    }
    o.push_str(&format!(":{}", list.items.len()));
    for i in list.items.iter_mut() {
        o.push_str(&format!(" {}", i.waypoint.0.borrow().id));
        if sortmode == 1 {
            let d = i.get_vector(&loc).distance;
            o.push_str(&format!("/{}", d2h(d)));
        }
    }
    o
}

fn main() {
    let stdin = io::stdin();
    let stdout = io::stdout();
    let mut out = io::BufWriter::new(stdout.lock());
    let mut last = LastUsedWaypoints::new();
    for line in stdin.lock().lines() {
        let line = line.unwrap();
        let mut it = line.split_whitespace();
        let op = it.next().unwrap_or("");
        let r = match op {
            "rd" => rd(&mut it),
            "ft" => ft(&mut it),
            "cw" => cw(&mut it),
            "cp" => cp(&mut it),
            "lu" => lu(&mut it, &mut last),
            "dt" => dt(&mut it),
            "fl" => fl(&mut it),
            "sc" => sc(&mut it),
            _ => "?".to_string(),
        };
        writeln!(out, "{}", r).unwrap();
    }
}
