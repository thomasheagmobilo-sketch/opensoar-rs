// SPDX-License-Identifier: GPL-2.0-or-later
// Übersetzt aus OpenSoar/XCSoar (Copyright The XCSoar Project)

//! Tracking/SkyLines/Assemble.cpp
//! FixPacket-Offsets: flags 16, time 20, location 24 (lat) / 28 (lon), reserved 32,
//! track 36, ground_speed 38, airspeed 40, altitude 42, vario 44, enl 46.

use device_drivers::crc16::update_crc16_ccitt;
use geo_core::GeoPoint;
use math_core::Angle;
use nmea::info::NmeaInfo;

use crate::export_import::export_geo_point;
use crate::protocol::*;

/// Setzt das CRC-Feld: CRC16-CCITT ueber das ganze Paket bei crc=0.
fn finish(p: &mut [u8]) {
    put16(p, 4, 0);
    let crc = update_crc16_ccitt(p, 0);
    put16(p, 4, crc);
}

fn to_arr<const N: usize>(v: Vec<u8>) -> [u8; N] {
    let mut a = [0u8; N];
    a.copy_from_slice(&v);
    a
}

pub fn make_ping(key: u64, id: u16) -> PingPacket {
    debug_assert!(key != 0);
    let mut p = header(PING, key, PING_SIZE);
    put16(&mut p, 16, id);
    finish(&mut p);
    to_arr(p)
}

pub fn make_ack(key: u64, id: u16, flags: u32) -> AckPacket {
    debug_assert!(key != 0);
    let mut p = header(ACK, key, ACK_SIZE);
    put16(&mut p, 16, id);
    put32(&mut p, 20, flags);
    finish(&mut p);
    to_arr(p)
}

#[allow(clippy::too_many_arguments)]
pub fn make_fix(
    key: u64,
    flags: u32,
    time: u32,
    location: GeoPoint,
    track: Angle,
    ground_speed: f64,
    airspeed: f64,
    altitude: i32,
    vario: f64,
    enl: u32,
) -> FixPacket {
    debug_assert!(key != 0);
    let mut p = header(FIX, key, FIX_SIZE);
    put32(&mut p, 16, flags);
    put32(&mut p, 20, time);
    if location.is_valid() {
        export_geo_point(&mut p, 24, location);
    }
    put16(&mut p, 36, track.as_bearing().degrees_value() as u16);
    put16(&mut p, 38, (ground_speed * 16.0) as u16);
    put16(&mut p, 40, (airspeed * 16.0) as u16);
    put16(&mut p, 42, altitude as u16);
    put16(&mut p, 44, (vario * 256.0) as i32 as u16);
    put16(&mut p, 46, enl as u16);
    finish(&mut p);
    to_arr(p)
}

pub fn to_fix(key: u64, basic: &NmeaInfo) -> FixPacket {
    debug_assert!(key != 0);
    debug_assert!(basic.time_available.is_valid());
    let mut p = header(FIX, key, FIX_SIZE);
    let mut flags = 0u32;
    // duration_cast<duration<uint32_t, ms>>(double Sekunden)
    put32(&mut p, 20, (basic.time.to_duration() * 1000.0) as u32);
    if basic.location_available.is_valid() {
        flags |= FIX_FLAG_LOCATION;
        export_geo_point(&mut p, 24, basic.location);
    }
    if basic.track_available.is_valid() {
        flags |= FIX_FLAG_TRACK;
        put16(&mut p, 36, basic.track.as_bearing().degrees_value() as u16);
    }
    if basic.ground_speed_available.is_valid() {
        flags |= FIX_FLAG_GROUND_SPEED;
        put16(&mut p, 38, (basic.ground_speed * 16.0) as u16);
    }
    if basic.airspeed_available.is_valid() {
        flags |= FIX_FLAG_AIRSPEED;
        put16(&mut p, 40, (basic.indicated_airspeed * 16.0) as u16);
    }
    if basic.baro_altitude_available.is_valid() {
        flags |= FIX_FLAG_ALTITUDE;
        put16(&mut p, 42, basic.baro_altitude as i32 as u16);
    } else if basic.gps_altitude_available.is_valid() {
        flags |= FIX_FLAG_ALTITUDE;
        put16(&mut p, 42, basic.gps_altitude as i32 as u16);
    }
    if basic.total_energy_vario_available.is_valid() {
        flags |= FIX_FLAG_VARIO;
        put16(&mut p, 44, (basic.total_energy_vario * 256.0) as i32 as u16);
    } else if basic.netto_vario_available.is_valid() {
        flags |= FIX_FLAG_VARIO;
        put16(&mut p, 44, (basic.netto_vario * 256.0) as i32 as u16);
    } else if basic.noncomp_vario_available.is_valid() {
        flags |= FIX_FLAG_VARIO;
        put16(&mut p, 44, (basic.noncomp_vario * 256.0) as i32 as u16);
    }
    if basic.engine_noise_level_available.is_valid() {
        flags |= FIX_FLAG_ENL;
        put16(&mut p, 46, basic.engine_noise_level as u16);
    }
    put32(&mut p, 16, flags);
    finish(&mut p);
    to_arr(p)
}

/// MakeThermal: `time` wird OHNE ToBE32 gespeichert (host-endian, hier little-endian wie
/// auf allen Zielplattformen).
pub fn make_thermal(
    time: u32,
    bottom_location: GeoPoint,
    bottom_altitude: i32,
    top_location: GeoPoint,
    top_altitude: i32,
    lift: f64,
) -> Thermal {
    let mut t = [0u8; THERMAL_SIZE];
    t[0..4].copy_from_slice(&time.to_le_bytes());
    export_geo_point(&mut t, 8, bottom_location);
    export_geo_point(&mut t, 16, top_location);
    put16(&mut t, 24, bottom_altitude as u16);
    put16(&mut t, 26, top_altitude as u16);
    put16(&mut t, 28, lround(lift * 256.0) as u16);
    t
}

/// lround(): auf ganze Zahl, Halbfaelle weg von Null.
fn lround(x: f64) -> i64 {
    x.round() as i64
}

pub fn make_thermal_submit(
    key: u64,
    time: u32,
    bottom_location: GeoPoint,
    bottom_altitude: i32,
    top_location: GeoPoint,
    top_altitude: i32,
    lift: f64,
) -> ThermalSubmitPacket {
    let mut p = header(THERMAL_SUBMIT, key, THERMAL_SUBMIT_SIZE);
    let t = make_thermal(time, bottom_location, bottom_altitude, top_location, top_altitude, lift);
    p[16..48].copy_from_slice(&t);
    finish(&mut p);
    to_arr(p)
}

pub fn make_thermal_request(key: u64) -> ThermalRequestPacket {
    debug_assert!(key != 0);
    let mut p = header(THERMAL_REQUEST, key, THERMAL_REQUEST_SIZE);
    finish(&mut p);
    to_arr(p)
}

pub fn make_traffic_request(key: u64, followees: bool, club: bool, near: bool) -> TrafficRequestPacket {
    debug_assert!(key != 0);
    let mut p = header(TRAFFIC_REQUEST, key, TRAFFIC_REQUEST_SIZE);
    let flags = (if followees { TRAFFIC_FLAG_FOLLOWEES } else { 0 })
        | (if club { TRAFFIC_FLAG_CLUB } else { 0 })
        | (if near { TRAFFIC_FLAG_NEAR } else { 0 });
    put32(&mut p, 16, flags);
    finish(&mut p);
    to_arr(p)
}

pub fn make_user_name_request(key: u64, user_id: u32) -> UserNameRequestPacket {
    debug_assert!(key != 0);
    let mut p = header(USER_NAME_REQUEST, key, USER_NAME_REQUEST_SIZE);
    put32(&mut p, 16, user_id);
    finish(&mut p);
    to_arr(p)
}

#[cfg(test)]
mod tests {
    use super::*;

    // assert(key != 0) / assert(basic.time_available) des Originals (dort per -DNDEBUG bzw. ref/noassert
    // ausgeschaltet); hier als debug_assert! erhalten und in der Pruefung mit Debug-Assertions ausgeloest.
    #[test]
    #[cfg(debug_assertions)]
    #[should_panic]
    fn ping_ohne_schluessel() {
        make_ping(0, 1);
    }

    #[test]
    #[cfg(debug_assertions)]
    #[should_panic]
    fn ack_ohne_schluessel() {
        make_ack(0, 1, 0);
    }

    #[test]
    #[cfg(debug_assertions)]
    #[should_panic]
    fn fix_ohne_schluessel() {
        make_fix(0, 0, 0, GeoPoint::new(Angle::zero(), Angle::zero()), Angle::zero(), 0.0, 0.0, 0, 0.0, 0);
    }

    #[test]
    #[cfg(debug_assertions)]
    #[should_panic]
    fn tofix_ohne_schluessel() {
        to_fix(0, &NmeaInfo::zeroed());
    }

    #[test]
    #[cfg(debug_assertions)]
    #[should_panic]
    fn tofix_ohne_zeit() {
        to_fix(1, &NmeaInfo::zeroed());
    }

    #[test]
    #[cfg(debug_assertions)]
    #[should_panic]
    fn thermalanfrage_ohne_schluessel() {
        make_thermal_request(0);
    }

    #[test]
    #[cfg(debug_assertions)]
    #[should_panic]
    fn verkehrsanfrage_ohne_schluessel() {
        make_traffic_request(0, false, false, false);
    }

    #[test]
    #[cfg(debug_assertions)]
    #[should_panic]
    fn namensanfrage_ohne_schluessel() {
        make_user_name_request(0, 1);
    }
}
