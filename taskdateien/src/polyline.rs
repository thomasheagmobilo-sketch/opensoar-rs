// SPDX-License-Identifier: GPL-2.0-or-later
// Übersetzt aus OpenSoar/XCSoar (Copyright The XCSoar Project)

//! Übersetzung von `Task/PolylineDecoder.cpp`. Fehler = `Err(Text)` wie `std::invalid_argument`.
//! `int_fast32_t` ist auf Android arm64 und Mac 64 Bit breit: hier `i64`.

use geo_core::GeoPoint;
use math_core::Angle;

fn angle_from_e5(i: i64) -> Angle {
    Angle::degrees(i as f64 * 1e-5)
}

/// `ReadPolylineInt`: liest ein Zeichenpaket aus `src` und verkürzt `src`.
pub fn read_polyline_int(src: &mut &[u8]) -> Result<i64, String> {
    let mut value: i64 = 0;
    let mut shift: u32 = 0;
    loop {
        if src.is_empty() {
            return Err("Unexpected end of polyline string".to_string());
        }
        let ch = src[0];
        *src = &src[1..];
        if !(63..=63 + 0x3f).contains(&ch) {
            return Err("Bad character in polyline string".to_string());
        }
        let i = (ch - 63) as i64;
        let more = (i & !0x1f) != 0;
        if shift >= 32 {
            return Err("Polyline int too long".to_string());
        }
        value |= (i & 0x1f) << shift;
        shift += 5;
        if !more {
            break;
        }
    }
    if value & 0x1 != 0 {
        value = !value;
    }
    value >>= 1;
    Ok(value)
}

fn read_point_e5(src: &mut &[u8]) -> Result<(i64, i64), String> {
    let x = read_polyline_int(src)?;
    let y = read_polyline_int(src)?;
    Ok((x, y))
}

fn to_geo_point(x: i64, y: i64) -> Result<GeoPoint, String> {
    let g = GeoPoint::new(angle_from_e5(y), angle_from_e5(x));
    // Original: GeoPoint g{AngleFromE5(p.y), AngleFromE5(p.x)} = (Laenge = y, Breite = x)
    if !g.check() {
        return Err("Invalid coordinates".to_string());
    }
    Ok(g)
}

/// `ReadPolylineGeoPoint` (Breite zuerst)
pub fn read_polyline_geo_point(src: &mut &[u8]) -> Result<GeoPoint, String> {
    let (x, y) = read_point_e5(src)?;
    to_geo_point(x, y)
}

/// `ReadPolylineLonLat` (Länge zuerst)
pub fn read_polyline_lon_lat(src: &mut &[u8]) -> Result<GeoPoint, String> {
    let (x, y) = read_point_e5(src)?;
    let g = GeoPoint::new(angle_from_e5(x), angle_from_e5(y));
    if !g.check() {
        return Err("Invalid coordinates".to_string());
    }
    Ok(g)
}

/// `DecodePolyline`
pub fn decode_polyline(mut src: &[u8]) -> Result<Vec<GeoPoint>, String> {
    let mut v = Vec::new();
    let (mut lx, mut ly) = (0i64, 0i64);
    while !src.is_empty() {
        let (x, y) = read_point_e5(&mut src)?;
        lx += x;
        ly += y;
        v.push(to_geo_point(lx, ly)?);
    }
    Ok(v)
}
