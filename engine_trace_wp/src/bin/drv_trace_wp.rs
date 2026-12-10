// SPDX-License-Identifier: GPL-2.0-or-later
// Übersetzt aus OpenSoar/XCSoar (Copyright The XCSoar Project)
// Treiber: gleiches Zeilenprotokoll wie vergleich/drv_trace_wp.cpp.

use basis_core::TimeStamp;
use engine_trace_wp::trace::point::Time;
use engine_trace_wp::trace::{Trace, TracePoint, TracePointVector, TracePointerVector};
use engine_trace_wp::util::quad_tree::{Point, QtIter, QuadAccessor, QuadTree};
use engine_trace_wp::util::serial::Serial;
use engine_trace_wp::util::string_util::StringParser;
use engine_trace_wp::waypoint::runway::Runway;
use engine_trace_wp::waypoint::{RadioFrequency, Waypoint, WaypointOrigin, WaypointPtr, WaypointType, Waypoints};
use geo_core::flat::FlatGeoPoint;
use geo_core::GeoPoint;
use math_core::Angle;
use std::fmt::Write as _;
use std::io::{self, BufRead};
use std::rc::Rc;
use engine_glide::{AircraftState, GlidePolar, GlideResult};
use engine_task::abstract_task::AbstractTask;
use engine_task::ordered::validation_error::TaskValidationErrorSet;
use engine_task::stats::{DistanceStat, ElementStat, TaskStats};
use engine_task::unordered::{AbortIntersectionTest, AbortTask, AlternateTask, GotoTask};
use engine_task::waypoint_source::WaypointSource;
use engine_task::TaskBehaviour;
use engine_trace_wp::waypoint::WaypointsAdapter;
use geo_core::{AGeoPoint, GeoVector};
use basis_core::TimeStamp as BTimeStamp;

thread_local! { static SJ: std::cell::RefCell<Serial> = std::cell::RefCell::new(Serial::default()); }
fn hex_to_double(s: &str) -> f64 {
    f64::from_bits(u64::from_str_radix(s, 16).unwrap())
}

fn double_to_hex(d: f64) -> String {
    format!("{:016x}", d.to_bits())
}

fn unhex(s: &str) -> String {
    let b = s.as_bytes();
    let mut r = Vec::new();
    let mut i = 1;
    while i + 2 <= b.len() {
        r.push(u8::from_str_radix(&s[i..i + 2], 16).unwrap());
        i += 2;
    }
    // nur ASCII wird erzeugt
    String::from_utf8(r).unwrap()
}

fn tohex(s: &[u8]) -> String {
    let mut r = String::from("x");
    for c in s {
        write!(r, "{:02x}", c).unwrap();
    }
    r
}

fn geo(lon: f64, lat: f64) -> GeoPoint {
    GeoPoint::new(Angle::degrees(lon), Angle::degrees(lat))
}

fn idstr(p: &Option<WaypointPtr>) -> String {
    match p {
        Some(p) => p.0.borrow().id.to_string(),
        None => "-".to_string(),
    }
}

fn origin_from(i: i32) -> WaypointOrigin {
    match i {
        0 => WaypointOrigin::None,
        1 => WaypointOrigin::User,
        2 => WaypointOrigin::Primary,
        3 => WaypointOrigin::Additional,
        4 => WaypointOrigin::Watched,
        _ => WaypointOrigin::Map,
    }
}

fn make_wp(it: &mut std::str::SplitWhitespace) -> Waypoint {
    let a: Vec<&str> = (0..10).map(|_| it.next().unwrap()).collect();
    let mut w = Waypoint::new(geo(hex_to_double(a[0]), hex_to_double(a[1])));
    w.elevation = hex_to_double(a[2]);
    w.has_elevation = a[3].parse::<i32>().unwrap() != 0;
    w.type_ = WaypointType::from_index(a[4].parse().unwrap());
    w.origin = origin_from(a[5].parse().unwrap());
    w.name = unhex(a[6]).into_bytes();
    w.shortname = unhex(a[7]).into_bytes();
    let f: i32 = a[8].parse().unwrap();
    w.flags.turn_point = f & 1 != 0;
    w.flags.home = f & 2 != 0;
    w.flags.start_point = f & 4 != 0;
    w.flags.finish_point = f & 8 != 0;
    w.flags.watched = f & 16 != 0;
    w.original_id = a[9].parse().unwrap();
    w.id = 0;
    w.flat_location = FlatGeoPoint::new(0, 0);
    w
}

fn ids_to(out: &mut String, ids: &[u32]) {
    if ids.is_empty() {
        out.push('-');
    } else {
        let v: Vec<String> = ids.iter().map(|i| i.to_string()).collect();
        out.push_str(&v.join(","));
    }
}

fn run_waypoints(it: &mut std::str::SplitWhitespace) -> String {
    let mut wps = Waypoints::default();
    let mut out = String::new();
    while let Some(op) = it.next() {
        match op {
            "A" => {
                let w = make_wp(it);
                let p = wps.append_new(w);
                write!(out, " a{}", p.0.borrow().id).unwrap();
            }
            "O" => {
                wps.optimise();
                write!(out, " o{}{}", wps.size(), if wps.waypoint_tree.have_bounds() { "b" } else { "n" }).unwrap();
            }
            "N" => {
                let n = unhex(it.next().unwrap());
                write!(out, " n{}", idstr(&wps.lookup_name(&n))).unwrap();
            }
            "V" => {
                let n = unhex(it.next().unwrap());
                out.push_str(" v");
                let mut ids = Vec::new();
                wps.visit_name_prefix(&n, |p| ids.push(p.0.borrow().id));
                ids_to(&mut out, &ids);
            }
            "G" | "L" | "R" | "K" => {
                let a = hex_to_double(it.next().unwrap());
                let b = hex_to_double(it.next().unwrap());
                let c = hex_to_double(it.next().unwrap());
                let loc = geo(a, b);
                let ch = (op.as_bytes()[0] + 32) as char;
                if !wps.is_empty() && !wps.task_projection.projection.is_valid() {
                    write!(out, " {}skip", ch).unwrap();
                    continue;
                }
                write!(out, " {}", ch).unwrap();
                match op {
                    "G" => out.push_str(&idstr(&wps.get_nearest(&loc, c))),
                    "L" => out.push_str(&idstr(&wps.get_nearest_landable(&loc, c))),
                    "K" => out.push_str(&idstr(&wps.lookup_location(&loc, c))),
                    _ => {
                        let mut ids = Vec::new();
                        wps.visit_within_range(&loc, c, |p| ids.push(p.0.borrow().id));
                        ids_to(&mut out, &ids);
                    }
                }
            }
            "I" => {
                let id: u32 = it.next().unwrap().parse().unwrap();
                write!(out, " i{}", idstr(&wps.lookup_id(id))).unwrap();
            }
            "H" => {
                let id: u32 = it.next().unwrap().parse().unwrap();
                write!(out, " h{}", if wps.set_home(id) { 1 } else { 0 }).unwrap();
            }
            "F" => {
                let f = wps.find_home();
                write!(out, " f{}/{}", idstr(&f), idstr(&wps.get_home())).unwrap();
            }
            "S" => {
                let n = unhex(it.next().unwrap());
                let ml: usize = it.next().unwrap().parse().unwrap();
                match wps.suggest_name_prefix(&n, ml) {
                    Some(r) => write!(out, " s{}", tohex(&r)).unwrap(),
                    None => out.push_str(" s-"),
                }
            }
            "C" => {
                let w = make_wp(it);
                let np = WaypointPtr::new(w);
                let r = wps.check_exists_or_append(np.clone());
                write!(out, " c{}{}", r.0.borrow().id, if r == np { "n" } else { "o" }).unwrap();
            }
            "ZA" => {
                let w = make_wp(it);
                let np = WaypointPtr::new(w);
                let size_before = wps.size();
                let adapter = WaypointsAdapter::new(std::mem::take(&mut wps));
                let input = adapter.to_task_ptr(&np);
                let r = adapter.check_exists_or_append(input.clone());
                wps = adapter.into_waypoints();
                write!(
                    out,
                    " z{}{}:{}:{}:{}:{}:{}:{}:{}:{}{}{}{}{}:{}:{}",
                    r.id.get(),
                    if wps.size() > size_before { "n" } else { "o" },
                    wps.size(),
                    r.waypoint_type as u8,
                    hx(r.elevation),
                    r.has_elevation as u8,
                    tohex(&r.name),
                    tohex(&r.shortname),
                    r.original_id,
                    r.flags.turn_point as u8,
                    r.flags.home as u8,
                    r.flags.start_point as u8,
                    r.flags.finish_point as u8,
                    r.flags.watched as u8,
                    hx(r.location.longitude.native_value()),
                    hx(r.location.latitude.native_value())
                )
                .unwrap();
            }
            "T" => {
                let a = hex_to_double(it.next().unwrap());
                let b = hex_to_double(it.next().unwrap());
                let c = hex_to_double(it.next().unwrap());
                let loc = geo(a, b);
                let old = wps.lookup_name("(takeoff)");
                if !wps.is_empty() && !wps.task_projection.projection.is_valid() {
                    out.push_str(" tskip");
                    continue;
                }
                if old.is_some() && !wps.waypoint_tree.have_bounds() {
                    out.push_str(" tskip");
                    continue;
                }
                wps.add_takeoff_point(loc, c);
                write!(out, " t{}", wps.size()).unwrap();
            }
            "E" => {
                let id: u32 = it.next().unwrap().parse().unwrap();
                match wps.lookup_id(id) {
                    None => out.push_str(" enone"),
                    Some(p) => {
                        if !wps.waypoint_tree.have_bounds() {
                            out.push_str(" eskip");
                        } else {
                            wps.erase(p);
                            write!(out, " e{}", wps.size()).unwrap();
                        }
                    }
                }
            }
            "X" => {
                let id: u32 = it.next().unwrap().parse().unwrap();
                let mut r = make_wp(it);
                match wps.lookup_id(id) {
                    None => out.push_str(" xnone"),
                    Some(p) => {
                        if !wps.waypoint_tree.have_bounds() {
                            out.push_str(" xskip");
                            continue;
                        }
                        r.project(&wps.task_projection.projection);
                        let pt = Point::new(r.flat_location.x, r.flat_location.y);
                        if !wps.waypoint_tree.is_within_bounds_point(&pt) {
                            out.push_str(" xskip");
                            continue;
                        }
                        let oid = p.0.borrow().id;
                        wps.replace(&p, r);
                        write!(out, " x{}:{}", wps.size(), oid).unwrap();
                    }
                }
            }
            "D" => {
                wps.erase_user_markers();
                write!(out, " d{}", wps.size()).unwrap();
            }
            "Y" => {
                // RadioFrequency (Clear/Offset/Convert/Parse/Format)
                let khz: u32 = it.next().unwrap().parse().unwrap();
                let off: i32 = it.next().unwrap().parse().unwrap();
                let m = hex_to_double(it.next().unwrap());
                let t = unhex(it.next().unwrap());
                let fmt = |o: &mut String, r: &RadioFrequency| { write!(o, ":{}", r.format().unwrap_or_else(|| "-".into())).unwrap(); };
                let mut f = RadioFrequency::from_kilo_hertz(khz);
                write!(out, " y{}", f.is_defined() as u8).unwrap(); fmt(&mut out, &f);
                if f.is_defined() { f.offset_kilo_hertz(off); fmt(&mut out, &f); }
                fmt(&mut out, &RadioFrequency::convert(m));
                let mut g = RadioFrequency::parse(&t); fmt(&mut out, &g);
                g.clear(); write!(out, ":{}", g.is_defined() as u8).unwrap(); fmt(&mut out, &g);
                fmt(&mut out, &RadioFrequency::from_mega_kilo_hertz(khz / 1000, khz % 1000));
            }
            "PW" => {
                let id: u32 = it.next().unwrap().parse().unwrap();
                let id2: u32 = it.next().unwrap().parse().unwrap();
                let fx: i32 = it.next().unwrap().parse().unwrap();
                let fy: i32 = it.next().unwrap().parse().unwrap();
                let p = wps.lookup_id(id);
                let q = wps.lookup_id(id2);
                match p {
                    None => out.push_str(" pwnone"),
                    Some(p) => {
                        let w = p.0.borrow();
                        write!(
                            out,
                            " pw{}{}{}{}:{}:{}",
                            w.is_airport() as u8,
                            w.is_turnpoint() as u8,
                            w.is_startpoint() as u8,
                            w.is_finishpoint() as u8,
                            double_to_hex(w.get_elevation_or_zero()),
                            w.flat_location_initialised as u8
                        )
                        .unwrap();
                        if w.flat_location_initialised {
                            write!(out, ":{}", w.flat_distance_to(&FlatGeoPoint::new(fx, fy))).unwrap();
                        }
                        if let Some(q) = q {
                            write!(out, ":{}", (*w == *q.0.borrow()) as u8).unwrap();
                        }
                    }
                }
            }
            "RW" => {
                let n: u32 = it.next().unwrap().parse().unwrap();
                let mut rw = Runway::null();
                out.push_str(" rw");
                for _ in 0..n {
                    let o: i32 = it.next().unwrap().parse().unwrap();
                    let a = it.next().unwrap();
                    match o {
                        0 => rw.clear(),
                        1 => rw.clear_direction(),
                        2 => rw.set_direction(Angle::degrees(hex_to_double(a))),
                        3 => rw.set_direction_degrees(a.parse().unwrap()),
                        _ => rw.set_length(a.parse().unwrap()),
                    }
                    write!(out, ":{}{}", rw.is_direction_defined() as u8, rw.is_length_defined() as u8).unwrap();
                    if rw.is_direction_defined() {
                        write!(
                            out,
                            ",{},{},{}",
                            double_to_hex(rw.get_direction().native_value()),
                            rw.get_direction_degrees(),
                            rw.get_direction_name()
                        )
                        .unwrap();
                    }
                    if rw.is_length_defined() {
                        write!(out, ",{}", rw.get_length()).unwrap();
                    }
                }
            }
            "TP" => {
                let a: Vec<&str> = (0..7).map(|_| it.next().unwrap()).collect();
                let mut s1 = AircraftState::blank();
                s1.time = BTimeStamp::new(hex_to_double(a[0]));
                s1.location = GeoPoint::new(Angle::native(hex_to_double(a[2])), Angle::native(hex_to_double(a[1])));
                s1.altitude = hex_to_double(a[3]);
                s1.altitude_agl = hex_to_double(a[4]);
                s1.netto_vario = hex_to_double(a[5]);
                let mut s2 = s1;
                s2.time = BTimeStamp::new(hex_to_double(a[0]) + hex_to_double(a[6]));
                let mut t1 = TracePoint::from_aircraft_state(&s1);
                let t2 = TracePoint::from_aircraft_state(&s2);
                write!(
                    out,
                    " tp{}{},{},{},{},{},{},{}{},{}",
                    t1.is_defined() as u8,
                    t1.get_time(),
                    double_to_hex(t1.get_altitude()),
                    t1.get_integer_altitude(),
                    double_to_hex(t1.get_vario()),
                    double_to_hex(t1.calculate_drift(BTimeStamp::new(100000.0))),
                    t1.get_engine_noise_level(),
                    t2.is_newer_than(&t1) as u8,
                    t1.is_older_than(&t2) as u8,
                    t2.delta_time(&t1)
                )
                .unwrap();
                let inv = TracePoint::invalid();
                write!(out, ",{}", inv.is_defined() as u8).unwrap();
                t1.clear();
                write!(out, ",{}", t1.is_defined() as u8).unwrap();
                let mut t3 = t2;
                t3.set_invalid();
                write!(out, ",{}", t3.is_valid() as u8).unwrap();
            }
            "YP" => {
                let t = unhex(it.next().unwrap());
                let mut sp = StringParser::new(&t);
                let r = RadioFrequency::parse_parser(&mut sp);
                write!(out, " yp{}:{}:{}", r.is_defined() as u8, if r.is_defined() { r.get_kilo_hertz() } else { 0 }, tohex(sp.c_str())).unwrap();
            }
            "J" => {
                let a = it.next().unwrap();
                let b = it.next().unwrap();
                let cw = Waypoints::create(geo(hex_to_double(a), hex_to_double(b)));
                let cur = *wps.get_serial();
                let same = SJ.with(|s| *s.borrow() == cur);
                write!(out, " j{}{}:{}:{}:{}", if same { 0 } else { 1 }, cw.origin as i32, cw.original_id, double_to_hex(cw.location.longitude.native_value()), double_to_hex(cw.location.latitude.native_value())).unwrap();
                SJ.with(|s| *s.borrow_mut() = cur);
            }
            "Z" => {
                wps.clear();
                out.push_str(" z");
            }
            "W" => {
                write!(out, " w{}{}:", wps.size(), if wps.waypoint_tree.have_bounds() { "b" } else { "n" }).unwrap();
                let mut first = true;
                for p in wps.iter() {
                    let w = p.0.borrow();
                    if !first {
                        out.push(',');
                    }
                    write!(out, "{}", w.id).unwrap();
                    if w.flat_location_initialised {
                        write!(out, "@{}_{}", w.flat_location.x, w.flat_location.y).unwrap();
                    }
                    write!(out, "f{}{}", if w.flags.home { 1 } else { 0 }, if w.flags.watched { 1 } else { 0 }).unwrap();
                    first = false;
                }
                let h = wps.get_home().map(|h| h.0.borrow().id).unwrap_or(0);
                write!(out, "|{}", h).unwrap();
            }
            _ => panic!("unbekannte Operation {}", op),
        }
    }
    out
}

fn dump_trace(t: &Trace, out: &mut String, sa: &mut Serial, sm: &mut Serial) {
    write!(
        out,
        " q{}{}{}",
        t.size(),
        if t.get_append_serial().get() == sa.get() { "a0" } else { "a1" },
        if t.get_modify_serial().get() == sm.get() { "m0" } else { "m1" }
    )
    .unwrap();
    *sa = *t.get_append_serial();
    *sm = *t.get_modify_serial();
    write!(out, "|{},{}|", t.get_average_delta_distance(), t.get_average_delta_time()).unwrap();
    let mut any = false;
    for td in t.deltas() {
        let p = &td.point;
        if any {
            out.push(';');
        }
        write!(
            out,
            "{},{},{},{:016x},{:016x},{:016x},{},{},{}",
            p.get_time(),
            p.flat_location.x,
            p.flat_location.y,
            p.get_altitude().to_bits(),
            p.get_vario().to_bits(),
            p.calculate_drift(TimeStamp::new(100000.0)).to_bits(),
            td.elim_time,
            td.elim_distance,
            td.delta_distance
        )
        .unwrap();
        any = true;
    }
    out.push('|');
    any = false;
    for k in t.delta_order() {
        if any {
            out.push(',');
        }
        write!(out, "{}", k.2).unwrap();
        any = true;
    }
}

fn run_trace(it: &mut std::str::SplitWhitespace) -> String {
    let mut out = String::new();
    let no_thin: Time = it.next().unwrap().parse().unwrap();
    let max_time: Time = it.next().unwrap().parse().unwrap();
    let max_size: u32 = it.next().unwrap().parse().unwrap();
    let mut trace = if no_thin == 0 && max_time == u32::MAX && max_size == 1000 {
        Trace::with_defaults()
    } else {
        Trace::new(no_thin, max_time, max_size)
    };
    let mut sa = Serial::new();
    let mut sm = Serial::new();
    let mut pv_mod = Serial::new();
    let mut pv = TracePointerVector::new();
    let mut pv_dirty = false;
    while let Some(op) = it.next() {
        match op {
            "P" => {
                let t: u32 = it.next().unwrap().parse().unwrap();
                let lo = hex_to_double(it.next().unwrap());
                let la = hex_to_double(it.next().unwrap());
                let al = hex_to_double(it.next().unwrap());
                let va = hex_to_double(it.next().unwrap());
                let dr: u32 = it.next().unwrap().parse().unwrap();
                let p = TracePoint::new_f64(geo(lo, la), t, al, va, dr);
                trace.push_back(&p);
                dump_trace(&trace, &mut out, &mut sa, &mut sm);
            }
            "EE" | "EL" => {
                let d = hex_to_double(it.next().unwrap());
                if op == "EE" {
                    trace.erase_earlier_than(TimeStamp::new(d));
                } else {
                    if trace.empty() || (d as u32) == 0 {
                        out.push_str(" lskip");
                        continue;
                    }
                    trace.erase_later_than(TimeStamp::new(d));
                    pv_dirty = true;
                }
                dump_trace(&trace, &mut out, &mut sa, &mut sm);
            }
            "C" => {
                trace.clear();
                dump_trace(&trace, &mut out, &mut sa, &mut sm);
            }
            "GP" => {
                let mut v = TracePointVector::new();
                trace.get_points(&mut v);
                out.push_str(" gp");
                for p in &v.0 {
                    write!(out, ",{}", p.get_time()).unwrap();
                }
            }
            "GR" => {
                let mt: u32 = it.next().unwrap().parse().unwrap();
                let lo = hex_to_double(it.next().unwrap());
                let la = hex_to_double(it.next().unwrap());
                let re = hex_to_double(it.next().unwrap());
                let mut v = TracePointVector::new();
                trace.get_points_resolution(&mut v, mt, &geo(lo, la), re);
                out.push_str(" gr");
                for p in &v.0 {
                    write!(out, ",{}", p.get_time()).unwrap();
                }
            }
            "GQ" => {
                trace.get_points_pointer(&mut pv);
                pv_mod = *trace.get_modify_serial();
                pv_dirty = false;
                out.push_str(" gq");
                for p in &pv.0 {
                    write!(out, ",{}", p.get_time()).unwrap();
                }
            }
            "SY" => {
                if pv_dirty || pv_mod != *trace.get_modify_serial() {
                    pv.0.clear();
                }
                let ch = trace.sync_points(&mut pv);
                pv_mod = *trace.get_modify_serial();
                pv_dirty = false;
                write!(out, " sy{}", if ch { 1 } else { 0 }).unwrap();
                for p in &pv.0 {
                    write!(out, ",{}", p.get_time()).unwrap();
                }
            }
            "PR" => {
                let re = hex_to_double(it.next().unwrap());
                if trace.empty() {
                    out.push_str(" pskip");
                    continue;
                }
                write!(out, " pr{}", trace.project_range(&GeoPoint::invalid(), re)).unwrap();
            }
            "RT" => {
                let t: u32 = it.next().unwrap().parse().unwrap();
                write!(out, " rt{}", trace.get_recent_time(t)).unwrap();
            }
            "ED" => {
                let target: u32 = it.next().unwrap().parse().unwrap();
                let recent: u32 = it.next().unwrap().parse().unwrap();
                let rt = trace.get_recent_time(recent);
                let removable = trace.deltas().iter().filter(|td| !td.is_edge() && td.point.get_time() < rt).count() as u32;
                if trace.size() > 2 && trace.size() > target && removable < trace.size() - target {
                    out.push_str(" edskip");
                    continue;
                }
                write!(out, " ed{}", trace.erase_delta(target, recent) as u8).unwrap();
                dump_trace(&trace, &mut out, &mut sa, &mut sm);
            }
            "ES" | "EM" => {
                let t: u32 = it.next().unwrap().parse().unwrap();
                if op == "ES" {
                    write!(out, " es{}", trace.erase_earlier_than_secs(t) as u8).unwrap();
                } else {
                    if trace.empty() || t == 0 {
                        out.push_str(" mskip");
                        continue;
                    }
                    trace.erase_later_than_secs(t);
                    pv_dirty = true;
                    out.push_str(" em");
                }
                dump_trace(&trace, &mut out, &mut sa, &mut sm);
            }
            "SB" => {
                let mut v = TracePointVector::new();
                trace.get_points(&mut v);
                let mut b = geo_core::GeoBounds::invalid();
                v.scan_bounds(&mut b);
                write!(out, " sb{}", b.is_valid() as u8).unwrap();
                if b.is_valid() {
                    write!(out, ",{},{},{},{}", hx(b.get_west().native_value()), hx(b.get_east().native_value()), hx(b.get_north().native_value()), hx(b.get_south().native_value())).unwrap();
                }
            }
            "GG" => {
                let nt: u32 = it.next().unwrap().parse().unwrap();
                write!(
                    out,
                    " gg{},{},{},{},{}",
                    trace.get_max_size(),
                    trace.get_no_thin_time(),
                    trace.get_projection().projection.is_valid() as u8,
                    trace.calc_average_delta_distance(nt),
                    trace.calc_average_delta_time(nt)
                )
                .unwrap();
            }
            "FB" => {
                if trace.empty() {
                    out.push_str(" fskip");
                    continue;
                }
                write!(out, " fb{},{}", trace.front().get_time(), trace.back().get_time()).unwrap();
            }
            _ => panic!("unbekannte Operation {}", op),
        }
    }
    out
}

/* ---- W4B2: Abbruch-/Ziel-/Ausweichaufgabe ueber echte Waypoints ---- */
fn hx(d: f64) -> String {
    format!("{:016x}", d.to_bits())
}

fn u_gr(o: &mut String, r: &GlideResult) {
    let mut r = r.clone();
    if !r.is_defined() {
        r.head_wind = 0.0;
        r.v_opt = 0.0;
        r.min_arrival_altitude = 0.0;
        r.vector = GeoVector::invalid();
        r.pure_glide_min_arrival_altitude = 0.0;
        r.pure_glide_height = 0.0;
        r.pure_glide_altitude_difference = 0.0;
        r.cruise_track_bearing = Angle::zero();
        r.effective_wind_angle = Angle::zero();
        r.height_climb = 0.0;
        r.height_glide = 0.0;
        r.time_elapsed = 0.0;
        r.time_virtual = 0.0;
        r.altitude_difference = 0.0;
        r.effective_wind_speed = 0.0;
    } else if !r.is_ok() {
        r.cruise_track_bearing = Angle::zero();
        r.time_virtual = 0.0;
        r.pure_glide_height = 0.0;
        r.height_climb = 0.0;
        r.height_glide = 0.0;
        r.time_elapsed = 0.0;
        r.pure_glide_altitude_difference = 0.0;
        r.head_wind = 0.0;
        r.v_opt = 0.0;
    } else {
        r.cruise_track_bearing = Angle::zero();
        r.time_virtual = 0.0;
    }
    write!(
        o,
        " {} {} {} {} {} {} {} {} {} {} {} {} {}",
        r.is_ok() as u8,
        r.validity as u32,
        hx(r.v_opt),
        hx(r.vector.distance),
        hx(r.vector.bearing.native_value()),
        hx(r.time_elapsed),
        hx(r.time_virtual),
        hx(r.height_climb),
        hx(r.height_glide),
        hx(r.altitude_difference),
        hx(r.min_arrival_altitude),
        hx(r.pure_glide_height),
        hx(r.head_wind)
    )
    .unwrap();
}

fn u_gv(o: &mut String, v: &GeoVector) {
    write!(o, " {} {}", hx(v.distance), hx(v.bearing.native_value())).unwrap();
}

fn u_gp(o: &mut String, p: &GeoPoint) {
    write!(o, " {} {}", hx(p.longitude.native_value()), hx(p.latitude.native_value())).unwrap();
}

fn u_ds(o: &mut String, d: &DistanceStat) {
    write!(o, " {} {} {}", hx(d.distance), hx(d.speed), hx(d.speed_incremental)).unwrap();
}

fn u_es(o: &mut String, e: &ElementStat) {
    u_gp(o, &e.location_remaining);
    u_gv(o, &e.vector_remaining);
    u_gv(o, &e.next_leg_vector);
    write!(
        o,
        " {} {} {} {} {} {}",
        hx(e.time_started.value),
        hx(e.time_elapsed),
        hx(e.time_remaining_now),
        hx(e.time_remaining_start),
        hx(e.time_planned),
        hx(e.gradient)
    )
    .unwrap();
    u_ds(o, &e.remaining_effective);
    u_ds(o, &e.remaining);
    u_ds(o, &e.planned);
    u_ds(o, &e.travelled);
    u_ds(o, &e.pirker);
    u_gr(o, &e.solution_planned);
    u_gr(o, &e.solution_travelled);
    u_gr(o, &e.solution_remaining);
    u_gr(o, &e.solution_mc0);
}

fn u_stats(o: &mut String, s: &TaskStats) {
    write!(
        o,
        " {} {}{}{}{}{}{}{}{}",
        s.active_index,
        s.task_valid as u8,
        s.has_targets as u8,
        s.is_mat as u8,
        s.has_optional_starts as u8,
        s.task_finished as u8,
        s.inside_oz as u8,
        s.need_to_arm as u8,
        s.flight_mode_final_glide as u8
    )
    .unwrap();
    write!(
        o,
        " {} {} {} {} {} {} {} {} {} {} {}",
        hx(s.glide_required),
        hx(s.cruise_efficiency),
        hx(s.effective_mc),
        hx(s.mc_best),
        hx(s.distance_nominal),
        hx(s.distance_max_total),
        hx(s.distance_max),
        hx(s.distance_min),
        hx(s.distance_scored),
        hx(s.inst_speed_slow),
        hx(s.inst_speed_fast)
    )
    .unwrap();
    u_es(o, &s.total);
    u_es(o, &s.current_leg);
    let started = s.start.has_started();
    let (sa, sg) = if started { (s.start.altitude, s.start.ground_speed) } else { (0.0, 0.0) };
    write!(o, " {} {} {}", hx(s.start.time.value), hx(sa), hx(sg)).unwrap();
}

struct UTestIntersection(f64);

impl AbortIntersectionTest for UTestIntersection {
    fn intersects(&self, d: &AGeoPoint) -> bool {
        d.altitude < self.0
    }
}

enum UTask {
    Abort(AbortTask),
    Alt(AlternateTask),
    Goto(GotoTask),
}

impl UTask {
    fn t(&mut self) -> &mut dyn AbstractTask {
        match self {
            UTask::Abort(t) => t,
            UTask::Alt(t) => t,
            UTask::Goto(t) => t,
        }
    }
    fn tr(&self) -> &dyn AbstractTask {
        match self {
            UTask::Abort(t) => t,
            UTask::Alt(t) => t,
            UTask::Goto(t) => t,
        }
    }
    fn abort(&self) -> Option<&AbortTask> {
        match self {
            UTask::Abort(t) => Some(t),
            UTask::Alt(t) => Some(t.abort()),
            UTask::Goto(_) => None,
        }
    }
}

fn run_unordered(it: &mut std::str::SplitWhitespace) -> String {
    let mut out = String::new();
    let mc = hex_to_double(it.next().unwrap());
    let bugs = hex_to_double(it.next().unwrap());
    let ballast = hex_to_double(it.next().unwrap());
    let mut gp = GlidePolar::new(0.0, bugs, ballast);
    gp.set_mc(mc);
    let mut tb = TaskBehaviour::default();
    tb.set_defaults();
    let mut wps = Waypoints::new();
    let nwp: u32 = it.next().unwrap().parse().unwrap();
    for _ in 0..nwp {
        let w = make_wp(it);
        wps.append_new(w);
    }
    wps.optimise();
    let home: u32 = it.next().unwrap().parse().unwrap();
    if home > 0 {
        wps.set_home(home);
    }
    let adapter = Rc::new(WaypointsAdapter::new(wps));
    let src: Rc<dyn WaypointSource> = adapter.clone();

    let mut now = AircraftState::blank();
    let mut last = AircraftState::blank();
    let mut have_state = false;
    let mut task: Option<UTask> = None;
    let mut isect: Option<Rc<UTestIntersection>> = None;
    while let Some(op) = it.next() {
        match op {
            "ST" => {
                let mut s = AircraftState::blank();
                s.time = BTimeStamp::new(hex_to_double(it.next().unwrap()));
                let lon = hex_to_double(it.next().unwrap());
                let lat = hex_to_double(it.next().unwrap());
                s.location = geo(lon, lat);
                s.altitude = hex_to_double(it.next().unwrap());
                s.ground_speed = hex_to_double(it.next().unwrap());
                s.true_airspeed = s.ground_speed;
                s.track = Angle::native(hex_to_double(it.next().unwrap()));
                let wb = hex_to_double(it.next().unwrap());
                let wn = hex_to_double(it.next().unwrap());
                s.wind = geo_core::SpeedVector::new(Angle::native(wb), wn);
                s.flying = it.next().unwrap().parse::<i32>().unwrap() != 0;
                last = if have_state { now } else { s };
                now = s;
                have_state = true;
            }
            "AA" | "LA" | "GA" => {
                let act = it.next().unwrap().parse::<i32>().unwrap() != 0;
                let mut t = match op {
                    "AA" => UTask::Abort(AbortTask::new(&tb, src.clone())),
                    "LA" => UTask::Alt(AlternateTask::new(&tb, src.clone())),
                    _ => UTask::Goto(GotoTask::new(&tb, src.clone())),
                };
                match &mut t {
                    UTask::Abort(a) => {
                        a.set_active(act);
                        if let Some(i) = &isect {
                            a.set_intersection_test(Some(i.clone()));
                        }
                    }
                    UTask::Alt(a) => {
                        a.abort_mut().set_active(act);
                        if let Some(i) = &isect {
                            a.abort_mut().set_intersection_test(Some(i.clone()));
                        }
                    }
                    UTask::Goto(_) => {}
                }
                t.t().reset();
                task = Some(t);
                write!(out, " c{}", op).unwrap();
            }
            "AI" => {
                let thr = hex_to_double(it.next().unwrap());
                let i = Rc::new(UTestIntersection(thr));
                isect = Some(i.clone());
                match &mut task {
                    Some(UTask::Abort(a)) => a.set_intersection_test(Some(i)),
                    Some(UTask::Alt(a)) => a.abort_mut().set_intersection_test(Some(i)),
                    _ => {}
                }
            }
            "UP" => {
                if let (Some(t), true) = (&mut task, have_state) {
                    let r = t.t().update(&now, &last, &gp);
                    write!(out, " u{}", r as u8).unwrap();
                    u_stats(&mut out, t.tr().get_stats());
                }
            }
            "RP" => {
                if let (Some(t), true) = (&mut task, have_state) {
                    if let UTask::Goto(g) = &*t
                        && g.task_size() == 0 {
                            out.push_str(" rg0");
                            continue;
                        }
                    let es: TaskValidationErrorSet = t.tr().check_task();
                    write!(out, " r{} {}", es.0, t.tr().get_active_task_point_index()).unwrap();
                    let mut best = 0.0;
                    let okb = t.tr().calc_best_mc(&now, &gp, &mut best);
                    write!(out, " {} {}", okb as u8, hx(best)).unwrap();
                    write!(out, " {}", hx(t.tr().calc_required_glide(&now, &gp))).unwrap();
                    write!(out, " {}", hx(t.tr().scan_distance_nominal())).unwrap();
                    write!(out, " {}", hx(t.t().scan_distance_remaining(&now.location))).unwrap();
                    write!(out, " {}", hx(t.tr().calc_gradient(&now))).unwrap();
                    let mut tot = GlideResult::blank();
                    let mut leg = GlideResult::blank();
                    tot.reset();
                    leg.reset();
                    t.t().glide_solution_remaining(&now, &gp, &mut tot, &mut leg);
                    u_gr(&mut out, &tot);
                    u_gr(&mut out, &leg);
                    if let Some(a) = t.abort() {
                        let home = a.get_home();
                        write!(out, " n{} h{}", a.task_size(), home.as_ref().map(|h| h.id.get() as i64).unwrap_or(-1)).unwrap();
                        u_gv(&mut out, &a.get_home_vector(&now));
                        write!(out, " rl{}", a.has_reachable_landable() as u8).unwrap();
                        for i in 0..a.task_size() as usize {
                            write!(out, " w{}", a.get_alternate(i).get_waypoint_ptr().id.get()).unwrap();
                            u_gr(&mut out, a.get_alternate_solution(i));
                        }
                    }
                    if let UTask::Alt(a) = t {
                        write!(out, " a{}", a.get_alternates().len()).unwrap();
                        for p in a.get_alternates() {
                            write!(out, " w{}", p.waypoint.id.get()).unwrap();
                            u_gr(&mut out, &p.solution);
                        }
                    }
                    if let UTask::Goto(g) = t {
                        write!(out, " g{}", g.task_size()).unwrap();
                    }
                }
            }
            "AS" => {
                let idx: u32 = it.next().unwrap().parse().unwrap();
                match &mut task {
                    Some(UTask::Abort(a)) => a.set_active_task_point(idx),
                    Some(UTask::Alt(a)) => a.abort_mut().set_active_task_point(idx),
                    Some(UTask::Goto(g)) => g.set_active_task_point(idx),
                    None => continue,
                }
                write!(out, " s{}", task.as_mut().unwrap().tr().get_active_task_point_index()).unwrap();
            }
            "AR" => {
                if let Some(t) = &mut task {
                    t.t().reset();
                    out.push_str(" z");
                }
            }
            "GD" => {
                let id: u32 = it.next().unwrap().parse().unwrap();
                if let Some(UTask::Goto(g)) = &mut task {
                    let w = adapter.waypoints().lookup_id(id);
                    match w {
                        Some(w) => {
                            let tw = adapter.to_task_ptr(&w);
                            write!(out, " d{}", g.do_goto(tw) as u8).unwrap();
                        }
                        None => out.push_str(" d2"),
                    }
                }
            }
            "GT" => {
                let lon = hex_to_double(it.next().unwrap());
                let lat = hex_to_double(it.next().unwrap());
                let ta = hex_to_double(it.next().unwrap());
                if let Some(UTask::Goto(g)) = &mut task {
                    write!(out, " t{}", g.takeoff_autotask(&geo(lon, lat), ta) as u8).unwrap();
                    if g.task_size() > 0 {
                        let tw = g.get_active_task_point().unwrap().get_waypoint_ptr();
                        write!(
                            out,
                            "w{}:{}:{}:{}",
                            hx(tw.elevation),
                            hx(tw.location.longitude.native_value()),
                            tw.waypoint_type as u32,
                            String::from_utf8_lossy(&tw.name)
                        )
                        .unwrap();
                    }
                }
            }
            "LD" => {
                let lon = hex_to_double(it.next().unwrap());
                let lat = hex_to_double(it.next().unwrap());
                if let Some(UTask::Alt(a)) = &mut task {
                    a.set_task_destination(&geo(lon, lat));
                }
            }
            "TB" => {
                let g = it.next().unwrap().parse::<i32>().unwrap() != 0;
                tb.goto_nonlandable = g;
                match &mut task {
                    Some(UTask::Abort(a)) => a.set_task_behaviour(&tb),
                    Some(UTask::Alt(a)) => a.set_task_behaviour(&tb),
                    Some(UTask::Goto(a)) => a.set_task_behaviour(&tb),
                    None => {}
                }
            }
            _ => panic!("unbekannte Operation {}", op),
        }
    }
    out
}


struct KItem {
    x: i32,
    y: i32,
    id: i32,
}
struct KAcc;
impl QuadAccessor<KItem> for KAcc {
    fn get_x(v: &KItem) -> i32 {
        v.x
    }
    fn get_y(v: &KItem) -> i32 {
        v.y
    }
}
type KT = QuadTree<KItem, KAcc>;
fn k_dump(t: &KT, o: &mut String) {
    write!(
        o,
        " z{}{}{}{}",
        t.size(),
        if t.is_empty() { "e" } else { "n" },
        if t.have_bounds() { "b" } else { "u" },
        if t.is_flat() { "f" } else { "s" }
    )
    .unwrap();
    if t.have_bounds() {
        let b = t.get_bounds();
        write!(o, "[{},{},{},{}]", b.left, b.top, b.right, b.bottom).unwrap();
    }
    o.push('|');
    let mut any = false;
    for v in t.iter() {
        write!(o, "{}{}@{}_{}", if any { ";" } else { "" }, v.id, v.x, v.y).unwrap();
        any = true;
    }
}
fn k_find(t: &KT, id: i32) -> QtIter {
    let mut it = t.begin();
    while it.leaf.is_some() {
        if t.get(&it).id == id {
            break;
        }
        it = t.next(&it);
    }
    it
}
fn run_quad(it: &mut std::str::SplitWhitespace) -> String {
    let mut t = KT::default();
    let mut o = String::new();
    fn ni(it: &mut std::str::SplitWhitespace) -> i32 {
        it.next().unwrap().parse().unwrap()
    }
    while let Some(op) = it.next() {
        match op {
            "q" | "s" | "d" | "a" | "n" => {
                let v = KItem { x: ni(it), y: ni(it), id: ni(it) };
                match op {
                    "q" => {
                        if t.is_flat() && !t.have_bounds() {
                            let id = t.add_quick(v);
                            write!(o, " q{}", t.value(id).id).unwrap();
                        } else {
                            o.push_str(" qs");
                            continue;
                        }
                    }
                    "s" => {
                        if t.is_flat() {
                            let id = t.add_scan(v);
                            write!(o, " s{}", t.value(id).id).unwrap();
                        } else {
                            o.push_str(" ss");
                            continue;
                        }
                    }
                    "d" => {
                        if t.have_bounds() && t.is_within_bounds(&v) {
                            let id = t.add_deep(v);
                            write!(o, " d{}", t.value(id).id).unwrap();
                        } else {
                            o.push_str(" ds");
                            continue;
                        }
                    }
                    "a" => {
                        let id = t.add(v);
                        write!(o, " a{}", t.value(id).id).unwrap();
                    }
                    _ => {
                        t.insert(v);
                        o.push_str(" n");
                    }
                }
            }
            "I" => {
                let v = KItem { x: ni(it), y: ni(it), id: ni(it) };
                write!(
                    o,
                    " I{}{}{}",
                    t.is_within_bounds_point(&Point::new(v.x, v.y)) as u8,
                    t.is_within_bounds(&v) as u8,
                    t.is_within_known_bounds(&v) as u8
                )
                .unwrap();
                continue;
            }
            "B" => {
                let (l, tp, r, b) = (ni(it), ni(it), ni(it), ni(it));
                if !t.have_bounds() && t.is_empty() && l != r && tp != b {
                    t.set_bounds(engine_trace_wp::util::quad_tree::Rectangle::new(l, tp, r, b));
                    o.push_str(" B");
                } else {
                    o.push_str(" Bs");
                    continue;
                }
            }
            "b" => {
                if t.is_flat() {
                    t.clear_bounds();
                    o.push_str(" b");
                } else {
                    o.push_str(" bs");
                    continue;
                }
            }
            "S" => {
                if t.is_flat() {
                    write!(o, " S{}", t.scan_bounds() as u8).unwrap();
                } else {
                    o.push_str(" Ss");
                    continue;
                }
            }
            "F" => {
                t.flatten();
                o.push_str(" F");
            }
            "O" => {
                t.optimise();
                o.push_str(" O");
            }
            "C" => {
                t.clear();
                o.push_str(" C");
            }
            "c" => {
                t.clear();
                o.push_str(" c");
            }
            "E" => {
                let (m, r) = (ni(it), ni(it));
                t.erase_if(|v| (v.id % m) == r);
                o.push_str(" E");
            }
            "X" => {
                let id = ni(it);
                let i = k_find(&t, id);
                if i.leaf.is_none() {
                    o.push_str(" X0");
                    continue;
                }
                t.erase(&i);
                o.push_str(" X1");
            }
            "P" => {
                let id = ni(it);
                let i = k_find(&t, id);
                if i.leaf.is_none() || !t.is_within_known_bounds(t.get(&i)) {
                    o.push_str(" P-");
                    continue;
                }
                let fp = t.find_pointer(i.leaf.unwrap());
                write!(o, " P{}{}", (fp == i) as u8, t.get(&fp).id).unwrap();
                continue;
            }
            "R" => {
                let id = ni(it);
                let nv = KItem { x: ni(it), y: ni(it), id: ni(it) };
                let i = k_find(&t, id);
                if i.leaf.is_none() || (t.have_bounds() && !t.is_within_bounds(&nv)) {
                    o.push_str(" R0");
                    continue;
                }
                t.replace(&i, nv);
                o.push_str(" R1");
            }
            "N" | "M" => {
                let (x, y) = (ni(it), ni(it));
                let r = ni(it) as u32;
                let res = if op == "N" {
                    t.find_nearest(&Point::new(x, y), r)
                } else {
                    let (m, k) = (ni(it), ni(it));
                    t.find_nearest_if(&Point::new(x, y), r, |v| (v.id % m) == k)
                };
                let idv = if res.0.leaf.is_none() { -1 } else { t.get(&res.0).id };
                write!(o, " {}{},{}", op, idv, res.1).unwrap();
                continue;
            }
            "V" => {
                let (x, y) = (ni(it), ni(it));
                let r = ni(it) as u32;
                o.push_str(" V");
                let mut ids = String::new();
                t.visit_within_range(&Point::new(x, y), r, |v| {
                    write!(ids, "{},", v.id).unwrap();
                });
                o.push_str(&ids);
                continue;
            }
            _ => panic!("unbekannte Operation {}", op),
        }
        k_dump(&t, &mut o);
    }
    o
}
fn run_radix(it: &mut std::str::SplitWhitespace) -> String {
    use engine_trace_wp::util::radix_tree::RadixTree;
    let mut t: RadixTree<i32> = RadixTree::new();
    let mut o = String::new();
    fn key(it: &mut std::str::SplitWhitespace) -> Vec<u8> {
        let k = it.next().unwrap();
        if k == "-" {
            Vec::new()
        } else {
            k.as_bytes().to_vec()
        }
    }
    fn ni(it: &mut std::str::SplitWhitespace) -> i32 {
        it.next().unwrap().parse().unwrap()
    }
    while let Some(op) = it.next() {
        match op {
            "a" => {
                let k = key(it);
                let v = ni(it);
                t.add(&k, &v);
                o.push_str(" a");
            }
            "r" => {
                let k = key(it);
                t.remove_key(&k);
                o.push_str(" r");
            }
            "v" => {
                let k = key(it);
                let v = ni(it);
                write!(o, " v{}", t.remove(&k, &v) as u8).unwrap();
            }
            "g" => {
                let k = key(it);
                write!(o, " g{}", t.get(&k).copied().unwrap_or(-1)).unwrap();
            }
            "i" => {
                let k = key(it);
                let m = ni(it);
                write!(o, " i{}", t.get_if(&k, |x| (x % m) == 0).copied().unwrap_or(-1)).unwrap();
            }
            "s" => {
                let k = key(it);
                let mx = ni(it) as usize;
                match t.suggest(&k, mx) {
                    Some(r) => write!(o, " s{}", String::from_utf8(r).unwrap()).unwrap(),
                    None => o.push_str(" s!"),
                }
            }
            "A" => {
                o.push_str(" A");
                let mut s = String::new();
                t.visit_all(|v| write!(s, "{},", v).unwrap());
                o.push_str(&s);
            }
            "P" => {
                o.push_str(" P");
                let mut s = String::new();
                t.visit_all_pairs(|k, v| write!(s, "{}:{},", String::from_utf8_lossy(k), v).unwrap());
                o.push_str(&s);
            }
            "F" => {
                let k = key(it);
                o.push_str(" F");
                let mut s = String::new();
                t.visit_prefix(&k, |v| write!(s, "{},", v).unwrap());
                o.push_str(&s);
            }
            "C" => {
                t.clear();
                o.push_str(" C");
            }
            _ => panic!("unbekannte Operation {}", op),
        }
    }
    o
}

fn main() {
    let stdin = io::stdin();
    for line in stdin.lock().lines() {
        let line = line.unwrap();
        let mut it = line.split_whitespace();
        let mode = it.next().unwrap_or("");
        let res = if mode == "W" {
            run_waypoints(&mut it)
        } else if mode == "Q" {
            run_trace(&mut it)
        } else if mode == "K" {
            run_quad(&mut it)
        } else if mode == "X" {
            run_radix(&mut it)
        } else if mode == "U" {
            run_unordered(&mut it)
        } else {
            String::new()
        };
        println!("{}", res);
    }
}
