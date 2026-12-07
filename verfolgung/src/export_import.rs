// SPDX-License-Identifier: GPL-2.0-or-later
// Übersetzt aus OpenSoar/XCSoar (Copyright The XCSoar Project)

//! Tracking/SkyLines/Export.hpp und Import.hpp

use geo_core::GeoPoint;
use math_core::Angle;

use crate::protocol::{be32, put32};

/// ExportAngle: int(Grad*1e6), abgeschnitten; Rueckgabe sind die Big-Endian-Bytes.
pub fn export_angle(src: Angle) -> u32 {
    (src.degrees_value() * 1000000.0) as i32 as u32
}

/// ExportGeoPoint: normalisiert zuerst; schreibt latitude, longitude (je 4 Byte BE) ab `o`.
pub fn export_geo_point(out: &mut [u8], o: usize, mut src: GeoPoint) {
    src.normalize();
    put32(out, o, export_angle(src.latitude));
    put32(out, o + 4, export_angle(src.longitude));
}

pub fn import_angle(src_be: &[u8], o: usize) -> Angle {
    Angle::degrees(be32(src_be, o) as i32 as f64 / 1000000.0)
}

/// ImportGeoPoint(SkyLinesTracking::GeoPoint) mit Offsets latitude `o`, longitude `o+4`.
pub fn import_geo_point(src: &[u8], o: usize) -> GeoPoint {
    GeoPoint::new(import_angle(src, o + 4), import_angle(src, o))
}

/// ImportTimeMs: Millisekunden aus einem BE-Zeitstempel.
pub fn import_time_ms(src: &[u8], o: usize) -> u32 {
    be32(src, o)
}
