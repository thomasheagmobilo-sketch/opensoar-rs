// SPDX-License-Identifier: GPL-2.0-or-later
// Übersetzt aus OpenSoar/XCSoar (Copyright The XCSoar Project)
//! w32: Geländecache-Köpfe mit riesigen Größen (Speicherfresser).

use terrain_core::map::RasterMap;
use terrain_core::types::{ByteReader, TerrainHeight};

fn kopf(groesse: (u32, u32), rest: usize) -> Vec<u8> {
    let mut d = Vec::new();
    for v in [terrain_core::tile_cache::CACHE_VERSION, groesse.0, groesse.1] {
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
    d.extend_from_slice(&u32::MAX.to_le_bytes()); // keine Kachel
    d.resize(d.len() + rest, 0);
    d
}

fn lade(daten: &[u8]) -> (bool, (u32, u32)) {
    let mut m = RasterMap::new();
    let ok = m.load_cache(&mut ByteReader::new(daten)).is_ok();
    let o = m.cache.overview.get_size();
    (ok, (o.x, o.y))
}

#[test]
fn fund_uebersicht_flaeche_laeuft_ueber() {
    // 65536 x 65536 Punkte: die 32-Bit-Fläche ist 0
    assert!(!lade(&kopf((1024 * 1024, 1024 * 1024), 64)).0);
}

#[test]
fn fund_riesige_uebersicht_ohne_daten_wird_nicht_angelegt() {
    assert_eq!(lade(&kopf((100_000, 100_000), 64)), (false, (0, 0)));
}

#[test]
fn passende_uebersicht_wird_weiter_geladen() {
    assert_eq!(lade(&kopf((2048, 1024), 128 * 64 * 2)), (true, (128, 64)));
}

/// Köpfe aus Randwerten und zufälligen Kacheleinträgen; was lädt, wird auch abgefragt.
#[test]
fn w32_randwerte_im_cachekopf() {
    let mut z: u64 = 0x9e37_79b9_7f4a_7c15;
    let mut zufall = move |n: usize| {
        z ^= z << 13;
        z ^= z >> 7;
        z ^= z << 17;
        (z % n as u64) as usize
    };
    let groessen = [1024u32, 1025, 1039, 2048, 4095, 4096, 1023, 65_535, 65_536, 1_048_575, 1_048_576, 1_048_577, u32::MAX];
    let kacheln = [16u32, 17, 256, 16_384, 15, 16_385, 0];
    let anzahl = [1u32, 4, 1024, 0, 1025, u32::MAX];
    let werte = [0u32, 1, 255, 1024, 4096, 0x7fff_ffff, 0x8000_0000, u32::MAX - 1];
    let runden: usize = std::env::var("W31_RUNDEN").ok().and_then(|v| v.parse().ok()).unwrap_or(400);
    let mut geladen = 0;
    for _ in 0..runden {
        // überwiegend die vorderen (gültigen) Werte
        let g = |zufall: &mut dyn FnMut(usize) -> usize, n: usize, gut: usize| {
            if zufall(8) == 0 { zufall(n) } else { zufall(gut) }
        };
        let mut d = Vec::new();
        let sx = groessen[g(&mut zufall, groessen.len(), 6)];
        let sy = groessen[g(&mut zufall, groessen.len(), 6)];
        for v in [terrain_core::tile_cache::CACHE_VERSION, sx, sy] {
            d.extend_from_slice(&v.to_le_bytes());
        }
        for _ in 0..2 {
            d.extend_from_slice(&(kacheln[g(&mut zufall, kacheln.len(), 4)] as u16).to_le_bytes());
        }
        for _ in 0..2 {
            d.extend_from_slice(&anzahl[g(&mut zufall, anzahl.len(), 3)].to_le_bytes());
        }
        for v in [4u32, 0] {
            d.extend_from_slice(&v.to_le_bytes());
        }
        for grad in [10.0f64, 11.0, 50.0, 51.0] {
            d.extend_from_slice(&grad.to_radians().to_le_bytes());
        }
        d.extend_from_slice(&[0u8; 32]);
        for i in 0..zufall(4) {
            d.extend_from_slice(&(i as u32).to_le_bytes());
            for _ in 0..4 {
                d.extend_from_slice(&werte[zufall(werte.len())].to_le_bytes());
            }
        }
        d.extend_from_slice(&u32::MAX.to_le_bytes());
        let braucht = u64::from(sx.div_ceil(16)) * u64::from(sy.div_ceil(16)) * 2;
        let rest = if braucht <= 1 << 17 && zufall(8) != 0 { braucht as usize } else { zufall(64) };
        d.extend((0..rest).map(|i| i as u8));

        let mut m = RasterMap::new();
        if m.load_cache(&mut ByteReader::new(&d)).is_err() {
            continue;
        }
        geladen += 1;
        m.update_projection();
        let b = *m.get_bounds();
        let punkte = [b.get_north_west(), b.get_north_east(), b.get_south_west(), b.get_south_east(), b.get_center()];
        let mut zeile = [TerrainHeight::INVALID; 64];
        for p in &punkte {
            let _ = (m.get_height(p), m.get_interpolated_height(p));
            for q in &punkte {
                m.scan_line(p, q, &mut zeile, 64, true);
                let _ = m.first_intersection(p, 2000, q, 500, 1000, 5000, 100);
                let _ = m.ground_intersection(p, 2000, 1000, q, 0);
            }
        }
    }
    eprintln!("w32 cachekopf: {runden} Eingaben, {geladen} geladen");
    assert!(geladen * 10 >= runden, "{geladen}");
}
