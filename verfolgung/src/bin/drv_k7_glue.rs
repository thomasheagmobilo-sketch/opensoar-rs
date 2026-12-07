// SPDX-License-Identifier: GPL-2.0-or-later
// Übersetzt aus OpenSoar/XCSoar (Copyright The XCSoar Project)

//! Rust-Seite des Differenztests k7_glue (Zeilenformat siehe vergleich/gen_k7_glue.py).

use std::collections::VecDeque;
use std::io::{BufRead, Write};

use basis_core::time::{BrokenDate, BrokenDateTime, BrokenTime, TimeStamp};
use computer::state::{DerivedInfo, MoreData};
use math_core::Angle;
use nmea::validity::Validity;
use verfolgung::glue::*;

#[path = "../../bin_common/k7.rs"]
mod k7;
use k7::*;

fn setv(v: &mut Validity, on: bool) {
    if on {
        v.update(TimeStamp::new(1.0));
    } else {
        v.clear();
    }
}

#[derive(Default)]
struct Net {
    bodies: VecDeque<Vec<u8>>,
    rands: VecDeque<i32>,
    urls: Vec<Vec<u8>>,
}

impl Lt24Net for Net {
    fn request(&mut self, url: &[u8]) -> Vec<u8> {
        self.urls.push(url.to_vec());
        self.bodies.pop_front().unwrap_or_default()
    }
    fn rand(&mut self) -> i32 {
        self.rands.pop_front().unwrap_or(0)
    }
}

fn which(s: &str) -> Which {
    if s == "0" {
        Which::Main
    } else {
        Which::Cloud
    }
}

fn main() {
    let stdin = std::io::stdin();
    let mut so = std::io::stdout().lock();
    for line in stdin.lock().lines() {
        let line = line.unwrap();
        let mut ops: Vec<Vec<&str>> = vec![Vec::new()];
        for x in line.split_whitespace() {
            if x == ";" {
                ops.push(Vec::new());
            } else {
                ops.last_mut().unwrap().push(x);
            }
        }
        if ops.len() == 1 && ops[0].is_empty() {
            continue;
        }
        let mut g = TrackingGlue::new();
        let mut net = Net::default();
        let mut netstate = NetState::Unknown;
        let mut now_ns = 0i64;
        let mut out: Vec<String> = Vec::new();
        for t in &ops {
            if t.is_empty() {
                continue;
            }
            match t[0] {
                "S" => {
                    let mut s = TrackingSettings::set_defaults();
                    s.skylines.enabled = t[1] == "1";
                    s.skylines.roaming = t[2] == "1";
                    s.skylines.traffic_enabled = t[3] == "1";
                    s.skylines.near_traffic_enabled = t[4] == "1";
                    s.skylines.interval = t[5].parse().unwrap();
                    s.skylines.key = h64(t[6]);
                    s.skylines.cloud.enabled = match t[7] {
                        "1" => TriState::True,
                        "0" => TriState::False,
                        _ => TriState::Unknown,
                    };
                    s.skylines.cloud.show_thermals = t[8] == "1";
                    s.skylines.cloud.key = h64(t[9]);
                    s.livetrack24.enabled = t[10] == "1";
                    s.livetrack24.server = unhex(t[11]);
                    s.livetrack24.username = unhex(t[12]);
                    s.livetrack24.password = unhex(t[13]);
                    s.livetrack24.interval = t[14].parse().unwrap();
                    s.livetrack24.vehicle_type = t[15].parse().unwrap();
                    s.livetrack24.vehicle_name = unhex(t[16]);
                    g.set_settings(&s);
                }
                "R" | "Z" => {
                    let w = which(t[1]);
                    if g.skylines.is_resolving(w) {
                        if t[0] == "R" {
                            g.skylines.resolver_success(w);
                        } else {
                            g.resolver_empty(w);
                        }
                    }
                }
                "P" => g.skylines.send_ping(which(t[1]), t[2].parse().unwrap()),
                "N" => {
                    netstate = match t[1] {
                        "0" => NetState::Unknown,
                        "1" => NetState::Disconnected,
                        "2" => NetState::Connected,
                        _ => NetState::Roaming,
                    }
                }
                "B" => g.livetrack24.task_running = t[1] == "1",
                "Q" => net.rands.push_back(h64(t[1]) as u32 as i32),
                "W" => net.bodies.push_back(unhex(t[1])),
                "E" => g.on_datagram(&unhex(t[1])),
                "T" => {
                    now_ns = t[1].parse().unwrap();
                    let mut b = MoreData::zeroed();
                    b.reset();
                    let mut c = DerivedInfo::zeroed();
                    c.reset();
                    let m = u32::from_str_radix(t[13], 16).unwrap();
                    b.clock = TimeStamp::new(hd(t[5]));
                    b.time = TimeStamp::new(hd(t[6]));
                    b.date_time_utc = BrokenDateTime::from_date_time(
                        BrokenDate::new(t[7].parse().unwrap(), t[8].parse().unwrap(), t[9].parse().unwrap()),
                        BrokenTime::new(t[10].parse().unwrap(), t[11].parse().unwrap(), t[12].parse().unwrap()),
                    );
                    setv(&mut b.time_available, m & 1 != 0);
                    b.gps.real = m & 2 != 0;
                    setv(&mut b.location_available, m & 4 != 0);
                    b.location = mkgp(hd(t[14]), hd(t[15]));
                    b.track = Angle::degrees(hd(t[16]));
                    setv(&mut b.track_available, m & 16 != 0);
                    b.ground_speed = hd(t[17]);
                    setv(&mut b.ground_speed_available, m & 8 != 0);
                    b.baro_altitude = hd(t[18]);
                    setv(&mut b.baro_altitude_available, m & 32 != 0);
                    b.gps_altitude = hd(t[19]);
                    setv(&mut b.gps_altitude_available, m & 64 != 0);
                    b.nav_altitude = hd(t[20]);
                    c.flight.flying = m & 128 != 0;
                    c.circling_info.circling = m & 256 != 0;
                    c.circling_info.climb_start_time = TimeStamp::new(hd(t[21]));
                    c.circling_info.climb_start_altitude = hd(t[22]);
                    c.circling_info.climb_start_altitude_te = hd(t[23]);
                    c.circling_info.cruise_start_time = TimeStamp::new(hd(t[24]));
                    c.circling_info.cruise_start_altitude = hd(t[25]);
                    c.circling_info.cruise_start_altitude_te = hd(t[26]);
                    c.circling_info.climb_start_location = mkgp(hd(t[27]), hd(t[28]));
                    c.circling_info.cruise_start_location = mkgp(hd(t[29]), hd(t[30]));
                    // BrokenDate::TodayUTC(): Systemuhr, wie im C++-Treiber
                    let secs = std::time::SystemTime::now()
                        .duration_since(std::time::UNIX_EPOCH)
                        .unwrap()
                        .as_secs() as i64;
                    let today = BrokenDateTime::from_unix_time(secs).date;
                    g.on_timer(&b, &c, netstate, now_ns, today, &mut net);
                }
                "D" => {
                    let mut r = String::new();
                    for (id, tr) in &g.skylines_data.traffic {
                        r += &format!(
                            "t{},{},{},{},{},{},{},{},{};",
                            id,
                            tr.time_of_day_ms,
                            gp(&tr.location),
                            tr.altitude,
                            dbits(tr.bearing.native_value()),
                            dbits(tr.vario),
                            tr.netto.map(dbits).unwrap_or_else(|| "-".to_string()),
                            dbits(tr.turn),
                            tr.ts
                        );
                    }
                    for (id, n) in &g.skylines_data.user_names {
                        r += &format!("n{},{};", id, hex(n));
                    }
                    for w in &g.skylines_data.waves {
                        r += &format!("w{},{},{};", w.time_of_day_ms, gp(&w.a), gp(&w.b));
                    }
                    for h in &g.skylines_data.thermals {
                        r += &format!(
                            "h{},{},{},{},{};",
                            gp(&h.bottom_location.point),
                            dbits(h.bottom_location.altitude),
                            gp(&h.top_location.point),
                            dbits(h.top_location.altitude),
                            dbits(h.lift)
                        );
                    }
                    out.push(format!("D:{}", if r.is_empty() { "-".to_string() } else { r }));
                }
                _ => panic!("unbekannte Operation {}", t[0]),
            }
            for (w, p) in g.skylines.sent.drain(..) {
                out.push(format!("p{}:{}", if w == Which::Main { 0 } else { 1 }, hex(&p)));
            }
            for u in net.urls.drain(..) {
                out.push(format!("u:{}", hex(&u)));
            }
            for e in g.log.drain(..) {
                out.push(format!("e:{}", hex(&e)));
            }
            let (md, mc) = g.skylines.client_flags(Which::Main);
            let (cd, cc) = g.skylines.client_flags(Which::Cloud);
            out.push(format!(
                "s:{}{}{}{}{}",
                md as u8,
                mc as u8,
                cd as u8,
                cc as u8,
                g.skylines.has_queue() as u8
            ));
        }
        let _ = now_ns;
        writeln!(so, "{}", if out.is_empty() { "-".to_string() } else { out.join("|") }).unwrap();
    }
}
