// SPDX-License-Identifier: GPL-2.0-or-later
//! w31: kaputte Formdateien und Suchbaeume.

use geo_core::{GeoBounds, GeoPoint};
use math_core::Angle;
use std::rc::Rc;
use std::sync::mpsc;
use std::time::Duration;
use topography_core::topography_store::TopographyStore;
use topography_core::zipdir::ZipDir;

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

#[test]
fn abgeschnittene_formdatei() {
    let (mut shp, shx) = form(3);
    shp.truncate(100);
    let mut z = ZipDir::new();
    z.add(b"x.shp", shp);
    z.add(b"x.shx", shx);
    z.add(b"x.dbf", dbf());
    let mut s = TopographyStore::new();
    s.load(std::iter::once(b"x,100,town,1,64,64,64,2,50,20,255".to_vec()), None, Some(Rc::new(z)));
    assert_eq!(s.files.len(), 1);
    assert!(s.load_all().is_err());
}

/// Suchbaum, dessen Wurzel 536 Millionen Unterknoten angibt, aber danach endet.
#[test]
fn suchbaum_mit_riesiger_knotenzahl() {
    let mut baum = qix();
    let ende = baum.len();
    baum[ende - 4..].copy_from_slice(&(i32::MAX / 4).to_le_bytes());
    let (tx, rx) = mpsc::channel();
    std::thread::spawn(move || {
        let (shp, shx) = form(3);
        let mut z = ZipDir::new();
        z.add(b"x.shp", shp);
        z.add(b"x.shx", shx);
        z.add(b"x.dbf", dbf());
        z.add(b"x.qix", baum);
        let mut s = TopographyStore::new();
        s.load(std::iter::once(b"x,100,town,1,64,64,64,2,50,20,255".to_vec()), None, Some(Rc::new(z)));
        let ort = |lon, lat| GeoPoint::new(Angle::degrees(lon), Angle::degrees(lat));
        let b = GeoBounds::from_nw_se(ort(10.0, 50.4), ort(10.4, 50.0));
        tx.send(s.scan_visibility(10.0, &b, 1024)).ok();
    });
    assert_eq!(rx.recv_timeout(Duration::from_secs(5)).expect("Haenger"), 1);
}
