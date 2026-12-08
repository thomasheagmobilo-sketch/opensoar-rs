// SPDX-License-Identifier: GPL-2.0-or-later
// Übersetzt aus OpenSoar/XCSoar (Copyright The XCSoar Project)
// Treiber k5_flarm (Rust-Seite); Format siehe vergleich/drv_k5_flarm.cpp.
use basis_core::{RoughAltitude, RoughAngle, RoughDistance, RoughSpeed, TimeStamp};
use flarm::calculations::FlarmCalculations;
use flarm::color::FlarmColor;
use flarm::computer::FlarmComputer;
use flarm::flarmnet::{FlarmNetRecord, load_file};
use flarm::global::FlarmGlobal;
use flarm::traffic_databases::TrafficDatabases;
use flarm::{details, error, friends, id, list, name_database, name_file, profile, traffic};
use math_core::Angle;
use nmea::flarm::{FlarmData, FlarmTraffic, TrafficList};
use nmea::info::NmeaInfo;
use profile_core::ProfileMap;
use std::io::{BufRead, Write};

struct W(String);

impl W {
    fn u(&mut self, x: u64) {
        self.0.push_str(&format!("{:x} ", x));
    }
    fn d(&mut self, x: f64) {
        self.u(x.to_bits());
    }
    fn a(&mut self, x: Angle) {
        self.d(x.native_value());
    }
    fn s(&mut self, x: &[u8]) {
        self.0.push('s');
        for c in x.iter().take_while(|&&c| c != 0) {
            self.0.push_str(&format!("{:02x}", c));
        }
        self.0.push(' ');
    }
    fn n(&mut self) {
        self.0.push_str("N ");
    }
}

fn unhex(s: &str) -> Vec<u8> {
    let b = s.as_bytes();
    let mut r = Vec::new();
    let mut i = 0;
    while i + 2 <= b.len() {
        r.push(u8::from_str_radix(&s[i..i + 2], 16).unwrap_or(0));
        i += 2;
    }
    r
}
fn hu(s: &str) -> u64 {
    if s.is_empty() { 0 } else { u64::from_str_radix(s, 16).unwrap_or(0) }
}
fn hd(s: &str) -> f64 {
    f64::from_bits(hu(s))
}
fn color(v: u64) -> FlarmColor {
    match v {
        1 => FlarmColor::Green,
        2 => FlarmColor::Blue,
        3 => FlarmColor::Yellow,
        4 => FlarmColor::Magenta,
        _ => FlarmColor::None,
    }
}

fn dump_traffic(w: &mut W, t: &FlarmTraffic) {
    w.a(t.location.longitude);
    w.a(t.location.latitude);
    w.d(t.turn_rate);
    w.d(t.climb_rate);
    w.d(t.climb_rate_avg30s);
    w.d(t.relative_north);
    w.d(t.relative_east);
    w.u(t.valid.last as u64);
    w.u(t.id as u64);
    w.u(t.distance.value as u64);
    w.u(t.track.value as u16 as u64);
    w.u(t.speed.value as u64);
    w.u(t.altitude.value as u16 as u64);
    w.u(t.relative_altitude.value as u16 as u64);
    w.s(t.name.as_bytes());
    w.u(t.alarm_level as u64);
    w.u(t.type_ as u64);
    let f = t.stealth as u64
        | (t.location_available as u64) << 1
        | (t.track_received as u64) << 2
        | (t.speed_received as u64) << 3
        | (t.altitude_available as u64) << 4
        | (t.turn_rate_received as u64) << 5
        | (t.climb_rate_received as u64) << 6
        | (t.climb_rate_avg30s_available as u64) << 7;
    w.u(f);
}
fn dump_list(w: &mut W, l: &TrafficList) {
    w.u(l.size as u64);
    for i in 0..l.size {
        dump_traffic(w, &l.array[i]);
    }
    w.u(l.modified.last as u64);
    w.u(l.new_traffic.last as u64);
}
fn idx(w: &mut W, p: Option<usize>) {
    w.u(p.map_or(0xffff, |i| i as u64));
}
fn at(l: &TrafficList, s: &str) -> Option<usize> {
    let i = if s == "n" { 0xffff } else { hu(s) };
    if (i as usize) < l.size { Some(i as usize) } else { None }
}
fn names(w: &mut W, db: &name_database::FlarmNameDatabase) {
    w.u(db.len() as u64);
    w.u(db.is_empty() as u64);
    for r in db.iter() {
        w.u(r.id as u64);
        w.s(r.name.as_bytes());
    }
}
fn rec(w: &mut W, r: Option<&FlarmNetRecord>) {
    match r {
        None => w.n(),
        Some(r) => {
            w.s(r.id.as_bytes());
            w.s(r.pilot.as_bytes());
            w.s(r.airfield.as_bytes());
            w.s(r.plane_type.as_bytes());
            w.s(r.registration.as_bytes());
            w.s(r.callsign.as_bytes());
            w.s(r.frequency.as_bytes());
        }
    }
}
fn ids(w: &mut W, v: &[u32]) {
    w.u(v.len() as u64);
    for i in v {
        w.u(*i as u64);
    }
}

struct State {
    cur: FlarmData,
    last: FlarmData,
    basic: NmeaInfo,
    g: FlarmGlobal,
    parked: Option<TrafficDatabases>,
    comp: FlarmComputer,
    calc: FlarmCalculations,
    pm: ProfileMap,
}

impl State {
    fn fresh() -> Self {
        let mut basic = NmeaInfo::zeroed();
        basic.reset();
        basic.clock = TimeStamp::new(1.25);
        State {
            cur: FlarmData::default(),
            last: FlarmData::default(),
            basic,
            g: FlarmGlobal { traffic_databases: Some(TrafficDatabases::default()) },
            parked: None,
            comp: FlarmComputer::default(),
            calc: FlarmCalculations::default(),
            pm: ProfileMap::new(),
        }
    }
    /// die Datenbank, auch wenn der globale Zeiger auf null steht (wie `dbs->` im C++-Treiber)
    fn db(&mut self) -> &mut TrafficDatabases {
        match self.g.traffic_databases.as_mut() {
            Some(d) => d,
            None => self.parked.as_mut().unwrap(),
        }
    }
}

fn op(s: &mut State, w: &mut W, a: &[&str]) {
    let o = a[0];
    let g = |i: usize| -> &str { if i < a.len() { a[i] } else { "" } };
    w.0.push_str(o);
    w.0.push(' ');
    match o {
        "pid" => {
            let b = unhex(g(1));
            let b = profile_core::cstr::c_str(&b);
            let (v, e) = id::parse(b, 0);
            w.u(v as u64);
            w.u(e as u64);
        }
        "fmt" => w.s(&id::format(hu(g(1)) as u32)),
        "tstr" => match traffic::type_string(hu(g(1)) as u8) {
            Some(t) => w.s(t.as_bytes()),
            None => w.n(),
        },
        "esev" => w.s(error::severity_string(hu(g(1)) as u8).as_bytes()),
        "ecode" => w.s(error::code_string(hu(g(1)) as u16).as_bytes()),
        "tadd" | "ladd" => {
            let l = if o == "tadd" { &mut s.cur.traffic } else { &mut s.last.traffic };
            let Some(i) = l.allocate_traffic() else {
                w.0.push_str("full ");
                return;
            };
            let t = &mut l.array[i];
            t.id = hu(g(1)) as u32;
            t.relative_north = hd(g(2));
            t.relative_east = hd(g(3));
            t.relative_altitude = RoughAltitude::new(hu(g(4)) as u16 as i16);
            t.alarm_level = hu(g(5)) as u8;
            t.type_ = hu(g(6)) as u8;
            t.valid.last = hu(g(7)) as u32;
            t.name.set(profile_core::cstr::c_str(&unhex(g(8))));
            let f = hu(g(9));
            t.stealth = f & 1 != 0;
            t.location_available = f >> 1 & 1 != 0;
            t.track_received = f >> 2 & 1 != 0;
            t.speed_received = f >> 3 & 1 != 0;
            t.altitude_available = f >> 4 & 1 != 0;
            t.turn_rate_received = f >> 5 & 1 != 0;
            t.climb_rate_received = f >> 6 & 1 != 0;
            t.climb_rate_avg30s_available = f >> 7 & 1 != 0;
            t.track = RoughAngle::from_raw(hu(g(10)) as u16 as i16);
            t.distance = RoughDistance::from_raw(hu(g(11)) as u32);
            t.speed = RoughSpeed::from_raw(hu(g(12)) as u16);
            t.climb_rate = hd(g(13));
            t.turn_rate = hd(g(14));
            t.location.longitude = Angle::native(hd(g(15)));
            t.location.latitude = Angle::native(hd(g(16)));
            t.altitude = RoughAltitude::new(hu(g(17)) as u16 as i16);
            t.climb_rate_avg30s = hd(g(18));
            w.0.push_str("ok ");
        }
        "tclr" => s.cur.traffic.clear(),
        "lcopy" => s.last = s.cur.clone(),
        "status" => {
            s.cur.status.available.update(TimeStamp::new(1.0));
            if g(1) == "0" {
                s.cur.status.available.clear();
            }
            w.u(s.cur.is_detected() as u64);
        }
        "exp" => {
            s.cur.expire(TimeStamp::new(hd(g(1))));
            dump_list(w, &s.cur.traffic);
        }
        "dump" => dump_list(w, if g(1) == "l" { &s.last.traffic } else { &s.cur.traffic }),
        "qcount" => w.u(list::active_traffic_count(&s.cur.traffic) as u64),
        "qmax" => idx(w, list::find_maximum_alert(&s.cur.traffic)),
        "qclose" => w.u(list::in_close_range(&s.cur.traffic) as u64),
        "qprev" => idx(w, list::previous_traffic(&s.cur.traffic, at(&s.cur.traffic, g(1)))),
        "qnext" => idx(w, list::next_traffic(&s.cur.traffic, at(&s.cur.traffic, g(1)))),
        "qfirst" => idx(w, list::first_traffic(&s.cur.traffic)),
        "qlast" => idx(w, list::last_traffic(&s.cur.traffic)),
        "qidx" => match at(&s.cur.traffic, g(1)) {
            Some(t) => w.u(list::traffic_index(&s.cur.traffic, t) as u64),
            None => w.n(),
        },
        "qid" => idx(w, s.cur.traffic.find_traffic(hu(g(1)) as u32)),
        "qname" => {
            let b = unhex(g(1));
            idx(w, list::find_traffic_by_name(&s.cur.traffic, &b))
        }
        "tprop" => match at(&s.cur.traffic, g(1)) {
            None => w.n(),
            Some(i) => {
                let t = &s.cur.traffic.array[i];
                w.u(traffic::has_alarm(t) as u64);
                w.u(traffic::has_name(t) as u64);
                w.u(traffic::is_powered(t) as u64);
                w.u(traffic::is_passive(t) as u64);
                w.a(traffic::bearing(t));
                w.u(t.valid.is_valid() as u64);
            }
        },
        "calc" => {
            let v = s.calc.average_30s(hu(g(1)) as u32, TimeStamp::new(hd(g(2))), hd(g(3)));
            w.d(v);
            w.u(s.calc.average_calculator_map.len() as u64);
        }
        "clean" => {
            s.calc.clean_up(TimeStamp::new(hd(g(1))));
            w.u(s.calc.average_calculator_map.len() as u64);
            for k in s.calc.average_calculator_map.keys() {
                w.u(*k as u64);
            }
        }
        "basic" => {
            if g(1) == "1" { s.basic.time_available.update(TimeStamp::new(1.0)) } else { s.basic.time_available.clear() }
            s.basic.time = TimeStamp::new(hd(g(2)));
            if g(3) == "1" { s.basic.location_available.update(TimeStamp::new(1.0)) } else { s.basic.location_available.clear() }
            s.basic.location.longitude = Angle::native(hd(g(4)));
            s.basic.location.latitude = Angle::native(hd(g(5)));
            if g(6) == "1" { s.basic.gps_altitude_available.update(TimeStamp::new(1.0)) } else { s.basic.gps_altitude_available.clear() }
            s.basic.gps_altitude = hd(g(7));
        }
        "proc" => {
            s.comp.process(&s.g, &mut s.cur, &s.last, &s.basic);
            dump_list(w, &s.cur.traffic);
            w.u(s.comp.flarm_calculations.average_calculator_map.len() as u64);
            for k in s.comp.flarm_calculations.average_calculator_map.keys() {
                w.u(*k as u64);
            }
        }
        "dbon" => {
            if g(1) == "0" {
                if let Some(d) = s.g.traffic_databases.take() {
                    s.parked = Some(d);
                }
            } else if let Some(d) = s.parked.take() {
                s.g.traffic_databases = Some(d);
            }
        }
        "nset" => {
            let v = s.db().flarm_names.set(hu(g(1)) as u32, &unhex(g(2)));
            w.u(v as u64);
            names(w, &s.db().flarm_names);
        }
        "nrm" => {
            let v = s.db().flarm_names.remove(hu(g(1)) as u32);
            w.u(v as u64);
            names(w, &s.db().flarm_names);
        }
        "nget" => match s.db().flarm_names.get_by_id(hu(g(1)) as u32) {
            Some(n) => w.s(n),
            None => w.n(),
        },
        "ngetn" => {
            let v = s.db().flarm_names.get_by_name(&unhex(g(1)));
            w.u(v as u64);
        }
        "ngeti" => {
            let m = hu(g(2)) as u32;
            let v = if m == 0 { Vec::new() } else { s.db().flarm_names.get_ids(&unhex(g(1)), m) };
            ids(w, &v);
        }
        "cset" => s.db().flarm_colors.set(hu(g(1)) as u32, color(hu(g(2)))),
        "cget" => {
            let v = s.db().get_color(hu(g(1)) as u32);
            w.u(v as i32 as u32 as u64);
        }
        "team" => s.db().team_flarm_id = hu(g(1)) as u32,
        "fget" => w.u(friends::get_friend_color(&s.g, hu(g(1)) as u32) as i32 as u32 as u64),
        "fset" => {
            if s.g.traffic_databases.is_some() {
                friends::set_friend_color(&mut s.g, hu(g(1)) as u32, color(hu(g(2))));
            } else {
                w.0.push_str("nodb ");
            }
        }
        "lcall" => match details::lookup_callsign(&s.g, hu(g(1)) as u32) {
            Some(n) => w.s(&n),
            None => w.n(),
        },
        "lrec" => rec(w, details::lookup_record(&s.g, hu(g(1)) as u32)),
        "lid" => w.u(details::lookup_id(&s.g, &unhex(g(1))) as u64),
        "lsec" => {
            let v = details::add_secondary_item(&mut s.g, hu(g(1)) as u32, &unhex(g(2)));
            w.u(v as u64);
        }
        "lfind" => {
            let v = details::find_ids_by_call_sign(&s.g, &unhex(g(1)), hu(g(2)) as u32);
            ids(w, &v);
        }
        "tname" => match s.db().find_name_by_id(hu(g(1)) as u32) {
            Some(n) => w.s(&n),
            None => w.n(),
        },
        "net" => {
            let data = unhex(g(1));
            let p = format!("{}/k5_flarm_net.tmp", std::env::var("TMPDIR").unwrap_or("/tmp".into()));
            let _ = std::fs::write(&p, &data);
            let n = load_file(std::path::Path::new(&p), &mut s.db().flarm_net);
            let _ = std::fs::remove_file(&p);
            w.u(n as u64);
            w.u(s.db().flarm_net.len() as u64);
            w.u(s.db().flarm_net.iter().count() as u64);
            w.u(s.db().flarm_net.is_empty() as u64);
        }
        "netno" => {
            let n = load_file(std::path::Path::new("/nonexistent_k5/flarmnet.fln"), &mut s.db().flarm_net);
            w.u(n as u64);
        }
        "nclr" => {
            s.db().flarm_net.clear();
            w.u(s.db().flarm_net.len() as u64);
        }
        "lfrec" => {
            let m = hu(g(2)) as u32;
            let v = s.db().flarm_net.find_records_by_call_sign(&unhex(g(1)), m);
            w.u(v.len() as u64);
            for r in v {
                rec(w, Some(r));
            }
        }
        "tfind" => {
            let v = s.db().find_id_by_name(&unhex(g(1)));
            w.u(v as u64);
        }
        "nfload" => {
            let data = unhex(g(1));
            match name_file::load_flarm_name_file(&data, &mut s.db().flarm_names) {
                Ok(()) => w.0.push_str("ok "),
                Err(_) => w.0.push_str("EXC "),
            }
            names(w, &s.db().flarm_names);
        }
        "nfsave" => w.s(&name_file::save_flarm_name_file(&s.db().flarm_names)),
        "pset" => s.pm.set(&unhex(g(1)), profile_core::cstr::c_str(&unhex(g(2)))),
        "pload" => {
            let pm = std::mem::take(&mut s.pm);
            profile::load(&pm, &mut s.db().flarm_colors);
            s.pm = pm;
            let v: Vec<(u32, FlarmColor)> = s.db().flarm_colors.iter().map(|(k, c)| (*k, *c)).collect();
            w.u(v.len() as u64);
            for (k, c) in v {
                w.u(k as u64);
                w.u(c as i32 as u32 as u64);
            }
        }
        "psave" => {
            let mut pm = std::mem::take(&mut s.pm);
            profile::save(&mut pm, &s.db().flarm_colors);
            for k in ["FriendsGreen", "FriendsBlue", "FriendsYellow", "FriendsMagenta"] {
                match pm.get(k.as_bytes()) {
                    Some(v) => w.s(v),
                    None => w.n(),
                }
            }
            s.pm = pm;
        }
        _ => {}
    }
}

fn main() {
    let stdin = std::io::stdin();
    let stdout = std::io::stdout();
    let mut so = std::io::BufWriter::new(stdout.lock());
    for line in stdin.lock().lines() {
        let line = line.unwrap();
        let mut w = W(String::new());
        let mut s = State::fresh();
        for t in line.split(' ') {
            if t.is_empty() {
                continue;
            }
            let a: Vec<&str> = t.split(':').collect();
            op(&mut s, &mut w, &a);
            w.0.push_str("| ");
        }
        writeln!(so, "{}", w.0).unwrap();
    }
}

