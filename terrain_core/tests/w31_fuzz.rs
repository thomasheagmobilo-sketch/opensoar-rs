// SPDX-License-Identifier: GPL-2.0-or-later
//! w31: Mutanten durch den Gelaende-Cache und die World-Datei, danach Hoehenabfragen.
#[path = "../../fuzz_w31/mutator.rs"]
mod mutator;

use geo_core::GeoPoint;
use math_core::Angle;
use terrain_core::map::RasterMap;
use terrain_core::types::{ByteReader, TerrainHeight};
use terrain_core::worldfile::load_world_file;

fn ort(lon: f64, lat: f64) -> GeoPoint {
    GeoPoint::new(Angle::degrees(lon), Angle::degrees(lat))
}

fn abfragen(m: &RasterMap) {
    let b = *m.get_bounds();
    let mitte = m.get_map_center();
    let orte = [mitte, b.get_north_west(), b.get_south_east(), ort(10.5, 50.5), ort(0.0, 0.0), ort(-179.0, -89.0)];
    let mut puffer = [TerrainHeight::INVALID; 64];
    for a in &orte {
        let _ = m.get_height(a);
        let _ = m.get_interpolated_height(a);
        let _ = m.pixel_distance(a, 3);
        for z in &orte {
            m.scan_line(a, z, &mut puffer, 64, true);
            let _ = m.first_intersection(a, 1000, z, 500, 800, 3000, 150);
        }
    }
}

/// Kopf und Kacheln kommen aus der Eingabe, das Uebersichtsbild (8 KiB) wird als Nullen angehaengt.
fn cache(d: &[u8]) -> bool {
    // Groessen ueber 4096x4096 Punkte oder 64x64 Kacheln nicht anlegen (Speicher des Pruefrechners)
    let u = |i: usize| d.get(i..i + 4).map_or(0, |b| u32::from_le_bytes([b[0], b[1], b[2], b[3]]));
    if u(4) > 4096 || u(8) > 4096 || u(16) > 64 || u(20) > 64 {
        return false;
    }
    let mut daten = d.to_vec();
    daten.resize(d.len() + 8192, 0);
    let mut m = RasterMap::new();
    let ok = m.load_cache(&mut ByteReader::new(&daten)).is_ok();
    if ok && m.is_defined() {
        abfragen(&m);
    }
    ok
}

fn saat_cache() -> Vec<u8> {
    let mut d = Vec::new();
    for v in [terrain_core::tile_cache::CACHE_VERSION, 1024, 1024] {
        d.extend_from_slice(&v.to_le_bytes());
    }
    for v in [256u16, 256] {
        d.extend_from_slice(&v.to_le_bytes());
    }
    for v in [4u32, 4, 4, 0] {
        d.extend_from_slice(&v.to_le_bytes());
    }
    for grad in [10.0f64, 11.0, 50.0, 51.0] {
        d.extend_from_slice(&grad.to_radians().to_le_bytes());
    }
    d.extend_from_slice(&[0u8; 32]); // vier Marker
    for v in [0u32, 0, 0, 256, 256, u32::MAX] {
        d.extend_from_slice(&v.to_le_bytes());
    }
    d
}

fn welt(d: &[u8]) -> bool {
    let b = load_world_file(Some(d), 1024, 1024);
    let _ = load_world_file(Some(d), 0, u32::MAX);
    b.is_valid()
}

#[test]
fn w31_gelaende_cache() {
    mutator::fuzz("gelaende_cache", cache, &[&saat_cache()], &["\u{0}\u{0}", "\u{7f}", "\u{1}"], 400, 10);
}

#[test]
fn w31_world_datei() {
    let saat: &[u8] = b"0.0008333\r\n0.0\r\n0.0\r\n-0.0008333\r\n10.0\r\n51.0\r\n";
    mutator::fuzz("world_datei", welt, &[saat], &["\n", "\r\n", "-", ".", "e", " "], 3000, 20);
}
