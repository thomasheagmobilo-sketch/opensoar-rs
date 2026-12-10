// SPDX-License-Identifier: GPL-2.0-or-later
//! w31: kaputte Gelaende-Cache-Koepfe, die das Laden bestehen und erst bei den Abfragen schaden.

use geo_core::GeoPoint;
use math_core::Angle;
use std::sync::mpsc;
use std::time::Duration;
use terrain_core::map::RasterMap;
use terrain_core::types::{ByteReader, TerrainHeight};

fn kopf(n_tiles: (u32, u32), grenzen: [f64; 4]) -> Vec<u8> {
    let mut d = Vec::new();
    for v in [terrain_core::tile_cache::CACHE_VERSION, 1024, 1024] {
        d.extend_from_slice(&v.to_le_bytes());
    }
    for v in [256u16, 256] {
        d.extend_from_slice(&v.to_le_bytes());
    }
    for v in [n_tiles.0, n_tiles.1, 4, 0] {
        d.extend_from_slice(&v.to_le_bytes());
    }
    // West, Ost, Sued, Nord
    for grad in grenzen {
        d.extend_from_slice(&grad.to_radians().to_le_bytes());
    }
    d.extend_from_slice(&[0u8; 32]); // vier Marker
    d.extend_from_slice(&u32::MAX.to_le_bytes()); // keine Kachel
    d.resize(d.len() + 8192, 0); // Uebersichtsbild
    d
}

/// Laedt und fragt in einem eigenen Faden ab; ein Haenger laesst den Test nach 10 s scheitern.
fn abfragen(daten: Vec<u8>) {
    let (tx, rx) = mpsc::channel();
    std::thread::spawn(move || {
        let mut m = RasterMap::new();
        m.load_cache(&mut ByteReader::new(&daten)).expect("Kopf wird angenommen");
        let ort = |lon, lat| GeoPoint::new(Angle::degrees(lon), Angle::degrees(lat));
        let b = *m.get_bounds();
        let orte = [m.get_map_center(), b.get_north_west(), b.get_south_east(), ort(10.5, 50.5), ort(0.0, 0.0)];
        let mut puffer = [TerrainHeight::INVALID; 64];
        for a in &orte {
            let _ = m.get_height(a);
            let _ = m.get_interpolated_height(a);
            for z in &orte {
                m.scan_line(a, z, &mut puffer, 64, true);
                let _ = m.first_intersection(a, 1000, z, 500, 800, 3000, 150);
            }
        }
        tx.send(()).ok();
    });
    rx.recv_timeout(Duration::from_secs(10)).expect("Abfragen: Panik oder Haenger");
}

#[test]
fn zu_wenige_kacheln_fuer_die_groesse() {
    abfragen(kopf((1, 4), [10.0, 11.0, 50.0, 51.0]));
}

#[test]
fn sued_ueber_nord() {
    abfragen(kopf((4, 4), [10.0, 11.0, 57.161_972_439_135_29, 51.0]));
}
