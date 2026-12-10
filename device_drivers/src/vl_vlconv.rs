// SPDX-License-Identifier: GPL-2.0-or-later
// Übersetzt aus OpenSoar/XCSoar (Copyright The XCSoar Project)

//! Device/Driver/Volkslogger/vlconv.cpp: Speicherauszug -> IGC-Zeilen, Flugliste.
//! `bin` darf hinter `length` Auffüllbytes tragen (das Original liest an einigen
//! Stellen bis zu 13 Byte über die Prüfgrenze hinaus).

use crate::vl_vlapihlp::{igc_filter, pressure2altitude, wordtoserno};
use basis_core::time::{BrokenDate, BrokenDateTime, BrokenTime};
use std::io::Write;

pub const FLDPLT1: u8 = 0x01;
pub const FLDPLT2: u8 = 0x02;
pub const FLDPLT3: u8 = 0x03;
pub const FLDPLT4: u8 = 0x04;
pub const FLDGTY: u8 = 0x05;
pub const FLDGID: u8 = 0x06;
pub const FLDCID: u8 = 0x07;
pub const FLDCCL: u8 = 0x08;
pub const FLDTZN: u8 = 0x09;
pub const FLDNTP: u8 = 0x10;
pub const FLDFDT: u8 = 0x11;
pub const FLDTID: u8 = 0x12;
pub const FLDTKF: u8 = 0x20;
pub const FLDSTA: u8 = 0x21;
pub const FLDFIN: u8 = 0x22;
pub const FLDLDG: u8 = 0x23;
pub const FLDTP1: u8 = 0x31;
pub const FLDTP12: u8 = 0x3c;
pub const FLDHDR: u8 = 0x50;
pub const FLDEPEV: u8 = 0x60;
pub const FLDETKF: u8 = 0x61;

const MFR_ID: &[u8] = b"GCS";

const RECTYP_MSK: u8 = 0xE0;
const RECTYP_VRT: u8 = 0x00;
const RECTYP_VRB: u8 = 0x20;
const RECTYP_SEP: u8 = 0x40;
const RECTYP_END: u8 = 0x60;
const RECTYP_POS: u8 = 0x80;
const RECTYP_TND: u8 = 0xA0;
const RECTYP_POC: u8 = 0xE0;

const MAX_BFV: i32 = 1;
const POS_DS_SIZE: [[usize; 2]; 2] = [[11, 0], [12, 9]];

const IGCFILE_VERSION: i32 = 424;

type Out = Vec<u8>;

#[derive(Clone, Copy, Default)]
struct Koord {
    lat: i64,
    lon: i64,
}

impl Koord {
    fn print(&self, aus: &mut Out) {
        let lat_sgn = if self.lat >= 0 { 'N' } else { 'S' };
        let lon_sgn = if self.lon >= 0 { 'E' } else { 'W' };
        let mut t = self.lat.abs();
        if t >= 5_400_000 {
            t = 5_400_000;
        }
        let lat_deg = (t / 60000) as i32;
        let lat_tm = t % 60000;
        let mut t = self.lon.abs();
        if t >= 10_800_000 {
            t = 10_800_000;
        }
        let lon_deg = (t / 60000) as i32;
        let lon_tm = t % 60000;
        let _ = write!(
            aus,
            "{:02}{:05}{}{:03}{:05}{}",
            lat_deg, lat_tm, lat_sgn, lon_deg, lon_tm, lon_sgn
        );
    }
}

#[derive(Clone)]
struct C2 {
    name: Vec<u8>,
    typ: i32,
    koord: Koord,
}

impl C2 {
    fn new() -> Self {
        Self { name: b"      ".to_vec(), typ: 0, koord: Koord::default() }
    }

    fn packed2unpacked(&mut self, packed: &[u8]) {
        let mut name: Vec<u8> = packed[..6].to_vec();
        if let Some(n) = name.iter().position(|&c| c == 0) {
            name.truncate(n);
        }
        self.name = name;
        self.typ = (packed[6] & 0x7F) as i32;
        let lat = 65536i64 * (packed[7] & 0x7F) as i64 + 256 * packed[8] as i64 + packed[9] as i64;
        self.koord.lat = if packed[7] & 0x80 != 0 { -lat } else { lat };
        let lon = 65536i64 * packed[10] as i64 + 256 * packed[11] as i64 + packed[12] as i64;
        self.koord.lon = if packed[6] & 0x80 != 0 { -lon } else { lon };
    }

    fn print(&mut self, version: i32, aus: &mut Out, descr: &[u8]) {
        aus.push(b'C');
        self.koord.print(aus);
        igc_filter(&mut self.name);
        if version < 413 {
            aus.extend_from_slice(descr);
            aus.push(b':');
            aus.extend_from_slice(&self.name);
            aus.push(b'\n');
        } else {
            aus.extend_from_slice(&self.name);
            aus.push(b'\n');
        }
    }
}

struct CRecord {
    ntp: u32,
    tid: u32,
    tdecl: BrokenDateTime,
    hasdeclaration: bool,
    fdt: [u8; 3],
    tkf: C2,
    sta: C2,
    fin: C2,
    ldg: C2,
    tp: Vec<C2>,
    zz_min: i32,
}

impl CRecord {
    fn new() -> Self {
        Self {
            ntp: 0,
            tid: 0,
            tdecl: BrokenDateTime::invalid(),
            hasdeclaration: false,
            fdt: [0; 3],
            tkf: C2::new(),
            sta: C2::new(),
            fin: C2::new(),
            ldg: C2::new(),
            tp: (0..12).map(|_| C2::new()).collect(),
            zz_min: 0,
        }
    }

    fn print(&mut self, version: i32, aus: &mut Out) {
        if !self.hasdeclaration {
            return;
        }
        if self.tid > 9999 {
            self.tid = 9999;
        }
        if self.ntp > 12 {
            self.ntp = 12;
        }
        let d = &self.tdecl;
        let s_tdecl = format!(
            "{:02}{:02}{:02}{:02}{:02}{:02}",
            d.date.day,
            d.date.month,
            d.date.year as u32 % 100,
            d.time.hour,
            d.time.minute,
            d.time.second
        );
        if (self.fdt[0] | self.fdt[1] | self.fdt[2]) == 0 {
            let t_fdt = self.tdecl.add_seconds(self.zz_min as i64 * 60);
            self.fdt[0] = t_fdt.date.day;
            self.fdt[1] = t_fdt.date.month;
            self.fdt[2] = (t_fdt.date.year as u32 % 100) as u8;
        }
        if version >= 422 {
            self.fdt = [0; 3];
        }
        if self.fdt[0] > 31 {
            self.fdt[0] = 31;
        }
        if self.fdt[1] > 12 {
            self.fdt[1] = 12;
        }
        if self.fdt[2] > 99 {
            self.fdt[2] = 99;
        }
        let _ = writeln!(
            aus,
            "C{}{:02}{:02}{:02}{:04}{:02}",
            s_tdecl, self.fdt[0], self.fdt[1], self.fdt[2], self.tid, self.ntp
        );
        self.tkf.print(version, aus, b"Takeoff");
        self.sta.print(version, aus, b"Start  ");
        for i in 0..self.ntp as usize {
            let is = format!("TP{:02}   ", i + 1);
            self.tp[i].print(version, aus, is.as_bytes());
        }
        self.fin.print(version, aus, b"Finish ");
        self.ldg.print(version, aus, b"Landing");
    }
}

#[derive(Default)]
struct IgcHeader {
    a: Vec<u8>,
    dte: Vec<u8>,
    fxa: Vec<u8>,
    plt: Vec<u8>,
    gty: Vec<u8>,
    gid: Vec<u8>,
    rfw: Vec<u8>,
    rhw: Vec<u8>,
    fty: Vec<u8>,
    dtm: Vec<u8>,
    cid: Vec<u8>,
    ccl: Vec<u8>,
    tzn: Vec<u8>,
}

fn put(out: &mut Out, parts: &[&[u8]]) {
    for p in parts {
        out.extend_from_slice(p);
    }
}

impl IgcHeader {
    #[allow(clippy::manual_range_contains)] // bitgleich zu C++: NaN-Verhalten von x<a||x>b
    fn output(&mut self, o: &mut Out, version: i32, oo_fillin: bool) {
        igc_filter(&mut self.plt);
        igc_filter(&mut self.gty);
        igc_filter(&mut self.gid);
        igc_filter(&mut self.ccl);
        igc_filter(&mut self.cid);
        igc_filter(&mut self.a);
        if version < 413 || version >= 416 {
            put(o, &[b"A", MFR_ID, &self.a, b"\n"]);
        } else {
            let _ = write!(o, "A");
            o.extend_from_slice(MFR_ID);
            o.extend_from_slice(&self.a);
            let _ = writeln!(
                o,
                "  :{}.{:02} created by DATA-GCS version:{}.{:02}",
                version / 100,
                version % 100,
                version / 100,
                version % 100
            );
        }
        igc_filter(&mut self.dte);
        put(o, &[b"HFDTE", &self.dte, b"\n"]);
        igc_filter(&mut self.fxa);
        put(o, &[b"HFFXA", &self.fxa, b"\n"]);
        if !self.plt.is_empty() {
            put(o, &[b"HFPLTPILOT:", &self.plt, b"\n"]);
        } else if oo_fillin {
            put(o, &[b"HOPLTPILOT:\n"]);
        }
        if !self.gty.is_empty() {
            put(o, &[b"HFGTYGLIDERTYPE:", &self.gty, b"\n"]);
        } else if oo_fillin {
            put(o, &[b"HOGTYGLIDERTYPE:\n"]);
        }
        if !self.gid.is_empty() {
            put(o, &[b"HFGIDGLIDERID:", &self.gid, b"\n"]);
        } else if oo_fillin {
            put(o, &[b"HOGIDGLIDERID:\n"]);
        }
        put(o, &[b"HFDTM", &self.dtm, b"GPSDATUM:WGS84\n"]);
        put(o, &[b"HFRFWFIRMWAREVERSION:", &self.rfw, b"\n"]);
        put(o, &[b"HFRHWHARDWAREVERSION:", &self.rhw, b"\n"]);
        if version >= 421 && !self.fty.is_empty() {
            put(o, &[b"HFFTYFR TYPE:", &self.fty, b"\n"]);
        }
        if !self.cid.is_empty() {
            put(o, &[b"HFCIDCOMPETITIONID:", &self.cid, b"\n"]);
        }
        if !self.ccl.is_empty() {
            put(o, &[b"HFCCLCOMPETITIONCLASS:", &self.ccl, b"\n"]);
        }
        if !self.tzn.is_empty() {
            put(o, &[b"HFTZNTIMEZONE:", &self.tzn, b"\n"]);
        }
        // strcmp(RHW, "3.3") < 0 (Bytes unsigned verglichen wie in C)
        let rhw_lt = self.rhw.as_slice() < b"3.3".as_slice();
        if (version < 413 || version >= 416) && rhw_lt {
            put(o, &[b"I013638FXA\n"]);
        } else {
            put(o, &[b"I023638FXA3941ENL\n"]);
        }
        if version >= 416 && oo_fillin {
            let _ = writeln!(o, "LCONV-VER:{}.{:02}", version / 100, version % 100);
        }
    }
}

fn hdop2fxa(hdop: u8) -> u32 {
    ((hdop as f32) as f64 * 100.01 / 3.0) as u32
}

fn enlflt(enl: i32) -> i32 {
    if enl < 500 {
        enl / 2
    } else if enl < 750 {
        250 + 2 * (enl - 500)
    } else {
        (750.0 + (enl - 750) as f64 * 1.5) as i32
    }
}

fn enllim(enl: i32) -> i32 {
    if enl > 999 { 999 } else { enl }
}

/// C-String aus festem Feld: bis zum ersten NUL.
fn cut_nul(mut v: Vec<u8>) -> Vec<u8> {
    if let Some(n) = v.iter().position(|&c| c == 0) {
        v.truncate(n);
    }
    v
}

fn field(bin: &[u8], p2: usize, size: usize) -> Vec<u8> {
    let mut v = bin[p2 + 1..p2 + 1 + size].to_vec();
    v[size - 1] = 0;
    cut_nul(v)
}

fn bcd_date(bin: &[u8], p: usize, t: i64) -> BrokenDateTime {
    // w32: Der Zeitwert kommt ungeprüft aus dem Gerät (24 Bit). FromSinceMidnight rechnet im Original-Release (assert aus)
    // ohne Modulo, die Stunde wird auf 8 Bit gekürzt; `BrokenTime::from_since_midnight` bräche hier ab.
    let s = t as u32;
    let mut dt = BrokenDateTime::from_date_time(BrokenDate::invalid(), BrokenTime::new(s / 3600, s % 3600 / 60, s % 60));
    dt.date.day = (10 * (bin[p + 7] >> 4) as u32 + (bin[p + 7] & 0x0f) as u32) as u8;
    dt.date.month = (10 * (bin[p + 6] >> 4) as u32 + (bin[p + 6] & 0x0f) as u32) as u8;
    dt.date.year = (10 * (bin[p + 5] >> 4) as u32 + (bin[p + 5] & 0x0f) as u32 + 1900) as u16;
    dt
}

/// `convert_gcs`: liefert die Länge der Binärdaten bis zur Signatur oder 0 bei Fehler.
// Anfangswerte und "+=" der ersten Durchlaufs stehen wie im Original (C++ initialisiert alle Variablen); sie werden teils überschrieben, bevor sie gelesen werden.
#[allow(unused_assignments)]
pub fn convert_gcs(out: &mut Out, bin: &[u8], length: usize, oo_fillin: bool) -> usize {
    let end = length;
    let mut igcheader = IgcHeader::default();
    let mut task = CRecord::new();
    let mut igc_lat: i64 = 0;
    let mut igc_lon: i64 = 0;
    let mut igc_valid: u8 = 0;
    let mut l: usize = 0;
    let mut ende = false;
    let mut time_relative: i64 = 0;
    let mut decl_time: i64 = -1;
    let mut firsttime = BrokenDateTime::invalid();
    let mut bfv: i32 = 0;
    let mut tzn: i32 = 4000;
    let mut ftz: f32 = 0.0;
    let mut tzset = false;

    let mut p: usize = 0;
    loop {
        if p >= end {
            return 0;
        }
        let haupttyp = bin[p] & RECTYP_MSK;
        match haupttyp {
            RECTYP_TND => {
                if p + 8 > end {
                    return 0;
                }
                time_relative += bin[p + 1] as i64;
                let temptime = 65536i64 * bin[p + 2] as i64 + 256 * bin[p + 3] as i64 + bin[p + 4] as i64;
                firsttime = bcd_date(bin, p, temptime);
                if IGCFILE_VERSION >= 424 && firsttime.date.year < 1980 {
                    firsttime.date.year += 100;
                }
                firsttime = firsttime.sub_seconds(time_relative);
                l = 8;
            }
            RECTYP_POS | RECTYP_POC => {
                if p + 2 >= end {
                    return 0;
                }
                if bin[p + 2] & 0x80 != 0 {
                    ende = true;
                    l = 0;
                } else {
                    if p + 8 > end {
                        return 0;
                    }
                    time_relative += bin[p + 2] as i64;
                    igc_valid = if ((bin[p] & 0x10) >> 4) != 0 { b'A' } else { b'V' };
                    if haupttyp == RECTYP_POS {
                        l = POS_DS_SIZE[bfv as usize][0];
                        igc_lon = ((bin[p + 6] as i64) << 16) | ((bin[p + 7] as i64) << 8) | bin[p + 8] as i64;
                        if bin[p + 9] & 0x80 != 0 {
                            igc_lon = -igc_lon;
                        }
                    } else {
                        l = POS_DS_SIZE[bfv as usize][1];
                        let mut delta_lon = (((bin[p + 3] as i64) & 0x78) << 5) | bin[p + 5] as i64;
                        if bin[p + 6] & 0x80 != 0 {
                            delta_lon = -delta_lon;
                        }
                        igc_lon += delta_lon;
                    }
                    if !tzset {
                        ftz = igc_lon as f32;
                        if igc_valid == b'A' {
                            tzset = true;
                        }
                    }
                }
            }
            RECTYP_SEP => {
                time_relative = 0;
                bfv = (bin[p] & !RECTYP_MSK) as i32;
                if bfv > MAX_BFV {
                    return 0;
                }
                l = 1;
            }
            0xC0 => {
                l = 1;
            }
            RECTYP_END => {
                l = 41;
                ende = true;
            }
            _ => {
                // RECTYP_VRB / RECTYP_VRT
                if p + 2 >= end {
                    return 0;
                }
                l = bin[p + 1] as usize;
                let p2 = if haupttyp == RECTYP_VRB {
                    p + 2
                } else {
                    time_relative += bin[p + 2] as i64;
                    p + 3
                };
                if p2 >= end {
                    return 0;
                }
                let untertyp = bin[p2];
                match untertyp {
                    FLDNTP => {
                        if p2 + 1 >= end {
                            return 0;
                        }
                        task.ntp = bin[p2 + 1] as u32;
                        decl_time = time_relative;
                    }
                    FLDTID => {
                        if p2 + 2 >= end {
                            return 0;
                        }
                        task.tid = 256 * bin[p2 + 1] as u32 + bin[p2 + 2] as u32;
                        if IGCFILE_VERSION >= 422 {
                            decl_time = time_relative;
                        }
                    }
                    FLDFDT => {
                        if p2 + 1 + 3 > end {
                            return 0;
                        }
                        task.fdt.copy_from_slice(&bin[p2 + 1..p2 + 4]);
                    }
                    FLDTZN => {
                        if p2 + 1 >= end {
                            return 0;
                        }
                        tzn = if bin[p2 + 1] < 128 {
                            15 * bin[p2 + 1] as i32
                        } else {
                            15 * (bin[p2 + 1] as i32 - 256)
                        };
                    }
                    FLDTKF | FLDSTA | FLDFIN | FLDLDG | FLDTP1..=FLDTP12 => {
                        // FLDTP4 hat im Original keine Längenprüfung
                        if untertyp != 0x34 && p2 + 1 + 12 > end {
                            return 0;
                        }
                        let target = match untertyp {
                            FLDTKF => &mut task.tkf,
                            FLDSTA => &mut task.sta,
                            FLDFIN => &mut task.fin,
                            FLDLDG => &mut task.ldg,
                            t => &mut task.tp[(t - FLDTP1) as usize],
                        };
                        target.packed2unpacked(&bin[p2 + 1..p2 + 14]);
                    }
                    FLDPLT1..=FLDPLT4 => {
                        if p2 + 1 + 40 > end {
                            return 0;
                        }
                        let pilot = field(bin, p2, 40);
                        igcheader.plt.extend_from_slice(&pilot);
                        if IGCFILE_VERSION < 413 {
                            igcheader.plt.push(b' ');
                        }
                        // Abweichung vom Original (w32): strcat in PLT[80] ohne Längenprüfung, mehrere Pilotfelder
                        // überschreiben dort die Nachbarfelder (undefiniert). Hier wird auf 79 Zeichen gekürzt.
                        igcheader.plt.truncate(79);
                    }
                    FLDGTY => {
                        if p2 + 1 + 50 > end {
                            return 0;
                        }
                        igcheader.gty = field(bin, p2, 50);
                    }
                    FLDGID => {
                        if p2 + 1 + 50 > end {
                            return 0;
                        }
                        igcheader.gid = field(bin, p2, 50);
                    }
                    FLDCCL => {
                        if p2 + 1 + 50 > end {
                            return 0;
                        }
                        igcheader.ccl = field(bin, p2, 50);
                    }
                    FLDCID => {
                        if p2 + 1 + 50 > end {
                            return 0;
                        }
                        igcheader.cid = field(bin, p2, 50);
                    }
                    FLDHDR => {
                        if p2 + 7 >= end {
                            return 0;
                        }
                        igcheader.a = wordtoserno(256 * bin[p2 + 1] as u32 + bin[p2 + 2] as u32);
                        igcheader.dtm = format!("{:03}", bin[p2 + 3]).into_bytes();
                        igcheader.rhw = format!("{:X}.{:X}", bin[p2 + 4] >> 4, bin[p2 + 4] & 0xf).into_bytes();
                        igcheader.rfw = format!("{:X}.{:X}", bin[p2 + 5] >> 4, bin[p2 + 5] & 0xf).into_bytes();
                        igcheader.fxa = format!("{:03}", bin[p2 + 7]).into_bytes();
                        if IGCFILE_VERSION >= 421 {
                            igcheader.fty = b"GARRECHT INGENIEURGESELLSCHAFT,VOLKSLOGGER 1.0".to_vec();
                        }
                    }
                    _ => {}
                }
            }
        }
        if l == 0 && !ende {
            return 0;
        }
        p += l;
        if ende {
            break;
        }
    }
    let pl = p;

    ftz += 450000_f32;
    ftz /= 900000_f32;
    task.zz_min = (60.0 * (ftz as f64).floor()) as i32;
    if (420..422).contains(&IGCFILE_VERSION) && tzn == 4000 {
        tzn = task.zz_min;
    }
    if tzn != 4000 {
        let tzh = tzn.abs() / 60;
        let tzm = tzn.abs() % 60;
        igcheader.tzn =
            format!("UTC{}{:02}:{:02}", if tzn < 0 { '-' } else { '+' }, tzh, tzm).into_bytes();
    }
    igcheader.dte = format!(
        "{:02}{:02}{:02}",
        firsttime.date.day,
        firsttime.date.month,
        firsttime.date.year as u32 % 100
    )
    .into_bytes();
    igcheader.output(out, IGCFILE_VERSION, oo_fillin);

    if (IGCFILE_VERSION >= 414 || task.sta.koord.lat != 0 || task.sta.koord.lon != 0)
        && decl_time >= 0 {
            task.hasdeclaration = true;
            task.tdecl = firsttime.add_seconds(decl_time);
            task.print(IGCFILE_VERSION, out);
        }

    igc_lat = 0;
    igc_lon = 0;
    let mut realtime = firsttime;
    ende = false;
    p = 0;
    loop {
        let haupttyp = bin[p] & RECTYP_MSK;
        match haupttyp {
            RECTYP_SEP => {
                l = 1;
                if bfv > MAX_BFV {
                    ende = true;
                    l = 0;
                }
            }
            0xC0 => {
                l = 1;
            }
            RECTYP_POS | RECTYP_POC => {
                if bin[p + 2] & 0x80 != 0 {
                    ende = true;
                    l = 0;
                } else {
                    time_relative += bin[p + 2] as i64;
                    realtime = realtime.add_seconds(bin[p + 2] as i64);
                    igc_valid = if ((bin[p] & 0x10) >> 4) != 0 { b'A' } else { b'V' };
                    let press = (((bin[p] & 0x0f) as u32) << 8) | bin[p + 1] as u32;
                    let gpalt: u32;
                    let fxa: u32;
                    let mut enl: i32;
                    if haupttyp == RECTYP_POS {
                        l = POS_DS_SIZE[bfv as usize][0];
                        igc_lat = (((bin[p + 3] as i64) & 0x7f) << 16)
                            | ((bin[p + 4] as i64) << 8)
                            | bin[p + 5] as i64;
                        if bin[p + 3] & 0x80 != 0 {
                            igc_lat = -igc_lat;
                        }
                        igc_lon = ((bin[p + 6] as i64) << 16) | ((bin[p + 7] as i64) << 8) | bin[p + 8] as i64;
                        if bin[p + 9] & 0x80 != 0 {
                            igc_lon = -igc_lon;
                        }
                        gpalt = (((bin[p + 9] & 0x70) as u32) << 4) | bin[p + 10] as u32;
                        fxa = hdop2fxa(bin[p + 9] & 0x0f);
                        enl = 4 * bin[p + 11] as i32;
                    } else {
                        l = POS_DS_SIZE[bfv as usize][1];
                        let mut delta_lat = (((bin[p + 3] as i64) & 0x07) << 8) | bin[p + 4] as i64;
                        if bin[p + 3] & 0x80 != 0 {
                            delta_lat = -delta_lat;
                        }
                        let mut delta_lon = (((bin[p + 3] as i64) & 0x78) << 5) | bin[p + 5] as i64;
                        if bin[p + 6] & 0x80 != 0 {
                            delta_lon = -delta_lon;
                        }
                        igc_lat += delta_lat;
                        igc_lon += delta_lon;
                        gpalt = (((bin[p + 6] & 0x70) as u32) << 4) | bin[p + 7] as u32;
                        fxa = hdop2fxa(bin[p + 6] & 0x0f);
                        enl = 4 * bin[p + 8] as i32;
                    }
                    let latdeg = (igc_lat.abs() / 60000) as u32;
                    let latmin = (igc_lat.abs() % 60000) as u32;
                    let londeg = (igc_lon.abs() / 60000) as u32;
                    let lonmin = (igc_lon.abs() % 60000) as u32;
                    let mut gps_alt: i64 = 10 * gpalt as i64 - 1000;
                    if IGCFILE_VERSION >= 423 {
                        enl = enlflt(enl);
                    }
                    enl = enllim(enl);
                    if (413..420).contains(&IGCFILE_VERSION) && igc_valid == b'V' {
                        gps_alt = 0;
                    }
                    let pressure_alt = pressure2altitude(press);
                    let _ = write!(
                        out,
                        "B{:02}{:02}{:02}{:02}{:05}{}{:03}{:05}{}{}{:05}{:05}{:03}",
                        realtime.time.hour,
                        realtime.time.minute,
                        realtime.time.second,
                        latdeg,
                        latmin,
                        if igc_lat < 0 { 'S' } else { 'N' },
                        londeg,
                        lonmin,
                        if igc_lon < 0 { 'W' } else { 'E' },
                        igc_valid as char,
                        pressure_alt,
                        gps_alt,
                        fxa
                    );
                    if (413..416).contains(&IGCFILE_VERSION) {
                        out.extend_from_slice(b"999");
                    }
                    if igcheader.rhw.as_slice() >= b"3.3".as_slice() {
                        let _ = write!(out, "{:03}", enl);
                    }
                    out.push(b'\n');
                }
            }
            RECTYP_VRB | RECTYP_VRT => {
                l = bin[p + 1] as usize;
                let p2 = if haupttyp == RECTYP_VRB {
                    p + 2
                } else {
                    realtime = realtime.add_seconds(bin[p + 2] as i64);
                    p + 3
                };
                let (h, m, s) = (realtime.time.hour, realtime.time.minute, realtime.time.second);
                match bin[p2] {
                    FLDEPEV => {
                        let _ = writeln!(out, "E{:02}{:02}{:02}PEVEVENTBUTTON PRESSED", h, m, s);
                    }
                    FLDETKF => {
                        let _ = writeln!(out, "LGCSTKF{:02}{:02}{:02}TAKEOFF DETECTED", h, m, s);
                    }
                    _ => {}
                }
            }
            RECTYP_TND => {
                realtime = realtime.add_seconds(bin[p + 1] as i64);
                l = 8;
            }
            _ => {
                ende = true;
                l = 0;
            }
        }
        if l == 0 && !ende {
            break;
        }
        p += l;
        if ende {
            break;
        }
    }
    let _ = (igc_lat, igc_lon);
    pl
}

/// Eintrag der Flugliste (`DIRENTRY`).
#[derive(Clone)]
pub struct DirEntry {
    pub serno: u32,
    pub firsttime: BrokenDateTime,
    pub lasttime: BrokenDateTime,
    pub recordingtime: i64,
    pub takeoff: i32,
    pub pilot: Vec<u8>,
    pub competitionid: Vec<u8>,
    pub gliderid: Vec<u8>,
}

/// `conv_dir`: liefert false bei Fehler; `flights` wird gefüllt.
pub fn conv_dir(flights: &mut Vec<DirEntry>, bin: &[u8], length: usize) -> bool {
    let end = length;
    // Original: assert(flights.empty()) - im Release (NDEBUG) ohne Wirkung; vorhandene Eintraege bleiben, es wird angehaengt.
    let zero = BrokenDateTime::from_parts(0, 0, 0, 0, 0, 0, 0);
    let mut de = DirEntry {
        serno: 0,
        firsttime: zero,
        lasttime: zero,
        recordingtime: 0,
        takeoff: 0,
        pilot: Vec::new(),
        competitionid: Vec::new(),
        gliderid: Vec::new(),
    };
    let mut bfv: i32 = 0;
    let mut pilot: [Vec<u8>; 4] = [Vec::new(), Vec::new(), Vec::new(), Vec::new()];
    let mut datetime1 = BrokenDateTime::invalid();
    let mut p = 0usize;
    while p < end {
        let haupttyp = bin[p] & RECTYP_MSK;
        let l: usize;
        match haupttyp {
            RECTYP_SEP => {
                de.serno = 0;
                de.pilot.clear();
                for pl in pilot.iter_mut() {
                    pl.clear();
                }
                de.takeoff = 0;
                bfv = (bin[p] & !RECTYP_MSK) as i32;
                if bfv > MAX_BFV {
                    return false;
                }
                l = 1;
            }
            RECTYP_VRT | RECTYP_VRB => {
                if p + 1 >= end {
                    return false;
                }
                l = bin[p + 1] as usize;
                let p2 = if haupttyp == RECTYP_VRB { p + 2 } else { p + 3 };
                if p2 >= end {
                    return false;
                }
                match bin[p2] {
                    FLDCID => {
                        if p2 + 1 + 4 > end {
                            return false;
                        }
                        de.competitionid = field(bin, p2, 4);
                    }
                    FLDGID => {
                        if p2 + 1 + 8 > end {
                            return false;
                        }
                        de.gliderid = field(bin, p2, 8);
                    }
                    t @ FLDPLT1..=FLDPLT4 => {
                        if p2 + 1 + 17 > end {
                            return false;
                        }
                        pilot[(t - FLDPLT1) as usize] = field(bin, p2, 17);
                    }
                    FLDHDR => {
                        if p2 + 2 >= end {
                            return false;
                        }
                        de.serno = 256 * bin[p2 + 1] as u32 + bin[p2 + 2] as u32;
                    }
                    FLDETKF => {
                        de.takeoff = 1;
                    }
                    _ => {}
                }
            }
            0xC0 => {
                l = 1;
            }
            RECTYP_POS => {
                l = POS_DS_SIZE[bfv as usize][0];
            }
            RECTYP_POC => {
                if p + 2 >= end {
                    return false;
                }
                if bin[p + 2] & 0x80 != 0 {
                    return true;
                }
                l = POS_DS_SIZE[bfv as usize][1];
            }
            RECTYP_TND => {
                if p + 7 >= end {
                    return false;
                }
                let temptime = 65536i64 * bin[p + 2] as i64 + 256 * bin[p + 3] as i64 + bin[p + 4] as i64;
                datetime1 = bcd_date(bin, p, temptime);
                if datetime1.date.year < 1980 {
                    datetime1.date.year += 100;
                }
                l = 8;
            }
            RECTYP_END => {
                if p + 6 >= end {
                    return false;
                }
                let temptime = 65536i64 * bin[p + 4] as i64 + 256 * bin[p + 5] as i64 + bin[p + 6] as i64;
                de.firsttime = datetime1.sub_seconds(temptime);
                de.recordingtime = 65536i64 * bin[p + 1] as i64 + 256 * bin[p + 2] as i64 + bin[p + 3] as i64;
                de.lasttime = de.firsttime.add_seconds(temptime);
                for pl in pilot.iter() {
                    de.pilot.extend_from_slice(pl);
                }
                flights.push(de.clone());
                l = 7;
            }
            _ => {
                return false;
            }
        }
        if l == 0 {
            return false;
        }
        p += l;
    }
    true
}

#[cfg(test)]
mod w16_tests {
    use super::*;

    #[test]
    fn conv_dir_mit_vorbelegtem_vektor_panikt_nicht() {
        // Original: assert(flights.empty()) nur im Debug; im Release bleiben vorhandene Eintraege stehen.
        let zero = BrokenDateTime::from_parts(0, 0, 0, 0, 0, 0, 0);
        let eintrag = DirEntry {
            serno: 7,
            firsttime: zero,
            lasttime: zero,
            recordingtime: 0,
            takeoff: 0,
            pilot: Vec::new(),
            competitionid: Vec::new(),
            gliderid: Vec::new(),
        };
        let mut flights = vec![eintrag];
        let _ = conv_dir(&mut flights, &[], 0);
        assert_eq!(flights[0].serno, 7);
    }
}
