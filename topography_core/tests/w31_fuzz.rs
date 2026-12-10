// SPDX-License-Identifier: GPL-2.0-or-later
//! w31: Mutanten durch .shp, .shx, .dbf, .qix und die Topografie-Indexdatei, danach Sichtbarkeit und Laden der Formen.
#[path = "../../fuzz_w31/mutator.rs"]
mod mutator;

use geo_core::{GeoBounds, GeoPoint};
use math_core::Angle;
use std::rc::Rc;
use topography_core::topography_store::TopographyStore;
use topography_core::zipdir::ZipDir;

fn ort(lon: f64, lat: f64) -> GeoPoint {
    GeoPoint::new(Angle::degrees(lon), Angle::degrees(lat))
}

const INDEX: &[u8] = b"x,100,town,1,64,64,64,2,50,20,255\n";

fn benutze(shp: &[u8], shx: &[u8], dbf: &[u8], qix: Option<&[u8]>, index: &[u8]) -> bool {
    // msSHPOpen legt je Satz Verweise an: riesige Satzzahlen nicht anlegen (Speicher des Pruefrechners)
    if let Some(b) = shx.get(24..28)
        && i32::from_be_bytes([b[0], b[1], b[2], b[3]]) > 4_000_000
    {
        return false;
    }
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

fn qix() -> Vec<u8> {
    let mut d = b"SQT\x01\x01\0\0\0".to_vec();
    for v in [2i32, 1, 0] {
        d.extend_from_slice(&v.to_le_bytes());
    }
    for v in [10.0f64, 50.0, 11.0, 51.0] {
        d.extend_from_slice(&v.to_le_bytes());
    }
    for v in [2i32, 0, 1, 0] {
        d.extend_from_slice(&v.to_le_bytes());
    }
    d
}

fn f_shp(d: &[u8]) -> bool {
    benutze(d, &form(3).1, &dbf(), None, INDEX)
}
fn f_shx(d: &[u8]) -> bool {
    benutze(&form(3).0, d, &dbf(), None, INDEX)
}
fn f_dbf(d: &[u8]) -> bool {
    let (shp, shx) = form(3);
    benutze(&shp, &shx, d, None, INDEX)
}
fn f_qix(d: &[u8]) -> bool {
    let (shp, shx) = form(3);
    benutze(&shp, &shx, &dbf(), Some(d), INDEX)
}
fn f_index(d: &[u8]) -> bool {
    let (shp, shx) = form(5);
    benutze(&shp, &shx, &dbf(), None, d)
}

const WOERTER: &[&str] = &["\u{0}\u{0}\u{0}\u{0}", "\u{7f}", "\u{1}", "\u{3}", "\u{5}", "\u{8}"];

#[test]
fn w31_shp() {
    mutator::fuzz("shp", f_shp, &[&form(3).0, &form(5).0], WOERTER, 300, 10);
}
#[test]
fn w31_shx() {
    mutator::fuzz("shx", f_shx, &[&form(3).1], WOERTER, 300, 5);
}
#[test]
fn w31_dbf() {
    mutator::fuzz("dbf", f_dbf, &[&dbf()], WOERTER, 300, 10);
}
#[test]
fn w31_qix() {
    mutator::fuzz("qix", f_qix, &[&qix()], WOERTER, 300, 10);
}
#[test]
fn w31_topografie_index() {
    mutator::fuzz("topografie_index", f_index, &[INDEX], &[",", "\n", "*", "-", "e9", "x"], 300, 10);
}
