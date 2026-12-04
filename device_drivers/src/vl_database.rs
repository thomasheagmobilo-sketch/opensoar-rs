// SPDX-License-Identifier: GPL-2.0-or-later
// Übersetzt aus OpenSoar/XCSoar (Copyright The XCSoar Project)

//! Device/Driver/Volkslogger/Database.hpp/.cpp: gepackte Strukturen als Byte-Felder.
//! TableHeader (6 Byte): start_offset u16, end_offset u16, dslaenge u8, keylaenge u8.
//! Waypoint (13): name[6], type_and_longitude_sign, latitude[3], longitude[3].
//! DeclarationWaypoint (16): Waypoint + direction, oz_parameter, oz_shape.
//! Route (144): name[14] + 10 Waypoints.  Pilot (16): name[16].

use geo_core::GeoPoint;
use math_core::Angle;

pub const TABLE_HEADER_SIZE: usize = 6;
pub const WAYPOINT_SIZE: usize = 13;
pub const DECL_WAYPOINT_SIZE: usize = 16;
pub const ROUTE_SIZE: usize = 144;
pub const PILOT_SIZE: usize = 16;

/// Waypoint::GetLocation (`p` = 13 Byte Waypoint).
pub fn get_location(p: &[u8]) -> GeoPoint {
    let latitude = &p[7..10];
    let longitude = &p[10..13];
    let mut ll: u32 =
        (((latitude[0] & 0x7f) as u32) << 16) | ((latitude[1] as u32) << 8) | latitude[2] as u32;
    let mut lat = ll as f64 / 60000.;
    if latitude[0] & 0x80 != 0 {
        lat = -lat;
    }
    ll = ((longitude[0] as u32) << 16) | ((longitude[1] as u32) << 8) | longitude[2] as u32;
    let mut lon = ll as f64 / 60000.;
    if p[6] & 0x80 != 0 {
        lon = -lon;
    }
    GeoPoint::new(Angle::degrees(lon), Angle::degrees(lat))
}

/// Waypoint::SetLocation: `labs((long)(deg * 60000))`, danach Abschneiden auf uint32 bzw. uint8.
pub fn set_location(p: &mut [u8], gp: GeoPoint) {
    let llat = ((gp.latitude.degrees_value() * 60000.) as i64).wrapping_abs() as u32;
    let llon = ((gp.longitude.degrees_value() * 60000.) as i64).wrapping_abs() as u32;
    if gp.longitude.is_negative() {
        p[6] |= 0x80;
    } else {
        p[6] &= !0x80;
    }
    p[7] = (llat >> 16) as u8;
    if gp.latitude.is_negative() {
        p[7] |= 0x80;
    }
    p[8] = (llat >> 8) as u8;
    p[9] = llat as u8;
    p[10] = (llon >> 16) as u8;
    p[11] = (llon >> 8) as u8;
    p[12] = llon as u8;
}
