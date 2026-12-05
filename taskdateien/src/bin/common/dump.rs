// SPDX-License-Identifier: GPL-2.0-or-later
// Übersetzt aus OpenSoar/XCSoar (Copyright The XCSoar Project)
// Gemeinsame Ausgabe der k2d-Rust-Treiber (Gegenstück zu vergleich/k2d_dump.hpp, gleiches Zeilenformat).
#![allow(dead_code)]

use dateileser::treiber::{d as dd, hx, txt};
use engine_task::observation_zones::{
    AnnularSectorZone, CylinderZone, KeyholeZone, LineSectorZone, ObservationZonePoint, SectorZone, Shape,
    SymmetricSectorZone,
};
use engine_task::ordered::ordered_task::OrderedTask;
use engine_task::ordered::OrderedTaskPoint;
use engine_task::task_behaviour::TaskBehaviour;
use engine_task::waypoint::Waypoint;
use engine_trace_wp::waypoint::task_adapter::WaypointsAdapter;
use engine_trace_wp::waypoint::waypoint::Waypoint as FileWaypoint;
use engine_trace_wp::waypoint::waypoints::Waypoints;
use geo_core::GeoPoint;
use math_core::Angle;
use std::io::{self, BufRead, Write};
use taskdateien::fehler::Fehler;

fn gp(g: &GeoPoint) -> String {
    format!("{},{}", dd(g.longitude.native_value()), dd(g.latitude.native_value()))
}

fn an(a: Angle) -> String {
    dd(a.native_value())
}

pub fn dump_waypoint(w: &Waypoint, o: &mut String) {
    o.push_str(&format!("W{{id={} oid={} n={}", w.id, w.original_id, hx(w.name.as_bytes())));
    o.push_str(&format!(" s={}", hx(w.shortname.as_bytes())));
    o.push_str(&format!(" c={}", hx(w.comment.as_bytes())));
    o.push_str(&format!(" d={}", hx(w.details.as_bytes())));
    o.push_str(&format!(" l={}", gp(&w.location)));
    o.push_str(&format!(" e={}/{}", dd(if w.has_elevation { w.elevation } else { 0.0 }), w.has_elevation as i32));
    o.push_str(&format!(
        " t={} o={} f={}{}{}{}{}}}",
        w.waypoint_type as u32,
        w.origin,
        w.flags.turn_point as i32,
        w.flags.home as i32,
        w.flags.start_point as i32,
        w.flags.finish_point as i32,
        w.flags.watched as i32
    ));
}

pub fn dump_file_waypoint(w: &FileWaypoint, o: &mut String) {
    o.push_str(&format!("W{{id={} oid={} n={}", w.id, w.original_id, hx(w.name.as_bytes())));
    o.push_str(&format!(" s={}", hx(w.shortname.as_bytes())));
    o.push_str(&format!(" c={}", hx(w.comment.as_bytes())));
    o.push_str(&format!(" d={}", hx(w.details.as_bytes())));
    o.push_str(&format!(" l={}", gp(&w.location)));
    o.push_str(&format!(" e={}/{}", dd(if w.has_elevation { w.elevation } else { 0.0 }), w.has_elevation as i32));
    o.push_str(&format!(
        " t={} o={} f={}{}{}{}{}}}",
        w.type_ as u32,
        w.origin as u32,
        w.flags.turn_point as i32,
        w.flags.home as i32,
        w.flags.start_point as i32,
        w.flags.finish_point as i32,
        w.flags.watched as i32
    ));
    o.push_str(&format!(
        "{{rw={}/{} fr={} fe=",
        if w.runway.is_direction_defined() { w.runway.get_direction_degrees() } else { 9999 },
        if w.runway.is_length_defined() { w.runway.get_length() } else { 0 },
        if w.radio_frequency.is_defined() { w.radio_frequency.get_kilo_hertz() } else { 0 }
    ));
    for x in &w.files_embed {
        o.push_str(&hx(x.as_bytes()));
        o.push(',');
    }
    o.push_str(" fx=");
    for x in &w.files_external {
        o.push_str(&hx(x.as_bytes()));
        o.push(',');
    }
    o.push('}');
}

fn dump_oz(oz: &dyn ObservationZonePoint, o: &mut String) {
    let sh = oz.shape();
    o.push_str(&format!("Z{{{} {}", sh as u32, gp(&oz.get_reference())));
    let any = oz.as_any();
    match sh {
        Shape::LINE => {
            let z = any.downcast_ref::<LineSectorZone>().expect("Linie");
            o.push_str(&format!(" len={}", dd(z.get_length())));
        }
        Shape::CYLINDER | Shape::MAT_CYLINDER => {
            let z = any.downcast_ref::<CylinderZone>().expect("Zylinder");
            o.push_str(&format!(" r={}", dd(z.get_radius())));
        }
        Shape::SECTOR => {
            let z = any.downcast_ref::<SectorZone>().expect("Sektor");
            o.push_str(&format!(
                " r={} a={},{}",
                dd(z.get_radius()),
                an(z.get_start_radial()),
                an(z.get_end_radial())
            ));
        }
        Shape::ANNULAR_SECTOR => {
            let z = any.downcast_ref::<AnnularSectorZone>().expect("Ring");
            o.push_str(&format!(
                " r={} a={},{} ir={}",
                dd(z.get_radius()),
                an(z.get_start_radial()),
                an(z.get_end_radial()),
                dd(z.get_inner_radius())
            ));
        }
        Shape::FAI_SECTOR | Shape::SYMMETRIC_QUADRANT => {
            let z = any.downcast_ref::<SymmetricSectorZone>().expect("symm");
            o.push_str(&format!(
                " r={} a={},{} sa={}",
                dd(z.get_radius()),
                an(z.get_start_radial()),
                an(z.get_end_radial()),
                an(z.get_sector_angle())
            ));
        }
        Shape::DAEC_KEYHOLE | Shape::BGAFIXEDCOURSE | Shape::BGAENHANCEDOPTION | Shape::CUSTOM_KEYHOLE => {
            let z = any.downcast_ref::<KeyholeZone>().expect("Keyhole");
            o.push_str(&format!(
                " r={} a={},{} sa={} ir={}",
                dd(z.get_radius()),
                an(z.get_start_radial()),
                an(z.get_end_radial()),
                an(z.get_sector_angle()),
                dd(z.get_inner_radius())
            ));
        }
        _ => {}
    }
    o.push('}');
}

fn dump_point(tp: &OrderedTaskPoint, o: &mut String) {
    o.push_str(&format!("({} ", tp.get_type() as u32));
    dump_waypoint(&tp.get_waypoint_ptr(), o);
    o.push(' ');
    tp.with_oz(|oz| dump_oz(oz, o));
    o.push(')');
}

fn dump_rt(t: basis_core::RoughTime, o: &mut String) {
    if t.is_valid() {
        o.push_str(&t.get_minute_of_day().to_string());
    } else {
        o.push('I');
    }
}

pub fn dump_task(task: &OrderedTask, o: &mut String) {
    let s = task.get_ordered_task_settings();
    o.push_str(&format!("TASK ft={} n={}", task.get_factory_type() as u32, task.task_size()));
    o.push_str(&format!(" amt={}", s.aat_min_time as u32));
    let sc = &s.start_constraints;
    o.push_str(" S{");
    dump_rt(sc.open_time_span.start, o);
    o.push(',');
    dump_rt(sc.open_time_span.end, o);
    o.push_str(&format!(" ms={}", dd(sc.max_speed)));
    o.push_str(&format!(
        " mh={} mr={} ra={} se={} ff={} pw={} pf={} p={},{},{}}}",
        sc.max_height,
        sc.max_height_ref as u32,
        sc.require_arm as i32,
        sc.score_exit as i32,
        sc.fai_finish as i32,
        sc.pev_start_wait_time as u32,
        sc.pev_start_window as u32,
        sc.pev_start,
        sc.pev_open,
        sc.pev_closed
    ));
    let fc = &s.finish_constraints;
    o.push_str(&format!(
        " F{{{} {} {}}} T={}",
        fc.min_height,
        fc.min_height_ref as u32,
        fc.fai_finish as i32,
        s.fai_triangle.threshold as u32
    ));
    o.push_str(&format!(" nm={}", hx(task.get_name())));
    o.push_str(" P[");
    for i in 0..task.task_size() as usize {
        dump_point(task.get_task_point(i), o);
    }
    o.push_str(&format!("] O[{}:", task.get_optional_start_point_count()));
    for i in 0..task.get_optional_start_point_count() as usize {
        dump_point(task.get_optional_start_point(i), o);
    }
    o.push(']');
}

fn dbl(s: &str) -> f64 {
    dateileser::treiber::h(s)
}

/// Wegpunkt-DB aus "name,lon,lat;..."; "-" = keine DB, "=" = leere DB.
pub fn make_db(spec: &str) -> Option<WaypointsAdapter> {
    if spec == "-" {
        return None;
    }
    let mut db = Waypoints::new();
    if spec != "=" {
        for e in spec.split(';') {
            let f: Vec<&str> = e.split(',').collect();
            let loc = GeoPoint::new(Angle::native(dbl(f[1])), Angle::native(dbl(f[2])));
            let mut w = FileWaypoint::new(loc);
            w.name = String::from_utf8_lossy(&txt(f[0])).into_owned();
            db.append_new(w);
        }
    }
    db.optimise();
    Some(WaypointsAdapter::new(db))
}

fn fehler_text(f: &Fehler, o: &mut String) {
    match f {
        Fehler::JsonParse => o.push_str("EXJSON"),
        Fehler::Wertart => o.push_str("EXJSON"),
        Fehler::SchluesselFehlt => o.push_str("EXJSON"),
        Fehler::UngueltigesArgument(t) => o.push_str(&format!("EXARG {}", hx(t.as_bytes()))),
        Fehler::Laufzeit(t) => o.push_str(&format!("EXRT {}", hx(t.as_bytes()))),
    }
}

/// Hauptschleife aller k2d-Treiber (get / list / wps), Format wie `K2dMain` in k2d_dump.hpp.
pub fn k2d_main() {
    let stdin = io::stdin();
    let mut out = io::BufWriter::new(io::stdout());
    for line in stdin.lock().lines() {
        let line = line.unwrap();
        let f: Vec<&str> = line.split(' ').collect();
        let cmd = f[0];
        let pathname = txt(f[1]);
        let data = txt(f[2]);
        // Pfad wie im C++-Treiber: nur die Endung zählt
        let mut ext: Vec<u8> = match pathname.iter().rposition(|&c| c == b'.') {
            Some(p) => pathname[p..].to_vec(),
            None => Vec::new(),
        };
        if ext.contains(&b'/') {
            ext.clear();
        }
        let mut o = String::new();
        match cmd {
            "get" => {
                let tb = TaskBehaviour::default();
                let index: u32 = f[3].parse().unwrap_or(0);
                let db = make_db(f[4]);
                match taskdateien::taskfile::get_task(&ext, &data, &tb, db.as_ref(), index) {
                    Ok(None) => o.push_str("NULL"),
                    Ok(Some(t)) => dump_task(&t, &mut o),
                    Err(e) => fehler_text(&e, &mut o),
                }
            }
            "list" => match taskdateien::taskfile::get_list(&ext, &data) {
                Ok(None) => o.push_str("NOFILE"),
                Ok(Some(l)) => {
                    o.push_str(&format!("LIST {}", l.len()));
                    for s in &l {
                        o.push(' ');
                        o.push_str(&hx(s));
                    }
                }
                Err(e) => o.push_str(&format!("EXRT {}", hx(e.as_bytes()))),
            },
            "wps" => {
                let mut wps = Waypoints::new();
                let mut reader = profile_core::line_reader::BufferedReader::new(&data);
                match taskdateien::cup::parse_seeyou(&mut wps, &mut reader) {
                    Ok(tasks) => {
                        let mut v: Vec<_> = wps.iter().cloned().collect();
                        v.sort_by_key(|w| w.0.borrow().id);
                        o.push_str(&format!("WPS {} {}", tasks as i32, v.len()));
                        for w in &v {
                            o.push(' ');
                            dump_file_waypoint(&w.0.borrow(), &mut o);
                        }
                    }
                    Err(e) => o.push_str(&format!("EXRT {}", hx(e.as_bytes()))),
                }
            }
            _ => o.push('?'),
        }
        writeln!(out, "{}", o).unwrap();
    }
}
