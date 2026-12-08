// SPDX-License-Identifier: GPL-2.0-or-later
// Übersetzt aus OpenSoar/XCSoar (Copyright The XCSoar Project)

//! Rust-Treiber k7_skylines (Gegenstück zu vergleich/drv_k7_skylines.cpp).

use basis_core::TimeStamp;
use math_core::Angle;
use nmea::info::NmeaInfo;
use std::io::{self, BufRead};
use verfolgung::assemble::*;
use verfolgung::client::{ClientEvent, on_datagram_received as client_rx};
use verfolgung::export_import::*;
use verfolgung::key::generate_key;
use verfolgung::queue::Queue;
use verfolgung::server::{ServerEvent, on_datagram_received as server_rx};

#[path = "../../bin_common/k7.rs"]
mod k7;
use k7::*;

fn fmt_client(e: &ClientEvent) -> String {
    match e {
        ClientEvent::Ack(id) => format!("ack:{}", id),
        ClientEvent::Traffic { pilot_id, time_of_day_ms, location, altitude } => {
            format!("traffic:{},{},{},{}", pilot_id, time_of_day_ms, gp(location), altitude)
        }
        ClientEvent::UserName { user_id, name } => format!("name:{},{}", user_id, hex(name)),
        ClientEvent::Wave { time_of_day_ms, a, b } => {
            format!("wave:{},{},{}", time_of_day_ms, gp(a), gp(b))
        }
        ClientEvent::Thermal { time_of_day_ms, bottom, top, lift } => format!(
            "thermal:{},{},{},{},{},{}",
            time_of_day_ms,
            gp(&bottom.point),
            dbits(bottom.altitude),
            gp(&top.point),
            dbits(top.altitude),
            dbits(*lift)
        ),
    }
}

fn fmt_server(e: &ServerEvent) -> String {
    match e {
        ServerEvent::Ping { key, id, ack } => format!("ping:{},{},{}", key, id, hex(ack)),
        ServerEvent::Fix { key, time_of_day_ms, location, altitude } => {
            format!("fix:{},{},{},{}", key, time_of_day_ms, gp(location), altitude)
        }
        ServerEvent::TrafficRequest { key, near } => format!("trafficreq:{},{}", key, *near as u8),
        ServerEvent::UserNameRequest { key, user_id } => format!("namereq:{},{}", key, user_id),
        ServerEvent::WaveSubmit { key, time_of_day_ms, a, b, bottom_altitude, top_altitude, lift } => format!(
            "wavesub:{},{},{},{},{},{},{}",
            key, time_of_day_ms, gp(a), gp(b), bottom_altitude, top_altitude, dbits(*lift)
        ),
        ServerEvent::WaveRequest { key } => format!("wavereq:{}", key),
        ServerEvent::ThermalSubmit { key, time_of_day_ms, bottom, bottom_altitude, top, top_altitude, lift } => {
            format!(
                "thermalsub:{},{},{},{},{},{},{}",
                key, time_of_day_ms, gp(bottom), bottom_altitude, gp(top), top_altitude, dbits(*lift)
            )
        }
        ServerEvent::ThermalRequest { key } => format!("thermalreq:{}", key),
    }
}

fn setv(v: &mut nmea::validity::Validity, on: bool) {
    if on {
        v.update(TimeStamp::new(1.0));
    } else {
        v.clear();
    }
}

fn main() {
    let stdin = io::stdin();
    for line in stdin.lock().lines() {
        let line = line.unwrap();
        let t: Vec<&str> = line.split_whitespace().collect();
        let o: String = match t[0] {
            "ping" => hex(&make_ping(h64(t[1]), atoi(t[2]) as u16)),
            "ack" => hex(&make_ack(h64(t[1]), atoi(t[2]) as u16, h64(t[3]) as u32)),
            "fix" => hex(&make_fix(
                h64(t[1]),
                h64(t[2]) as u32,
                h64(t[3]) as u32,
                mkgp(hd(t[4]), hd(t[5])),
                Angle::degrees(hd(t[6])),
                hd(t[7]),
                hd(t[8]),
                atoi(t[9]),
                hd(t[10]),
                h64(t[11]) as u32,
            )),
            "tofix" => {
                let mut b = NmeaInfo::zeroed();
                b.reset();
                let m = h64(t[2]) as u32;
                b.time = TimeStamp::new(hd(t[3]));
                b.time_available.update(TimeStamp::new(1.0));
                b.location = mkgp(hd(t[4]), hd(t[5]));
                setv(&mut b.location_available, m & 1 != 0);
                b.track = Angle::degrees(hd(t[6]));
                setv(&mut b.track_available, m & 2 != 0);
                b.ground_speed = hd(t[7]);
                setv(&mut b.ground_speed_available, m & 4 != 0);
                b.indicated_airspeed = hd(t[8]);
                setv(&mut b.airspeed_available, m & 8 != 0);
                b.baro_altitude = hd(t[9]);
                setv(&mut b.baro_altitude_available, m & 16 != 0);
                b.gps_altitude = hd(t[10]);
                setv(&mut b.gps_altitude_available, m & 32 != 0);
                b.total_energy_vario = hd(t[11]);
                setv(&mut b.total_energy_vario_available, m & 64 != 0);
                b.netto_vario = hd(t[12]);
                setv(&mut b.netto_vario_available, m & 128 != 0);
                b.noncomp_vario = hd(t[13]);
                setv(&mut b.noncomp_vario_available, m & 256 != 0);
                b.engine_noise_level = h64(t[14]) as u32;
                setv(&mut b.engine_noise_level_available, m & 512 != 0);
                hex(&to_fix(h64(t[1]), &b))
            }
            "thermalsub" => hex(&make_thermal_submit(
                h64(t[1]),
                h64(t[2]) as u32,
                mkgp(hd(t[3]), hd(t[4])),
                atoi(t[5]),
                mkgp(hd(t[6]), hd(t[7])),
                atoi(t[8]),
                hd(t[9]),
            )),
            "thermalreq" => hex(&make_thermal_request(h64(t[1]))),
            "trafficreq" => hex(&make_traffic_request(h64(t[1]), t[2] == "1", t[3] == "1", t[4] == "1")),
            "namereq" => hex(&make_user_name_request(h64(t[1]), h64(t[2]) as u32)),
            "export" => {
                let mut b = [0u8; 8];
                export_geo_point(&mut b, 0, mkgp(hd(t[1]), hd(t[2])));
                hex(&b)
            }
            "import" => {
                let v = unhex(t[1]);
                format!("{},{}", gp(&import_geo_point(&v, 0)), import_time_ms(&v, 0))
            }
            "key" => format!("{:016x}", generate_key(None, None, h64(t[1]) as u32 as i32, h64(t[2]) as u32 as i32)),
            "queue" => {
                let mut q = Queue::new();
                let mut r = String::new();
                for tok in &t[1..] {
                    if let Some(h) = tok.strip_prefix('P') {
                        q.push(&make_fix(1, 1, h64(h) as u32, geo_core::GeoPoint::invalid(), Angle::zero(), 0.0, 0.0, 0, 0.0, 0));
                    } else if *tok == "E" {
                        r += if q.is_empty() { "1," } else { "0," };
                    } else if !q.is_empty() {
                        let a = u32::from_be_bytes(q.peek()[20..24].try_into().unwrap());
                        let b = u32::from_be_bytes(q.pop()[20..24].try_into().unwrap());
                        r += &format!("{}/{},", a, b);
                    } else {
                        r += "-,";
                    }
                }
                if r.is_empty() { "-".to_string() } else { r }
            }
            "client" => {
                let v = unhex(t[1]);
                let s: Vec<String> = client_rx(&v).iter().map(fmt_client).collect();
                if s.is_empty() { "-".to_string() } else { s.join("|") }
            }
            "server" => {
                let v = unhex(t[2]);
                let len: usize = t[1].parse().unwrap();
                let mut buf = vec![0u8; 4096];
                buf[..v.len()].copy_from_slice(&v);
                match server_rx(&buf, len) {
                    Some(e) => fmt_server(&e),
                    None => "-".to_string(),
                }
            }
            _ => "?".to_string(),
        };
        println!("{}", o);
    }
}
