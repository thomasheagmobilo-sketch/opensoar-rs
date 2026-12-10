// SPDX-License-Identifier: GPL-2.0-or-later
// Übersetzt aus OpenSoar/XCSoar (Copyright The XCSoar Project)
//! w32: rueckwaerts springende QIX-Verweise und sehr grosse Satzzahlen.

use geo_core::{GeoBounds, GeoPoint};
use math_core::Angle;
use std::rc::Rc;
use topography_core::topography_store::TopographyStore;
use topography_core::zipdir::ZipDir;

#[path = "../../fuzz_w31/mutator.rs"]
mod mutator;

fn ort(lon: f64, lat: f64) -> GeoPoint {
    GeoPoint::new(Angle::degrees(lon), Angle::degrees(lat))
}

const INDEX: &[u8] = b"x,100,town,1,64,64,64,2,50,20,255\n";

fn benutze(shp: &[u8], shx: &[u8], dbf: &[u8], qix: Option<&[u8]>, index: &[u8]) -> bool {
    let mut z = ZipDir::new();
    z.add(b"x.shp", shp.to_vec());
    z.add(b"x.shx", shx.to_vec());
    z.add(b"x.dbf", dbf.to_vec());
    if let Some(q) = qix {
        z.add(b"x.qix", q.to_vec());
    }
    let mut s = TopographyStore::new();
    s.load(index.split(|&c| c == b'\n').map(<[u8]>::to_vec), None, Some(Rc::new(z)));
    let mut geladen = false;
    // erst ein Ausschnitt (nutzt die Suchstruktur), dann alles
    for (w, n, o, sued) in [(10.0, 50.4, 10.4, 50.0), (9.0, 52.0, 12.0, 49.0), (-179.0, 89.0, 179.0, -89.0)] {
        let b = GeoBounds::from_nw_se(ort(w, n), ort(o, sued));
        for massstab in [10.0, 5000.0, 1.0e9] {
            geladen |= s.scan_visibility(massstab, &b, 1024) > 0;
            let _ = s.get_next_scale_threshold(massstab);
        }
    }
    let _ = s.load_all();
    geladen
}

fn kopf(typ: u8, woerter: usize) -> Vec<u8> {
    let mut d = vec![0u8; 100];
    d[2] = 0x27;
    d[3] = 0x0a;
    d[24..28].copy_from_slice(&(woerter as i32).to_be_bytes());
    d[28..32].copy_from_slice(&1000i32.to_le_bytes());
    d[32] = typ;
    for (i, v) in [10.0f64, 50.0, 11.0, 51.0].iter().enumerate() {
        d[36 + 8 * i..44 + 8 * i].copy_from_slice(&v.to_le_bytes());
    }
    d
}

/// Zwei Saetze (Linienzug oder Flaeche mit einem Teil und vier Punkten) samt Verzeichnis.
fn form(typ: u8) -> (Vec<u8>, Vec<u8>) {
    let mut inhalt = Vec::new();
    inhalt.extend_from_slice(&(typ as i32).to_le_bytes());
    for v in [10.0f64, 50.0, 10.5, 50.5] {
        inhalt.extend_from_slice(&v.to_le_bytes());
    }
    for v in [1i32, 4, 0] {
        inhalt.extend_from_slice(&v.to_le_bytes());
    }
    for v in [10.0f64, 50.0, 10.5, 50.0, 10.5, 50.5, 10.0, 50.0] {
        inhalt.extend_from_slice(&v.to_le_bytes());
    }
    let mut shp = kopf(typ, 50 + 2 * (4 + inhalt.len() / 2));
    let mut shx = kopf(typ, 50 + 2 * 4);
    for i in 0..2i32 {
        shx.extend_from_slice(&((shp.len() / 2) as i32).to_be_bytes());
        shx.extend_from_slice(&((inhalt.len() / 2) as i32).to_be_bytes());
        shp.extend_from_slice(&(i + 1).to_be_bytes());
        shp.extend_from_slice(&((inhalt.len() / 2) as i32).to_be_bytes());
        shp.extend_from_slice(&inhalt);
    }
    (shp, shx)
}

fn dbf() -> Vec<u8> {
    let mut d = vec![0u8; 64];
    d[0] = 3;
    d[4] = 2; // Saetze
    d[8] = 65; // Kopflaenge
    d[10] = 11; // Satzlaenge
    d[32..36].copy_from_slice(b"name");
    d[43] = b'C';
    d[48] = 10;
    d.push(0x0d);
    d.extend_from_slice(b" Ort A      Ort B     ");
    d
}

/// Wurzel mit `kinder` Unterknoten; der erste liegt fernab und springt von seinem Ende um `zurueck` Byte zurueck.
fn qix_ruecksprung(kinder: i32, zurueck: i32) -> Vec<u8> {
    let mut d = b"SQT\x01\x01\0\0\0".to_vec();
    for v in [2i32, 1] {
        d.extend_from_slice(&v.to_le_bytes());
    }
    let knoten = |d: &mut Vec<u8>, offset: i32, r: [f64; 4]| {
        d.extend_from_slice(&offset.to_le_bytes());
        for v in r {
            d.extend_from_slice(&v.to_le_bytes());
        }
        d.extend_from_slice(&0i32.to_le_bytes()); // keine Formen
    };
    knoten(&mut d, 0, [10.0, 50.0, 11.0, 51.0]);
    d.extend_from_slice(&kinder.to_le_bytes());
    knoten(&mut d, -zurueck - 4, [100.0, 0.0, 101.0, 1.0]);
    d
}

fn mit_frist(f: fn()) {
    let (tx, rx) = std::sync::mpsc::channel();
    std::thread::spawn(move || {
        f();
        tx.send(()).ok();
    });
    rx.recv_timeout(std::time::Duration::from_secs(10)).expect("Panik oder Haenger");
}

#[test]
fn fund_qix_springt_zur_wurzel_zurueck() {
    mit_frist(|| {
        let (shp, shx) = form(3);
        // 84 = Wurzel (44) + Kindanfang (40): wieder bei der Wurzel
        assert!(benutze(&shp, &shx, &dbf(), Some(&qix_ruecksprung(2, 84)), INDEX));
    });
}

#[test]
fn fund_qix_kind_springt_auf_sich_selbst() {
    mit_frist(|| {
        let (shp, shx) = form(3);
        benutze(&shp, &shx, &dbf(), Some(&qix_ruecksprung(i32::MAX / 4, 40)), INDEX);
    });
}

#[test]
fn w32_riesige_satzzahlen() {
    mit_frist(|| {
        // 16 Mio. ist die Grenze von TopographyFile, 16 Mio. + 1 liegt darueber, 256 Mio. + 1 ueber der von msSHPOpen
        for saetze in [4_000_001usize, 16 * 1024 * 1024 + 1, 256_000_001] {
            let (shp, mut shx) = form(3);
            shx[24..28].copy_from_slice(&((50 + 4 * saetze) as i32).to_be_bytes());
            let uhr = std::time::Instant::now();
            benutze(&shp, &shx, &dbf(), None, INDEX);
            println!("{saetze} Saetze: {:?}", uhr.elapsed());
        }
    });
}

#[test]
fn w32_qix_rueckwaerts() {
    fn f(d: &[u8]) -> bool {
        let (shp, shx) = form(3);
        benutze(&shp, &shx, &dbf(), Some(d), INDEX)
    }
    let saat = [qix_ruecksprung(2, 84), qix_ruecksprung(3, 40), qix_ruecksprung(1000, 0)];
    let saat: Vec<&[u8]> = saat.iter().map(Vec::as_slice).collect();
    mutator::fuzz("qix_rueckwaerts", f, &saat, &["\u{0}\u{0}\u{0}\u{0}", "\u{7f}", "\u{1}", "\u{2}"], 300, 10);
}
