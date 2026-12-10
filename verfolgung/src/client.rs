// SPDX-License-Identifier: GPL-2.0-or-later
// Übersetzt aus OpenSoar/XCSoar (Copyright The XCSoar Project)

//! Tracking/SkyLines/Client.cpp ohne Sockets: Senden liefert Paketbytes,
//! OnDatagramReceived liefert die Handler-Aufrufe als Ereignisse.

use device_drivers::crc16::update_crc16_ccitt;
use geo_core::{AGeoPoint, GeoPoint};
use profile_core::utf8::validate_utf8_cstr;

use crate::assemble::*;
use crate::export_import::import_geo_point;
use crate::protocol::*;
use nmea::info::NmeaInfo;

/// Aufrufe des Handlers (Tracking/SkyLines/Handler.hpp).
#[derive(Clone, Debug, PartialEq)]
pub enum ClientEvent {
    Ack(u32),
    Traffic { pilot_id: u32, time_of_day_ms: u32, location: GeoPoint, altitude: i32 },
    UserName { user_id: u32, name: Vec<u8> },
    Wave { time_of_day_ms: u32, a: GeoPoint, b: GeoPoint },
    Thermal { time_of_day_ms: u32, bottom: AGeoPoint, top: AGeoPoint, lift: f64 },
}

pub fn send_fix(key: u64, basic: &NmeaInfo) -> Vec<u8> {
    to_fix(key, basic).to_vec()
}

pub fn send_ping(key: u64, id: u16) -> Vec<u8> {
    make_ping(key, id).to_vec()
}

pub fn send_thermal(
    key: u64,
    time: u32,
    bottom_location: GeoPoint,
    bottom_altitude: i32,
    top_location: GeoPoint,
    top_altitude: i32,
    lift: f64,
) -> Vec<u8> {
    make_thermal_submit(key, time, bottom_location, bottom_altitude, top_location, top_altitude, lift)
        .to_vec()
}

pub fn send_thermal_request(key: u64) -> Vec<u8> {
    make_thermal_request(key).to_vec()
}

pub fn send_traffic_request(key: u64, followees: bool, club: bool, near: bool) -> Vec<u8> {
    make_traffic_request(key, followees, club, near).to_vec()
}

pub fn send_user_name_request(key: u64, user_id: u32) -> Vec<u8> {
    make_user_name_request(key, user_id).to_vec()
}

fn on_traffic_received(data: &[u8], length: usize, out: &mut Vec<ClientEvent>) {
    if length < TRAFFIC_RESPONSE_SIZE {
        return;
    }
    let n = data[19] as usize;
    if length != TRAFFIC_RESPONSE_SIZE + n * TRAFFIC_SIZE {
        return;
    }
    for i in 0..n {
        let o = TRAFFIC_RESPONSE_SIZE + i * TRAFFIC_SIZE;
        out.push(ClientEvent::Traffic {
            pilot_id: be32(data, o),
            time_of_day_ms: be32(data, o + 4),
            location: import_geo_point(data, o + 8),
            altitude: be16(data, o + 16) as i16 as i32,
        });
    }
}

fn on_user_name_received(data: &[u8], length: usize, out: &mut Vec<ClientEvent>) {
    if length < USER_NAME_RESPONSE_SIZE {
        return;
    }
    let name_length = data[28] as usize;
    if length != USER_NAME_RESPONSE_SIZE + name_length {
        return;
    }
    // std::string(_name, n).c_str(): C-String, endet am ersten NUL
    let raw = &data[USER_NAME_RESPONSE_SIZE..USER_NAME_RESPONSE_SIZE + name_length];
    let end = raw.iter().position(|&c| c == 0).unwrap_or(raw.len());
    let name = &raw[..end];
    if !validate_utf8_cstr(name) {
        return;
    }
    out.push(ClientEvent::UserName { user_id: be32(data, 16), name: name.to_vec() });
}

fn on_wave_received(data: &[u8], length: usize, out: &mut Vec<ClientEvent>) {
    if length < WAVE_RESPONSE_SIZE {
        return;
    }
    let n = data[19] as usize;
    if length != WAVE_RESPONSE_SIZE + n * WAVE_SIZE {
        return;
    }
    for i in 0..n {
        let o = WAVE_RESPONSE_SIZE + i * WAVE_SIZE;
        out.push(ClientEvent::Wave {
            time_of_day_ms: be32(data, o),
            a: import_geo_point(data, o + 8),
            b: import_geo_point(data, o + 16),
        });
    }
}

fn on_thermal_received(data: &[u8], length: usize, out: &mut Vec<ClientEvent>) {
    if length < THERMAL_RESPONSE_SIZE {
        return;
    }
    let n = data[19] as usize;
    if length != THERMAL_RESPONSE_SIZE + n * THERMAL_SIZE {
        return;
    }
    for i in 0..n {
        let o = THERMAL_RESPONSE_SIZE + i * THERMAL_SIZE;
        out.push(ClientEvent::Thermal {
            time_of_day_ms: be32(data, o),
            bottom: AGeoPoint::new(import_geo_point(data, o + 8), be16(data, o + 24) as f64),
            top: AGeoPoint::new(import_geo_point(data, o + 16), be16(data, o + 26) as f64),
            lift: be16(data, o + 28) as f64 / 256.0,
        });
    }
}

/// Client::OnDatagramReceived (der Handler ist stets gesetzt).
pub fn on_datagram_received(data: &[u8]) -> Vec<ClientEvent> {
    let mut out = Vec::new();
    let length = data.len();
    if length < HEADER_SIZE {
        return out;
    }
    let received_crc = be16(data, 4);
    let mut copy = data.to_vec();
    put16(&mut copy, 4, 0);
    if received_crc != update_crc16_ccitt(&copy, 0) {
        return out;
    }
    match be16(&copy, 6) {
        ACK => {
            if length >= ACK_SIZE {
                out.push(ClientEvent::Ack(be16(&copy, 16) as u32));
            }
        }
        TRAFFIC_RESPONSE => on_traffic_received(&copy, length, &mut out),
        USER_NAME_RESPONSE => on_user_name_received(&copy, length, &mut out),
        WAVE_RESPONSE => on_wave_received(&copy, length, &mut out),
        THERMAL_RESPONSE => on_thermal_received(&copy, length, &mut out),
        _ => {}
    }
    out
}
