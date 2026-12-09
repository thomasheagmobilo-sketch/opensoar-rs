// SPDX-License-Identifier: GPL-2.0-or-later
// Übersetzt aus OpenSoar/XCSoar (Copyright The XCSoar Project)
// Treiber zu vergleich/drv_k17_wp.cpp: gleiches Zeilenprotokoll.

use engine_task::shapes::fai_triangle_point_validator::FAITrianglePointValidator;
use engine_trace_wp::waypoint::{Waypoint, WaypointOrigin, WaypointType, Waypoints};
use geo_core::GeoPoint;
use math_core::Angle;
use std::io::{self, BufRead, Write};
use wegpunkte::filter::{TypeFilter, WaypointFilter};
use wegpunkte::list::{WaypointList, WaypointListBuilder};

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
fn geo_native(lon: f64, lat: f64) -> GeoPoint {
    GeoPoint::new(Angle::native(lon), Angle::native(lat))
}
fn wtype(t: u32) -> WaypointType {
    use WaypointType::*;
    const ALL: [WaypointType; 20] = [
        Normal, Airfield, Outlanding, MountainTop, MountainPass, Bridge, Tunnel, Tower, Powerplant, Obstacle, ThermalHotspot, Marker, Vor,
        Ndb, Dam, Castle, Intersection, ReportingPoint, PgTakeoff, PgLanding,
    ];
    ALL[t as usize]
}
fn worigin(o: u32) -> WaypointOrigin {
    use WaypointOrigin::*;
    [None, User, Primary, Additional, Watched, Map][o as usize]
}

fn main() {
    let stdin = io::stdin();
    let mut w = io::BufWriter::new(io::stdout().lock());
    for line in stdin.lock().lines() {
        let line = line.unwrap();
        let mut it = line.split_whitespace();
        let sortmode: u32 = it.next().unwrap().parse().unwrap();
        let uniq: u32 = it.next().unwrap().parse().unwrap();
        let tindex: u32 = it.next().unwrap().parse().unwrap();
        let ftype: u8 = it.next().unwrap().parse().unwrap();
        let nx = unhex(it.next().unwrap());
        let dist = h2d(it.next().unwrap());
        let dir = h2d(it.next().unwrap());
        let lon = h2d(it.next().unwrap());
        let lat = h2d(it.next().unwrap());
        let n: u32 = it.next().unwrap().parse().unwrap();
        let mut wps = Waypoints::new();
        for _ in 0..n {
            let lo = h2d(it.next().unwrap());
            let la = h2d(it.next().unwrap());
            let nm = unhex(it.next().unwrap());
            let typ: u32 = it.next().unwrap().parse().unwrap();
            let fl: u32 = it.next().unwrap().parse().unwrap();
            let org: u32 = it.next().unwrap().parse().unwrap();
            let mut wp = Waypoint::new(geo_native(lo, la));
            wp.name = nm;
            wp.type_ = wtype(typ);
            wp.flags.turn_point = fl & 1 != 0;
            wp.flags.home = fl & 2 != 0;
            wp.flags.start_point = fl & 4 != 0;
            wp.flags.finish_point = fl & 8 != 0;
            wp.flags.watched = fl & 16 != 0;
            wp.origin = worigin(org);
            wps.append_new(wp);
        }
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
        if uniq == 2 {
            builder.visit(&wps, &mut list);
        }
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
        writeln!(w, "{}", o).unwrap();
    }
}
