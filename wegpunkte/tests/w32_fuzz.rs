// SPDX-License-Identifier: GPL-2.0-or-later
// Übersetzt aus OpenSoar/XCSoar (Copyright The XCSoar Project)
//! w32: Mutanten durch den ZIP-Container (zzip-Ersatz), danach Verzeichnis und jeden Eintrag lesen.
#[path = "../../fuzz_w31/mutator.rs"]
mod mutator;

use wegpunkte::zzip::{ZipArchive, ZipReader};

/// raw deflate von 3 x "hallo welt, hallo welt, hallo hallo hallo\n" (126 Byte, feste Huffman-Codes)
const DEFLATE: &[u8] = &[
    0xcb, 0x48, 0xcc, 0xc9, 0xc9, 0x57, 0x28, 0x4f, 0xcd, 0x29, 0xd1, 0x51, 0xc8, 0xc0, 0x60, 0x23, 0x91, 0x5c, 0x19,
    0x34, 0x50, 0x09, 0x00,
];

struct Eintrag<'a> {
    name: &'a [u8],
    compr: u16,
    daten: &'a [u8],
    usize_: u32,
}

/// Kleinstes Archiv: lokale Köpfe, Zentralverzeichnis, Ende-Satz. `lokal_extra` steht nur im lokalen Kopf.
fn archiv(e: &[Eintrag], lokal_extra: u16) -> Vec<u8> {
    let (mut d, mut zentral) = (Vec::new(), Vec::new());
    let w16 = |v: &mut Vec<u8>, x: u16| v.extend_from_slice(&x.to_le_bytes());
    let w32 = |v: &mut Vec<u8>, x: u32| v.extend_from_slice(&x.to_le_bytes());
    for x in e {
        let off = d.len() as u32;
        d.extend_from_slice(b"PK\x03\x04");
        for v in [20, 0, x.compr, 0, 0] {
            w16(&mut d, v);
        }
        for v in [0, x.daten.len() as u32, x.usize_] {
            w32(&mut d, v);
        }
        w16(&mut d, x.name.len() as u16);
        w16(&mut d, lokal_extra);
        d.extend_from_slice(x.name);
        d.extend_from_slice(x.daten);

        zentral.extend_from_slice(b"PK\x01\x02");
        for v in [20, 20, 0, x.compr, 0, 0] {
            w16(&mut zentral, v);
        }
        for v in [0, x.daten.len() as u32, x.usize_] {
            w32(&mut zentral, v);
        }
        for v in [x.name.len() as u16, 0, 0, 0, 0] {
            w16(&mut zentral, v);
        }
        w32(&mut zentral, 0);
        w32(&mut zentral, off);
        zentral.extend_from_slice(x.name);
    }
    let (seek, size) = (d.len() as u32, zentral.len() as u32);
    d.extend_from_slice(&zentral);
    d.extend_from_slice(b"PK\x05\x06");
    for v in [0, 0, e.len() as u16, e.len() as u16] {
        w16(&mut d, v);
    }
    w32(&mut d, size);
    w32(&mut d, seek);
    w16(&mut d, 0);
    d
}

fn ablage(name: &str, d: &[u8]) -> std::path::PathBuf {
    let p = std::env::temp_dir().join(format!("w32_{name}_{}.zip", std::process::id()));
    std::fs::write(&p, d).expect("Probedatei");
    p
}

fn zip(d: &[u8]) -> bool {
    let p = ablage("fuzz", d);
    let Ok(a) = ZipArchive::open(p.as_os_str().as_encoded_bytes()) else { return false };
    let mut gelesen = false;
    for n in a.names().iter().take(12) {
        let _ = a.exists(n);
        let Ok(mut r) = ZipReader::new(&a, n) else { continue };
        let _ = r.get_size();
        let mut summe = 0usize;
        for lauf in 0..2000 {
            let mut puffer = [0u8; 4096];
            let n = if lauf % 3 == 0 { 7 } else { puffer.len() };
            match r.read(&mut puffer[..n]) {
                Ok(0) | Err(_) => break,
                Ok(n) => summe += n,
            }
            assert!(summe <= 1 << 23, "mehr als 8 MiB aus 8 KiB");
        }
        let _ = r.get_position();
        gelesen |= summe > 0;
    }
    gelesen
}

#[test]
fn w32_zip() {
    let gespeichert = archiv(&[Eintrag { name: b"a.cup", compr: 0, daten: b"hallo", usize_: 5 }], 0);
    let gepackt = archiv(&[Eintrag { name: b"b.txt", compr: 8, daten: DEFLATE, usize_: 126 }], 0);
    let beide = archiv(
        &[
            Eintrag { name: b"a", compr: 0, daten: b"hallo", usize_: 5 },
            Eintrag { name: b"b", compr: 8, daten: &[1, 3, 0, 0xfc, 0xff, b'a', b'b', b'c'], usize_: 3 },
        ],
        0,
    );
    mutator::fuzz("zip", zip, &[&gespeichert, &gepackt, &beide], &["PK\x01\x02", "PK\x03\x04", "PK\x05\x06", "PK\x06\x06"], 2500, 10);
}

fn erstes_lesen(fall: &str, d: &[u8]) -> (u64, usize) {
    let p = ablage(fall, d);
    let a = ZipArchive::open(p.as_os_str().as_encoded_bytes()).expect("Archiv");
    let mut r = ZipReader::new(&a, b"a").expect("Eintrag");
    let mut puffer = [0u8; 64];
    let n = r.read(&mut puffer).expect("lesen");
    (r.get_size(), n)
}

/// Original (zzip): Datenanfang laut lokalem Kopf hinter dem Dateiende, `read` liefert 0.
#[test]
fn fund_zip_daten_hinter_dem_dateiende() {
    let d = archiv(&[Eintrag { name: b"a", compr: 0, daten: b"hallo", usize_: 5 }], 0xffff);
    assert_eq!(erstes_lesen("hinter", &d), (5, 0));
}

/// Original: `ZZIP_STAT::st_size` ist `int`, GetSize() liefert für 0xffffffff den Wert 2^64-1.
#[test]
fn fund_zip_groesse_ab_2_gib() {
    let d = archiv(&[Eintrag { name: b"a", compr: 0, daten: b"hallo", usize_: u32::MAX }], 0);
    assert_eq!(erstes_lesen("gross", &d).0, u64::MAX);
}
