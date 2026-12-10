// SPDX-License-Identifier: GPL-2.0-or-later
// Übersetzt aus OpenSoar/XCSoar (Copyright The XCSoar Project)

//! w32 (a): binäre Geräteprotokolle gegen ein simuliertes Gerät.
//! Eingabe = Antwortstrom, durch `SEP` in Blöcke geteilt (zwischen zwei Blöcken liegt eine Funkpause).
//! `*_roh` fuzzt den Strom selbst, `*_inhalt` setzt gültige Rahmen und Prüfsummen um die Nutzdaten.
//! Jede Eingabe läuft zweimal: am Stromende verstummt das Gerät bzw. die Verbindung bricht ab.

#[path = "../../fuzz_w31/mutator.rs"]
mod mutator;

use std::cell::Cell;

use device_drivers::decl::{Declaration, RecordedFlightList, Waypoint};
use device_drivers::port::{advance_clock, runtime, timeout, Env, PResult, Port, MS};
use device_drivers::{
    cai302, crc16, crc8, ew, flarm, flarm_binary, imi_device, lx_eos_declare, lx_eos_download, nano_declare, nano_logger, vl_declare,
    vl_logger, vl_vlconv,
};
use geo_core::GeoPoint;
use math_core::Angle;

const SEP: [u8; 3] = [0xF7, 0xF7, 0xF7];

struct Sim {
    bloecke: Vec<Vec<u8>>,
    i: usize,
    pos: usize,
    abbruch: bool,
}

impl Sim {
    fn new(bloecke: &[Vec<u8>], abbruch: bool) -> Self {
        let mut bloecke = bloecke.to_vec();
        if bloecke.is_empty() {
            bloecke.push(Vec::new());
        }
        Sim { bloecke, i: 0, pos: 0, abbruch }
    }
    fn zu_ende(&self) -> bool {
        self.i + 1 >= self.bloecke.len() && self.pos >= self.bloecke[self.i].len()
    }
}

impl Port for Sim {
    fn write(&mut self, src: &[u8]) -> PResult<usize> {
        if self.abbruch && self.zu_ende() {
            return Err(runtime("Port write failed"));
        }
        Ok(src.len())
    }
    fn drain(&mut self) -> bool {
        true
    }
    fn flush(&mut self) {}
    fn get_state_ready(&self) -> bool {
        true
    }
    fn set_baudrate(&mut self, _: u32) {}
    fn get_baudrate(&self) -> u32 {
        9600
    }
    fn stop_rx_thread(&mut self) -> bool {
        true
    }
    fn start_rx_thread(&mut self) -> bool {
        true
    }
    fn read(&mut self, dest: &mut [u8]) -> PResult<usize> {
        let b = &self.bloecke[self.i][self.pos..];
        let n = b.len().min(dest.len());
        dest[..n].copy_from_slice(&b[..n]);
        self.pos += n;
        Ok(n)
    }
    fn wait_read_raw(&mut self, t: i64) -> PResult<()> {
        loop {
            if self.pos < self.bloecke[self.i].len() {
                return Ok(());
            }
            if self.i + 1 < self.bloecke.len() {
                self.i += 1;
                self.pos = 0;
                advance_clock(t.max(MS));
                if t < 500 * MS {
                    return Err(timeout("Pause"));
                }
                continue;
            }
            if self.abbruch {
                return Ok(());
            }
            advance_clock(t.max(MS));
            return Err(timeout("verstummt"));
        }
    }
}

/// Der Nutzer bricht nach vielen Abfragen ab (Gegenstück zum Abbrechen-Knopf bei endlos wartendem Treiber).
struct Umgebung(Cell<u32>);

impl Env for Umgebung {
    fn is_cancelled(&self) -> bool {
        self.0.set(self.0.get() + 1);
        self.0.get() > 20_000
    }
    fn sleep(&mut self, _: i64) {}
    fn set_progress_range(&mut self, _: u32) {}
    fn set_progress_position(&mut self, _: u32) {}
    fn set_error_message(&mut self, _: &[u8]) {}
}

fn umg() -> Umgebung {
    Umgebung(Cell::new(0))
}

fn teile(d: &[u8]) -> Vec<Vec<u8>> {
    let mut aus = vec![Vec::new()];
    let mut i = 0;
    while i < d.len() {
        if d[i..].starts_with(&SEP) {
            aus.push(Vec::new());
            i += SEP.len();
        } else {
            aus.last_mut().unwrap().push(d[i]);
            i += 1;
        }
    }
    aus
}

fn fuege(b: &[Vec<u8>]) -> Vec<u8> {
    b.join(&SEP[..])
}

fn beide(f: impl Fn(bool) -> bool) -> bool {
    let a = f(false);
    let b = f(true);
    a || b
}

fn datei(name: &str) -> std::path::PathBuf {
    std::env::temp_dir().join(format!("w32_{}_{name}.igc", std::process::id()))
}

fn aufgabe() -> Declaration {
    let mut d = Declaration::new();
    d.pilot_name = "Max Muster".into();
    d.aircraft_type = "DG-400".into();
    d.aircraft_registration = "D-KXXX".into();
    d.competition_id = "AB".into();
    for (i, n) in ["Start", "Wende", "Ziel"].iter().enumerate() {
        d.append(Waypoint {
            location: GeoPoint { longitude: Angle::degrees(10.0 + i as f64), latitude: Angle::degrees(51.0) },
            name: (*n).into(),
            shortname: (*n).into(),
            elevation: Some(300.0),
        });
    }
    d
}

// ---------------------------------------------------------------- Volkslogger

fn vl_bulk(daten: &[u8]) -> Vec<u8> {
    let crc = crc16::update_crc16_ccitt(daten, 0);
    let mut aus = vec![0x00, 0x10, 0x02];
    for &b in daten.iter().chain([(crc >> 8) as u8, crc as u8].iter()) {
        aus.push(b);
        if b == 0x10 {
            aus.push(0x10);
        }
    }
    aus.extend_from_slice(&[0x10, 0x03]);
    aus
}

fn vl_antwort(inhalte: &[&[u8]]) -> Vec<Vec<u8>> {
    let mut b = vec![b"LLLL".to_vec(), Vec::new()];
    b.extend(inhalte.iter().map(|d| vl_bulk(d)));
    b
}

fn vl_liste_lauf(bloecke: &[Vec<u8>], abbruch: bool) -> bool {
    let mut list = RecordedFlightList::default();
    let r = vl_logger::read_flight_list(&mut Sim::new(bloecke, abbruch), &mut list, &mut umg());
    matches!(r, Ok(true)) && !list.v.is_empty()
}

fn vl_flug_lauf(bloecke: &[Vec<u8>], abbruch: bool) -> bool {
    let mut info = device_drivers::decl::RecordedFlightInfo::new();
    info.volkslogger = 0;
    let mut out = Vec::new();
    let r = vl_logger::download_flight(&mut Sim::new(bloecke, abbruch), 9600, &info, true, &mut out, &mut umg());
    matches!(r, Ok(true)) && out.len() > 100
}

fn vl_decl_lauf(bloecke: &[Vec<u8>], abbruch: bool) -> bool {
    let d = aufgabe();
    let r = vl_declare::declare(&mut Sim::new(bloecke, abbruch), 9600, &d, None, &mut umg());
    matches!(r, Ok(true))
}

fn z_vl_liste_roh(d: &[u8]) -> bool {
    let b = teile(d);
    beide(|a| vl_liste_lauf(&b, a))
}

fn z_vl_liste_inhalt(d: &[u8]) -> bool {
    let b = vl_antwort(&[d]);
    beide(|a| vl_liste_lauf(&b, a))
}

fn z_vl_flug_inhalt(d: &[u8]) -> bool {
    let t = teile(d);
    let sig = t.get(1).cloned().unwrap_or_default();
    let mut b = vl_antwort(&[&t[0]]);
    b.push(Vec::new());
    b.push(vl_bulk(&sig));
    beide(|a| vl_flug_lauf(&b, a))
}

fn z_vl_decl_inhalt(d: &[u8]) -> bool {
    let mut b = vl_antwort(&[d]);
    b.push(Vec::new());
    b.extend_from_slice(&[b"LLLL".to_vec(), Vec::new(), vec![0], vec![6], vec![6], Vec::new(), vec![0]]);
    beide(|a| vl_decl_lauf(&b, a))
}

/// Verzeichnis mit einem Flug.
fn vl_saat_liste() -> Vec<u8> {
    let mut v = vec![0x40];
    v.extend_from_slice(&[0xA0, 0, 0x01, 0x00, 0x00, 0x26, 0x07, 0x15]);
    v.extend_from_slice(&[0x20, 19, 0x01]);
    v.extend_from_slice(b"Pilot\0\0\0\0\0\0\0\0\0\0\0");
    v.extend_from_slice(&[0x00, 12, 1, 0x61, 0, 0, 0, 0, 0, 0, 0, 0]);
    v.extend_from_slice(&[0x60, 0x00, 0x10, 0x00, 0, 0, 0]);
    v.extend_from_slice(&[0x40; 4]);
    v
}

/// Kleiner Flug: Kopf, Datum, Pilot, zwei Positionen.
fn vl_saat_flug() -> Vec<u8> {
    let mut v = vec![0x40];
    v.extend_from_slice(&[0x20, 10, 0x50, 0x01, 0x02, 0x01, 0x40, 0x42, 0x00, 0x05]);
    v.extend_from_slice(&[0xA0, 0, 0x01, 0x00, 0x00, 0x26, 0x07, 0x15]);
    v.extend_from_slice(&[0x20, 43, 0x01]);
    v.extend_from_slice(&[b'P'; 40]);
    v.extend_from_slice(&[0x90, 0x10, 1, 0x2E, 0xB0, 0x00, 0x09, 0x27, 0xC0, 0x03, 0x40]);
    v.extend_from_slice(&[0x90, 0x10, 1, 0x2E, 0xB1, 0x00, 0x09, 0x27, 0xC1, 0x03, 0x40]);
    v.extend_from_slice(&[0x60; 8]);
    v
}

// ---------------------------------------------------------------- FLARM binär

fn flarm_rahmen(seq: u32, typ: u8, rest: &[u8]) -> Vec<u8> {
    let mut nutz = vec![seq as u8, (seq >> 8) as u8];
    nutz.extend_from_slice(rest);
    let kopf = flarm_binary::prepare_frame_header_seq(seq, typ, &nutz);
    let mut aus = vec![0x73];
    for &b in kopf.to_bytes().iter().chain(nutz.iter()) {
        match b {
            0x78 => aus.extend_from_slice(&[0x78, 0x55]),
            0x73 => aus.extend_from_slice(&[0x78, 0x31]),
            _ => aus.push(b),
        }
    }
    aus
}

/// Block = [Art (gerade ACK, ungerade NACK), Versatz der Folgenummer, Nutzdaten ...]
fn flarm_aus_inhalt(d: &[u8]) -> Vec<Vec<u8>> {
    teile(d)
        .iter()
        .enumerate()
        .map(|(n, t)| {
            let art = if t.first().is_some_and(|a| a & 1 == 1) { 0xB7 } else { 0xA0 };
            let versatz = t.get(1).copied().unwrap_or(0) as u32;
            flarm_rahmen(n as u32 + versatz, art, t.get(2..).unwrap_or(&[]))
        })
        .collect()
}

fn flarm_liste_lauf(b: &[Vec<u8>], abbruch: bool) -> bool {
    let mut port = Sim::new(b, abbruch);
    let mut dev = flarm::FlarmDevice::new(&mut port);
    dev.sleep_fn = |_| {};
    let mut list = RecordedFlightList::default();
    let _ = dev.read_flight_list(&mut list, &mut umg());
    !list.v.is_empty()
}

fn flarm_flug_lauf(b: &[Vec<u8>], abbruch: bool) -> bool {
    let mut port = Sim::new(b, abbruch);
    let mut dev = flarm::FlarmDevice::new(&mut port);
    dev.sleep_fn = |_| {};
    let info = device_drivers::decl::RecordedFlightInfo::new();
    let p = datei("flarm");
    let r = dev.download_flight(&info, &p, &mut umg());
    let _ = std::fs::remove_file(&p);
    matches!(r, Ok(true))
}

fn z_flarm_liste_roh(d: &[u8]) -> bool {
    let b = teile(d);
    beide(|a| flarm_liste_lauf(&b, a))
}
fn z_flarm_liste_inhalt(d: &[u8]) -> bool {
    let b = flarm_aus_inhalt(d);
    beide(|a| flarm_liste_lauf(&b, a))
}
fn z_flarm_flug_roh(d: &[u8]) -> bool {
    let b = teile(d);
    beide(|a| flarm_flug_lauf(&b, a))
}
fn z_flarm_flug_inhalt(d: &[u8]) -> bool {
    let b = flarm_aus_inhalt(d);
    beide(|a| flarm_flug_lauf(&b, a))
}

/// Konfiguration und Deklaration (NMEA, `$PFLAC,A,...`).
fn z_flarm_konfig(d: &[u8]) -> bool {
    let b = teile(d);
    beide(|a| {
        let mut port = Sim::new(&b, a);
        let mut dev = flarm::FlarmDevice::new(&mut port);
        dev.sleep_fn = |_| {};
        let mut buf = [0u8; 64];
        let r1 = dev.get_config(b"PILOT", &mut buf, &mut umg());
        let (mut reichweite, mut baud, mut stumm) = (0, 0, false);
        let r2 = dev.get_range(&mut reichweite, &mut umg());
        let r3 = dev.get_baud_rate(&mut baud, &mut umg());
        let _ = dev.get_stealth_mode(&mut stumm, &mut umg());
        let _ = dev.declare(&aufgabe(), &mut umg());
        matches!(r1, Ok(true)) || matches!(r2, Ok(true)) || matches!(r3, Ok(true))
    })
}

// ---------------------------------------------------------------- CAI 302

fn cai_neu(port: &mut Sim) -> cai302::Cai302Device<'_> {
    cai302::Cai302Device::new(cai302::Config { uses_speed: false, bulk_baud_rate: 9600, baud_rate: 9600 }, port, |_| {})
}

fn cai_gross(daten: &[u8]) -> Vec<u8> {
    let n = daten.len() + 5;
    let mut v = vec![(n >> 8) as u8, n as u8, 0, 0, 0];
    v.extend_from_slice(daten);
    v.extend_from_slice(b"up>");
    v
}

fn cai_kurz(daten: &[u8]) -> Vec<u8> {
    let mut v = vec![(daten.len() + 3) as u8, 0, 0];
    v.extend_from_slice(daten);
    v.extend_from_slice(b"up>");
    v
}

fn z_cai_liste(d: &[u8]) -> bool {
    let b = teile(d);
    beide(|a| {
        let mut port = Sim::new(&b, a);
        let mut dev = cai_neu(&mut port);
        let mut list = RecordedFlightList::default();
        let _ = dev.read_flight_list(&mut list, &mut umg());
        !list.v.is_empty()
    })
}

fn z_cai_flug(d: &[u8]) -> bool {
    let b = teile(d);
    beide(|a| {
        let mut port = Sim::new(&b, a);
        let mut dev = cai_neu(&mut port);
        let info = device_drivers::decl::RecordedFlightInfo::new();
        let p = datei("cai");
        let r = dev.download_flight(&info, &p, &mut umg());
        let _ = std::fs::remove_file(&p);
        matches!(r, Ok(true))
    })
}

fn z_cai_konfig(d: &[u8]) -> bool {
    let b = teile(d);
    let decl = beide(|a| {
        let mut port = Sim::new(&b, a);
        let mut dev = cai_neu(&mut port);
        matches!(dev.declare(&aufgabe(), &[300.0; 3], &mut umg()), Ok(true))
    });
    let piloten = beide(|a| {
        let mut port = Sim::new(&b, a);
        let mut dev = cai_neu(&mut port);
        let mut info = [0u8; 32];
        let r1 = dev.read_general_info(&mut info, &mut umg());
        let mut v = Vec::new();
        let mut active = 0;
        let r2 = dev.read_pilot_list(&mut v, &mut active, &mut umg());
        let mut nav = [0u8; 38];
        let _ = dev.read_navpoint_count(&mut umg());
        let _ = dev.read_navpoint(0, &mut nav, &mut umg());
        matches!(r1, Ok(true)) || matches!(r2, Ok(true))
    });
    decl || piloten
}

fn cai_saat_liste() -> Vec<u8> {
    let mut f = vec![0u8; 289];
    f[1] = 26;
    f[2] = 7;
    f[3] = 15;
    f[4] = 10;
    f[10] = 11;
    let mut v = b"cmd>up>".to_vec();
    v.extend(cai_gross(&f));
    v.extend(cai_gross(&[]));
    v
}

fn cai_saat_flug() -> Vec<u8> {
    let mut v = b"cmd>up>".to_vec();
    v.extend(cai_gross(&[0, 0, 8, 0, 1]));
    v.extend(cai_gross(&[0, 8, b'A', b'B', b'C', b'D', b'E', b'F', b'G', b'H']));
    v.extend(cai_gross(&[0, 0, 0, 0, 0, 0, 0, 0, 0, 0]));
    let mut sig = vec![0u8; 203];
    sig[1] = 4;
    v.extend(cai_gross(&sig));
    v
}

fn cai_saat_konfig() -> Vec<u8> {
    let mut v = b"cmd>up>".to_vec();
    v.extend(cai_kurz(&[b'1'; 32]));
    v.extend(cai_kurz(&[1, 50, 0]));
    v.extend(cai_gross(&[b'x'; 50]));
    v
}

// ---------------------------------------------------------------- IMI

fn imi_msg(kopf: &[u8], daten: &[u8]) -> Vec<u8> {
    let k = |i: usize| kopf.get(i).copied().unwrap_or(0);
    let mut m = vec![0, 0, k(0), k(1), k(2), k(3), k(4), k(5)];
    m.extend_from_slice(&(daten.len() as u16).to_le_bytes());
    m.extend_from_slice(daten);
    let mut aus = vec![b'E', b'X'];
    aus.extend_from_slice(&m);
    let crc = crc16::update_crc16_ccitt(&m, 0xffff);
    aus.extend_from_slice(&crc.to_be_bytes());
    aus
}

/// HELLO und DEVICEINFO fest, danach Block = [msg_id, p1, p2lo, p2hi, p3lo, p3hi, Nutzdaten ...]
fn imi_aus_inhalt(d: &[u8]) -> Vec<Vec<u8>> {
    let mut b = vec![imi_msg(&[0x10], &[]), imi_msg(&[0x14], &[0; 64])];
    b.extend(teile(d).iter().map(|t| {
        let n = t.len().min(6);
        imi_msg(&t[..n], &t[n..t.len().min(n + 2048)])
    }));
    b
}

fn imi_liste_lauf(b: &[Vec<u8>], abbruch: bool) -> bool {
    let mut port = Sim::new(b, abbruch);
    let mut dev = imi_device::ImiDevice::new();
    let mut list = RecordedFlightList::default();
    let _ = dev.read_flight_list(&mut port, &mut list, &mut umg());
    !list.v.is_empty()
}

fn imi_flug_lauf(b: &[Vec<u8>], abbruch: bool) -> bool {
    let mut port = Sim::new(b, abbruch);
    let mut dev = imi_device::ImiDevice::new();
    let info = device_drivers::decl::RecordedFlightInfo::new();
    let p = datei("imi");
    let r = dev.download_flight(&mut port, &info, &p, &mut umg());
    let _ = std::fs::remove_file(&p);
    matches!(r, Ok(true))
}

fn z_imi_liste_roh(d: &[u8]) -> bool {
    let b = teile(d);
    beide(|a| imi_liste_lauf(&b, a))
}
fn z_imi_liste_inhalt(d: &[u8]) -> bool {
    let b = imi_aus_inhalt(d);
    beide(|a| imi_liste_lauf(&b, a))
}
fn z_imi_flug_inhalt(d: &[u8]) -> bool {
    let b = imi_aus_inhalt(d);
    beide(|a| imi_flug_lauf(&b, a))
}
fn z_imi_decl_inhalt(d: &[u8]) -> bool {
    let b = imi_aus_inhalt(d);
    beide(|a| {
        let mut port = Sim::new(&b, a);
        let mut dev = imi_device::ImiDevice::new();
        matches!(dev.declare(&mut port, &aufgabe(), &mut umg()), Ok(true))
    })
}

fn imi_saat_liste() -> Vec<u8> {
    let mut m = vec![0x40, 1, 0xFF, 0xFF, 0, 0];
    m.extend_from_slice(&[0x11; 96]);
    m
}

fn imi_saat_flug() -> Vec<u8> {
    // FLASH-Antwort 1024 Byte (Kopf des Flugs, 1 Fix), dann ein Fix-Block.
    let mut kopf = vec![0x30, 0, 0, 0, 0, 4];
    let mut f = vec![0u8; 1024];
    f[768 + 8] = 1;
    kopf.extend_from_slice(&f);
    let mut fix = vec![0x30, 0, 0, 0, 16, 0];
    fix.extend_from_slice(&[0x22; 16]);
    fuege(&[kopf, fix])
}

// ---------------------------------------------------------------- LX Eos

fn eos_mit_crc(d: &[u8]) -> Vec<u8> {
    let mut v = d.to_vec();
    let c = (0..=255u8).find(|&c| crc8::update_crc8(&[c], crc8::update_crc8(&v, 0xFF)) == 0).unwrap_or(0);
    v.push(c);
    v
}

/// Strom beginnt mit einer Pause; jeder weitere Block bekommt 0x06 davor und die Prüfsumme dahinter.
fn eos_aus_inhalt(d: &[u8]) -> Vec<Vec<u8>> {
    let mut b = vec![Vec::new()];
    for t in teile(d) {
        let mut m = vec![0x06];
        m.extend_from_slice(&t);
        b.push(eos_mit_crc(&m));
        b.push(Vec::new());
    }
    b
}

fn eos_liste_lauf(b: &[Vec<u8>], abbruch: bool) -> bool {
    let mut list = RecordedFlightList::default();
    let _ = lx_eos_download::read_flight_list(&mut Sim::new(b, abbruch), &mut list, &mut umg());
    !list.v.is_empty()
}

fn eos_flug_lauf(b: &[Vec<u8>], abbruch: bool) -> bool {
    let mut info = device_drivers::decl::RecordedFlightInfo::new();
    info.lx_eos_flight_id = 1;
    info.lx_eos_file_size = 16;
    let p = datei("eos");
    let r = lx_eos_download::download_flight(&mut Sim::new(b, abbruch), &info, &p, &mut umg());
    let _ = std::fs::remove_file(&p);
    matches!(r, Ok(true))
}

fn z_eos_liste_roh(d: &[u8]) -> bool {
    let b = teile(d);
    beide(|a| eos_liste_lauf(&b, a))
}
fn z_eos_liste_inhalt(d: &[u8]) -> bool {
    let b = eos_aus_inhalt(d);
    beide(|a| eos_liste_lauf(&b, a))
}
fn z_eos_flug_inhalt(d: &[u8]) -> bool {
    let b = eos_aus_inhalt(d);
    beide(|a| eos_flug_lauf(&b, a))
}
fn z_eos_decl(d: &[u8]) -> bool {
    let b = teile(d);
    beide(|a| lx_eos_declare::declare(&mut Sim::new(&b, a), &aufgabe(), &mut umg()))
}

fn eos_saat_liste() -> Vec<u8> {
    let mut info = vec![0u8; 92];
    info[12..16].copy_from_slice(&2_461_000u32.to_le_bytes());
    info[88..92].copy_from_slice(&16u32.to_le_bytes());
    fuege(&[vec![1], info])
}

fn eos_saat_flug() -> Vec<u8> {
    let mut m = vec![16, 0, 0, 0];
    m.extend_from_slice(b"HFDTE150726\r\n\r\n\n");
    m
}

// ---------------------------------------------------------------- Nano und EW

fn nmea_zeile(t: &[u8]) -> Vec<u8> {
    let mut v = vec![b'$'];
    v.extend_from_slice(t);
    let c = t.iter().fold(0u8, |a, &b| a ^ b);
    v.extend_from_slice(format!("*{c:02X}\r\n").as_bytes());
    v
}

/// Jede Eingabezeile wird zu einem gültigen NMEA-Satz.
fn nano_aus_inhalt(d: &[u8]) -> Vec<Vec<u8>> {
    teile(d).iter().map(|t| t.split(|&c| c == b'\n').filter(|z| !z.is_empty()).flat_map(nmea_zeile).collect()).collect()
}

fn nano_liste_lauf(b: &[Vec<u8>], abbruch: bool) -> bool {
    let mut list = RecordedFlightList::default();
    let _ = nano_logger::read_flight_list(&mut Sim::new(b, abbruch), &mut list, &mut umg());
    !list.v.is_empty()
}

fn nano_flug_lauf(b: &[Vec<u8>], abbruch: bool) -> bool {
    let mut info = device_drivers::decl::RecordedFlightInfo::new();
    let name = b"A.IGC";
    info.nano_filename[..name.len()].copy_from_slice(name);
    let p = datei("nano");
    let r = nano_logger::download_flight(&mut Sim::new(b, abbruch), &info, &p, &mut umg());
    let _ = std::fs::remove_file(&p);
    matches!(r, Ok(true))
}

fn z_nano_liste_roh(d: &[u8]) -> bool {
    let b = teile(d);
    beide(|a| nano_liste_lauf(&b, a))
}
fn z_nano_liste_inhalt(d: &[u8]) -> bool {
    let b = nano_aus_inhalt(d);
    beide(|a| nano_liste_lauf(&b, a))
}
fn z_nano_flug_inhalt(d: &[u8]) -> bool {
    let b = nano_aus_inhalt(d);
    beide(|a| nano_flug_lauf(&b, a))
}
fn z_nano_decl(d: &[u8]) -> bool {
    let b = nano_aus_inhalt(d);
    beide(|a| {
        let now = basis_core::time::broken_date_time::BrokenDateTime::new(2026, 7, 15, 12, 0, 0);
        matches!(nano_declare::declare_at(&mut Sim::new(&b, a), &aufgabe(), &mut umg(), &now), Ok(true))
    })
}

fn z_ew_decl(d: &[u8]) -> bool {
    let b = teile(d);
    beide(|a| {
        let mut port = Sim::new(&b, a);
        matches!(ew::EwDevice::new(&mut port).declare(&aufgabe(), &mut umg()), Ok(true))
    })
}

#[test]
fn w32_geraeteprotokolle() {
    // Alle Ziele in einer Testfunktion: die virtuelle Uhr der Treiber ist global.
    let _uhr = uhr();
    let runden: u64 = 300;
    // Alle Ziele laufen durch, auch wenn eines Funde hat.
    let schlecht = std::cell::RefCell::new(Vec::new());
    let f = |name: &str, z: mutator::Ziel, saat: &[u8], woerter: &[&str]| {
        if std::panic::catch_unwind(|| mutator::fuzz(name, z, &[saat], woerter, runden, 0)).is_err() {
            schlecht.borrow_mut().push(name.to_string());
        }
    };
    let roh = |v: Vec<Vec<u8>>| fuege(&v);

    let vl_l = vl_saat_liste();
    f("vl_liste_roh", z_vl_liste_roh, &roh(vl_antwort(&[&vl_l])), &["LLLL", "\u{10}\u{3}", "\u{10}\u{2}"]);
    f("vl_liste_inhalt", z_vl_liste_inhalt, &vl_l, &["\u{60}", "\u{a0}", "@"]);
    f("vl_flug_inhalt", z_vl_flug_inhalt, &fuege(&[vl_saat_flug(), vec![1, 2, 3]]), &["\u{60}", "\u{a0}", "@", " "]);
    f("vl_decl_inhalt", z_vl_decl_inhalt, &[0u8; 64], &["\u{1}", "\u{2}"]);

    let fl = fuege(&[vec![0, 0], vec![0, 0], [&[0u8, 0][..], b"18CG6NG1.IGC|2026-07-15|10:00:00|01:00:00|M|AB|C"].concat(), vec![1, 0]]);
    let fl_flug = fuege(&[vec![0, 0], vec![0, 0], [&[0u8, 0, 50][..], b"HFDTE150726\x1a"].concat()]);
    f("flarm_liste_roh", z_flarm_liste_roh, &roh(flarm_aus_inhalt(&fl)), &["s", "x", "xU", "x1"]);
    f("flarm_liste_inhalt", z_flarm_liste_inhalt, &fl, &["|", ":", "-", "|||"]);
    f("flarm_flug_roh", z_flarm_flug_roh, &roh(flarm_aus_inhalt(&fl_flug)), &["s", "x", "xU"]);
    f("flarm_flug_inhalt", z_flarm_flug_inhalt, &fl_flug, &["\u{1a}"]);
    let kfg = roh(vec![nmea_zeile(b"PFLAC,A,PILOT,Max"), nmea_zeile(b"PFLAC,A,RANGE,3000"), nmea_zeile(b"PFLAC,A,BAUD,2")]);
    f("flarm_konfig", z_flarm_konfig, &kfg, &["$PFLAC,A,", "RANGE,", "*", ",", "ERROR"]);

    f("cai_liste", z_cai_liste, &cai_saat_liste(), &["cmd>", "up>", "dn>"]);
    f("cai_flug", z_cai_flug, &cai_saat_flug(), &["cmd>", "up>"]);
    f("cai_konfig", z_cai_konfig, &cai_saat_konfig(), &["cmd>", "up>", "dn>"]);

    f("imi_liste_roh", z_imi_liste_roh, &roh(imi_aus_inhalt(&imi_saat_liste())), &["EX"]);
    f("imi_liste_inhalt", z_imi_liste_inhalt, &imi_saat_liste(), &["@", "\u{0}\u{0}"]);
    f("imi_flug_inhalt", z_imi_flug_inhalt, &imi_saat_flug(), &["0", "\u{0}\u{0}"]);
    f("imi_decl_inhalt", z_imi_decl_inhalt, &[0u8, 0, 0, 0, 0, 0], &["\u{1}", "\u{2}"]);

    f("eos_liste_roh", z_eos_liste_roh, &roh(eos_aus_inhalt(&eos_saat_liste())), &["\u{6}"]);
    f("eos_liste_inhalt", z_eos_liste_inhalt, &eos_saat_liste(), &["\u{0}\u{0}"]);
    f("eos_flug_inhalt", z_eos_flug_inhalt, &eos_saat_flug(), &["\u{0}\u{0}"]);
    f("eos_decl", z_eos_decl, &roh((0..24).map(|i| if i % 2 == 0 { Vec::new() } else { vec![6] }).collect()), &["\u{6}"]);

    let nl = roh(vec![b"PLXVC,LOGBOOKSIZE,A,1".to_vec(), b"PLXVC,LOGBOOK,A,1,A.IGC,15.07.2026,10:00:00,11:00:00".to_vec()]);
    f("nano_liste_roh", z_nano_liste_roh, &roh(nano_aus_inhalt(&nl)), &["$PLXVC,LOGBOOK", ",", "*"]);
    f("nano_liste_inhalt", z_nano_liste_inhalt, &nl, &["PLXVC,LOGBOOK,A,", ",", "999999999999"]);
    f("nano_flug_inhalt", z_nano_flug_inhalt, &roh(vec![b"PLXVC,FLIGHT,A,A.IGC,1,2,AXXX".to_vec(), b"PLXVC,FLIGHT,A,A.IGC,2,2,HFDTE".to_vec()]), &[",", "4294967295"]);
    let nd: String = (1..=12).map(|i| format!("PLXVC,DECL,C,{i}\n")).collect();
    f("nano_decl", z_nano_decl, nd.as_bytes(), &["PLXVC,DECL,", "C", ","]);

    let ew_saat = roh(vec![b"IO Mode.\r".to_vec(), b"OK\rOK\rOK\rOK\rOK\rOK\rOK\rOK\rOK\rOK\r".to_vec()]);
    f("ew_decl", z_ew_decl, &ew_saat, &["IO Mode.\r", "OK\r"]);
    assert!(schlecht.borrow().is_empty(), "Funde in {:?}", schlecht.borrow());
}

// ---------------------------------------------------------------- Funde

static UHR: std::sync::Mutex<()> = std::sync::Mutex::new(());

fn uhr() -> std::sync::MutexGuard<'static, ()> {
    UHR.lock().unwrap_or_else(|e| e.into_inner())
}

/// Umgebung ohne Abbruch: lange Übertragungen brauchen mehr als 20000 Abfragen.
struct Geduldig;

impl Env for Geduldig {
    fn is_cancelled(&self) -> bool {
        false
    }
    fn sleep(&mut self, _: i64) {}
    fn set_progress_range(&mut self, _: u32) {}
    fn set_progress_position(&mut self, _: u32) {}
    fn set_error_message(&mut self, _: &[u8]) {}
}

/// Zeitwert 0xFFFFFF und Monat 99 im Datumsdatensatz; Sollwerte aus dem C++-Treiber (Release, `vldir`).
#[test]
fn fund_vl_datumsdatensatz_mit_wilden_werten() {
    let mut v = vl_saat_liste();
    v[3..9].copy_from_slice(&[0xFF, 0xFF, 0xFF, 0x26, 0x99, 0x15]);
    let mut f = Vec::new();
    assert!(vl_vlconv::conv_dir(&mut f, &v, v.len()));
    let t = f[0].firsttime;
    assert_eq!((t.date.year, t.date.month, t.date.day, t.date.day_of_week), (2034, 3, 17, 5));
    assert_eq!((t.time.hour, t.time.minute, t.time.second), (4, 20, 15));
}

#[test]
fn fund_vl_mehrere_pilotfelder() {
    let mut v = vl_saat_flug();
    let ende = v.len() - 8;
    let mut feld = vec![0x20, 43, 0x02];
    feld.extend_from_slice(&[b'Q'; 40]);
    for _ in 0..3 {
        v.splice(ende..ende, feld.clone());
    }
    let n = v.len();
    v.resize(n + 64, 0xff);
    let mut out = Vec::new();
    assert!(vl_vlconv::convert_gcs(&mut out, &v, n, true) > 0);
    let zeile = out.split(|&c| c == b'\n').find(|z| z.starts_with(b"HFPLT")).unwrap();
    assert_eq!(zeile.iter().filter(|&&c| c == b'P' || c == b'Q').count(), 79 + 2, "{}", String::from_utf8_lossy(zeile));
}

fn vl_flug_geduldig(daten: &[u8]) -> PResult<bool> {
    let mut b = vl_antwort(&[daten]);
    b.push(Vec::new());
    b.push(vl_bulk(&[1, 2, 3, 4]));
    let mut info = device_drivers::decl::RecordedFlightInfo::new();
    info.volkslogger = 0;
    let mut out = Vec::new();
    vl_logger::download_flight(&mut Sim::new(&b, false), 9600, &info, true, &mut out, &mut Geduldig)
}

#[test]
fn fund_vl_flug_groesser_als_der_puffer() {
    let _uhr = uhr();
    assert!(matches!(vl_flug_geduldig(&vec![0x40; 90_000]), Ok(false)));
}

#[test]
fn fund_vl_aufgabenfeld_am_pufferende() {
    let _uhr = uhr();
    let mut d = vec![0x40; 81920 - 4];
    d.extend_from_slice(&[0x20, 4, 0x34, 0]);
    assert!(vl_flug_geduldig(&d).is_ok());
}

#[test]
fn fund_vl_liste_groesser_als_der_puffer() {
    let _uhr = uhr();
    let b = vl_antwort(&[&vec![0x40; 90_000]]);
    let mut list = RecordedFlightList::default();
    let r = vl_logger::read_flight_list(&mut Sim::new(&b, false), &mut list, &mut Geduldig);
    assert!(r.is_ok() && list.v.is_empty());
}
