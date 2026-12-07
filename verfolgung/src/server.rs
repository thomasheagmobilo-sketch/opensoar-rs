// SPDX-License-Identifier: GPL-2.0-or-later
// Übersetzt aus OpenSoar/XCSoar (Copyright The XCSoar Project)

//! Tracking/SkyLines/Server.cpp ohne Sockets: OnDatagramReceived als reine Funktion.

use device_drivers::crc16::update_crc16_ccitt;
use geo_core::GeoPoint;

use crate::assemble::make_ack;
use crate::export_import::{import_geo_point, import_time_ms};
use crate::protocol::*;

/// Aufrufe der virtuellen Server-Methoden.
#[derive(Clone, Debug, PartialEq)]
pub enum ServerEvent {
    /// OnPing; `ack` ist das Antwortpaket der Standardimplementierung.
    Ping { key: u64, id: u32, ack: Vec<u8> },
    Fix { key: u64, time_of_day_ms: u32, location: GeoPoint, altitude: i32 },
    TrafficRequest { key: u64, near: bool },
    UserNameRequest { key: u64, user_id: u32 },
    WaveSubmit {
        key: u64,
        time_of_day_ms: u32,
        a: GeoPoint,
        b: GeoPoint,
        bottom_altitude: i32,
        top_altitude: i32,
        lift: f64,
    },
    WaveRequest { key: u64 },
    ThermalSubmit {
        key: u64,
        time_of_day_ms: u32,
        bottom: GeoPoint,
        bottom_altitude: i32,
        top: GeoPoint,
        top_altitude: i32,
        lift: f64,
    },
    ThermalRequest { key: u64 },
}

/// Server::OnDatagramReceived. `buf` ist der volle Empfangspuffer (4096 Byte, hinter
/// `length` Nullen), `length` die Datagrammlaenge. WAVE_SUBMIT und THERMAL_SUBMIT
/// pruefen wie das Original nur gegen sizeof(Wave)/sizeof(Thermal) = 32 und lesen
/// dann hinter `length` aus dem Puffer.
pub fn on_datagram_received(buf: &[u8], length: usize) -> Option<ServerEvent> {
    if length < HEADER_SIZE {
        return None;
    }
    let received_crc = be16(buf, 4);
    let mut copy = buf.to_vec();
    put16(&mut copy, 4, 0);
    if received_crc != update_crc16_ccitt(&copy[..length], 0) {
        return None;
    }
    let key = be64(&copy, 8);
    let d = &copy;
    match be16(d, 6) {
        PING => {
            if length < PING_SIZE {
                return None;
            }
            let id = be16(d, 16) as u32;
            Some(ServerEvent::Ping { key, id, ack: make_ack(key, id as u16, 0).to_vec() })
        }
        FIX => {
            if length < FIX_SIZE {
                return None;
            }
            let flags = be32(d, 16);
            Some(ServerEvent::Fix {
                key,
                time_of_day_ms: import_time_ms(d, 20),
                location: if flags & FIX_FLAG_LOCATION != 0 {
                    import_geo_point(d, 24)
                } else {
                    GeoPoint::invalid()
                },
                altitude: if flags & FIX_FLAG_ALTITUDE != 0 { be16(d, 42) as i16 as i32 } else { -1 },
            })
        }
        TRAFFIC_REQUEST => {
            if length < TRAFFIC_REQUEST_SIZE {
                return None;
            }
            Some(ServerEvent::TrafficRequest { key, near: be32(d, 16) & TRAFFIC_FLAG_NEAR != 0 })
        }
        USER_NAME_REQUEST => {
            if length < USER_NAME_REQUEST_SIZE {
                return None;
            }
            Some(ServerEvent::UserNameRequest { key, user_id: be32(d, 16) })
        }
        WAVE_SUBMIT => {
            if length < WAVE_SIZE {
                return None;
            }
            let o = HEADER_SIZE;
            Some(ServerEvent::WaveSubmit {
                key,
                time_of_day_ms: import_time_ms(d, o),
                a: import_geo_point(d, o + 8),
                b: import_geo_point(d, o + 16),
                bottom_altitude: be16(d, o + 24) as i16 as i32,
                top_altitude: be16(d, o + 26) as i16 as i32,
                lift: be16(d, o + 28) as f64 / 256.0,
            })
        }
        WAVE_REQUEST => Some(ServerEvent::WaveRequest { key }),
        THERMAL_SUBMIT => {
            if length < THERMAL_SIZE {
                return None;
            }
            let o = HEADER_SIZE;
            Some(ServerEvent::ThermalSubmit {
                key,
                time_of_day_ms: import_time_ms(d, o),
                bottom: import_geo_point(d, o + 8),
                bottom_altitude: be16(d, o + 24) as i16 as i32,
                top: import_geo_point(d, o + 16),
                top_altitude: be16(d, o + 26) as i16 as i32,
                lift: be16(d, o + 28) as f64 / 256.0,
            })
        }
        THERMAL_REQUEST => Some(ServerEvent::ThermalRequest { key }),
        _ => None,
    }
}
