// SPDX-License-Identifier: GPL-2.0-or-later
// Übersetzt aus OpenSoar/XCSoar (Copyright The XCSoar Project)

//! Device/Driver/IMI/Protocol/IGC.hpp/.cpp
//! Die datei-statischen Variablen des Originals (siu, fixBLastFull, fixB1, fixB2) liegen in `IgcState`;
//! Treiber und Prüftreiber halten genau eine Instanz je Prozess, wie das Original.

use crate::imi_checksum::fix_checksum;
use crate::imi_conversion::convert_to_date_time;
use crate::imi_types::*;

// ---- Offsets TDeclarationHeader / TDeclaration ----
pub const H_ID: usize = 0;
pub const H_DEVICE: usize = 1;
pub const H_SN: usize = 2;
pub const H_FLIGHT_NUMBER: usize = 4;
pub const H_HW_VERSION: usize = 8;
pub const H_SW_VERSION: usize = 9;
pub const H_GPS: usize = 10;
pub const H_SENSOR: usize = 11;
pub const H_DATE: usize = 12;
pub const H_PLT: usize = 16;
pub const H_DB1_DAY: usize = 46;
pub const H_DB1_MONTH: usize = 47;
pub const H_DB1_YEAR: usize = 48;
pub const H_CM2: usize = 50;
pub const H_DB2_DAY: usize = 80;
pub const H_DB2_MONTH: usize = 81;
pub const H_DB2_YEAR: usize = 82;
pub const H_GTY: usize = 84;
pub const H_GID: usize = 104;
pub const H_CID: usize = 116;
pub const H_CCL: usize = 120;
pub const H_CLB: usize = 140;
pub const H_SIT: usize = 160;
pub const H_TSK_NAME: usize = 180;
pub const H_TSK_NUMBER: usize = 210;
pub const H_TSK_DAY: usize = 212;
pub const H_TSK_MONTH: usize = 213;
pub const H_TSK_YEAR: usize = 214;
pub const H_REC_START: usize = 216;
pub const H_FLIGHT_OF_DAY: usize = 220;
pub const H_FLIGHT_START: usize = 224;
pub const D_WP: usize = 256;
pub const D_CRC16: usize = 766;
// FlightFinish
pub const FF_STOP: usize = 0;
pub const FF_REC_STOP: usize = 4;
pub const FF_FIXES: usize = 8;
pub const FF_FIXES2: usize = 12;
pub const FF_LAST_LAT: usize = 16;
pub const FF_LAST_LON: usize = 20;
pub const FF_FLIGHT_STOP: usize = 24;
pub const FF_CRC16: usize = 94;
// Signature
pub const SG_HASH_BITS: usize = 0;
pub const SG_RSA_BITS: usize = 2;
pub const SG_SIGNATURE: usize = 4;
pub const SG_TAMPERED: usize = 157;
pub const SG_CRC16: usize = 158;
// FlightInfo
pub const FI_ADDRESS: usize = 0;
pub const FI_SN: usize = 4;
pub const FI_FLIGHT_OF_DAY: usize = 6;
pub const FI_START: usize = 8;
pub const FI_FINISH: usize = 12;
pub const FI_PLT: usize = 16;
pub const FI_GID: usize = 46;
pub const FI_GTY: usize = 58;
pub const FI_CID: usize = 78;
// Flight
pub const FL_FINISH: usize = 768;
pub const FL_SIGNATURE: usize = 864;
// Fix
pub const FIX_CHECKSUM: usize = 15;

pub struct IgcState {
    pub siu: u32,
    pub fix_b_last_full: [u8; SIZEOF_FIX],
    pub fix_b1: [u8; SIZEOF_FIX],
    pub fix_b2: [u8; SIZEOF_FIX],
}

impl IgcState {
    #[allow(clippy::new_without_default)] // API 1:1 zu C++-Konstruktor
    pub fn new() -> Self {
        Self { siu: 0, fix_b_last_full: [0; SIZEOF_FIX], fix_b1: [0; SIZEOF_FIX], fix_b2: [0; SIZEOF_FIX] }
    }
}

const SN_DIGITS: &[u8; 32] = b"0123456789ABCDEFHJKLMNPRSTUVWXYZ";

/// Ausgabestrom (BufferedOutputStream), siehe imi_out.rs.
pub use crate::imi_out::Os;

pub fn write_string(os: &mut Os, buffer: &[u8], max_length: usize) {
    let mut length = max_length;
    if let Some(z) = buffer[..max_length].iter().position(|&c| c == 0) {
        length = z;
    }
    os.extend_from_slice(&buffer[..length]);
}

pub fn write_serial_number(os: &mut Os, sn: u16) {
    let mut sn = sn;
    if sn >= 32 * 32 * 32 {
        sn = 0;
    }
    let mut x = sn >> 10;
    os.push(SN_DIGITS[x as usize]);
    sn -= (32 * 32) * x;
    x = sn >> 5;
    os.push(SN_DIGITS[x as usize]);
    sn -= 32 * x;
    os.push(SN_DIGITS[sn as usize]);
}

const DEVICES: [&str; 2] = ["Erixx", "SaiLog"];
const GPS_MODULES: [&str; 3] = ["u-blox,LEA-4A,16,max15000m", "u-blox,LEA-4H,16,max15000m", "u-blox,LEA-5H,50,max15000m"];
const SENSORS: [&str; 3] = ["Intersema,MS5534A,max10000m", "Intersema,MS5534B,max15000m", "No pressure sensor"];
const UNKNOWN: &str = "Unknown";

pub fn get_device_name(i: u32) -> &'static str {
    if i as usize >= DEVICES.len() { UNKNOWN } else { DEVICES[i as usize] }
}
pub fn get_gps_name(i: u32) -> &'static str {
    if i as usize >= GPS_MODULES.len() { UNKNOWN } else { GPS_MODULES[i as usize] }
}
pub fn get_sensor_name(i: u32) -> &'static str {
    let i = i & !IMINO_ENL_MASK;
    if i as usize >= SENSORS.len() { UNKNOWN } else { SENSORS[i as usize] }
}

fn wp_name0(decl: &[u8], i: usize) -> u8 {
    decl[D_WP + 32 * i + 8]
}
fn wp_lat(decl: &[u8], i: usize) -> u32 {
    get_bits(&decl[D_WP + 32 * i..], 32, 25) as u32
}
fn wp_lon(decl: &[u8], i: usize) -> u32 {
    get_bits(&decl[D_WP + 32 * i..], 0, 25) as u32
}

fn count_waypoints(decl: &[u8]) -> u32 {
    let mut count = 0u32;
    for i in 1..IMIDECL_MAX_WAYPOINTS {
        if wp_name0(decl, i) == 0 && wp_lat(decl, i) == 0 && wp_lon(decl, i) == 0 {
            break;
        }
        count += 1;
    }
    count = count.saturating_sub(1);
    count
}

/// AngleConverter-Felder aus `value`: (sign, degrees, milliminutes)
fn ac_fields(v: u32) -> (u32, u32, u32) {
    ((v >> 24) & 1, (v >> 16) & 0xff, v & 0xffff)
}

pub fn write_header(st: &mut IgcState, os: &mut Os, decl: &[u8], tampered: u8) {
    let h = |o: usize| decl[o];
    os.extend_from_slice(b"AIMI");
    write_serial_number(os, rd16(decl, H_SN));
    os.extend_from_slice(b"\r\n");

    let start_date = convert_to_date_time(rd32(decl, H_REC_START));
    let _ = write!(os, "HFDTE{:02}{:02}{:02}\r\n", start_date.date.day, start_date.date.month, start_date.date.year % 100);

    os.extend_from_slice(b"HFFXA010\r\n");

    os.extend_from_slice(b"HFPLTPILOT:");
    write_string(os, &decl[H_PLT..], IMIDECL_PLT_LENGTH);
    os.extend_from_slice(b"\r\n");

    if h(H_DB1_DAY) != 0 {
        let _ = write!(
            os,
            "HFDB1PILOTBIRTHDATE:{:02}{:02}{:02}\r\n",
            h(H_DB1_DAY) as i32 + 1,
            h(H_DB1_MONTH) as i32 + 1,
            rd16(decl, H_DB1_YEAR) % 100
        );
    }

    os.extend_from_slice(b"HFGTYGLIDERTYPE:");
    write_string(os, &decl[H_GTY..], IMIDECL_GTY_LENGTH);
    os.extend_from_slice(b"\r\n");

    os.extend_from_slice(b"HFGIDGLIDERID:");
    write_string(os, &decl[H_GID..], IMIDECL_GID_LENGTH);
    os.extend_from_slice(b"\r\n");

    os.extend_from_slice(b"HFDTM100DATUM:WGS-1984\r\n");

    let _ = write!(os, "HFRFWFIRMWAREVERSION:{}.{}\r\n", h(H_SW_VERSION) >> 4, h(H_SW_VERSION) & 0x0F);
    let _ = write!(os, "HFRHWHARDWAREVERSION:{}.{}\r\n", h(H_HW_VERSION) >> 4, h(H_HW_VERSION) & 0x0F);
    let _ = write!(os, "HFFTYFRTYPE:IMI Gliding, {}\r\n", get_device_name(h(H_DEVICE) as u32));
    let _ = write!(os, "HFGPSGPS:{}\r\n", get_gps_name(h(H_GPS) as u32));
    let _ = write!(os, "HFPRSPRESSALTSENSOR:{}\r\n", get_sensor_name(h(H_SENSOR) as u32));

    if tampered != 0 {
        // Original schreibt hier keinen Zeilenumbruch
        os.extend_from_slice(b"HFFRSSECURITYSUSPECTUSEVALIPROGRAM:Tamper detected, FR needs to be reset");
    }

    if h(H_CID) != 0 {
        os.extend_from_slice(b"HFCIDCOMPETITIONID:");
        write_string(os, &decl[H_CID..], IMIDECL_CID_LENGTH);
        os.extend_from_slice(b"\r\n");
    }

    if h(H_CID) != 0 {
        os.extend_from_slice(b"HFCCLCOMPETITIONCLASS:");
        if h(H_CCL) != 0 {
            write_string(os, &decl[H_CCL..], IMIDECL_CCL_LENGTH);
        }
        os.extend_from_slice(b"\r\n");
    }

    if h(H_CM2) != 0 {
        os.extend_from_slice(b"HFCM2SECONDCREW:");
        write_string(os, &decl[H_CM2..], IMIDECL_CM2_LENGTH);
        os.extend_from_slice(b"\r\n");

        if h(H_DB2_DAY) != 0 {
            let _ = write!(
                os,
                "HFDB1SECONDCREWBIRTHDATE:{:02}{:02}{:02}\r\n",
                h(H_DB2_DAY) as i32 + 1,
                h(H_DB2_MONTH) as i32 + 1,
                rd16(decl, H_DB2_YEAR) % 100
            );
        }
    }

    if h(H_CLB) != 0 {
        os.extend_from_slice(b"HFCLBCLUB:");
        write_string(os, &decl[H_CLB..], IMIDECL_CLB_LENGTH);
        os.extend_from_slice(b"\r\n");
    }

    if h(H_SIT) != 0 {
        os.extend_from_slice(b"HFCLBSITE:");
        write_string(os, &decl[H_SIT..], IMIDECL_SIT_LENGTH);
        os.extend_from_slice(b"\r\n");
    }

    if (h(H_SENSOR) as u32 & IMINO_ENL_MASK) != 0 {
        os.extend_from_slice(b"I033638FXA3940SIU\r\n");
    } else {
        os.extend_from_slice(b"I033638FXA3940SIU4143ENL\r\n");
    }

    os.extend_from_slice(b"J020810HDT1113GSP\r\n");

    let count = count_waypoints(decl);
    if count >= 2 {
        let d = convert_to_date_time(rd32(decl, H_DATE));
        let _ = write!(
            os,
            "C{:02}{:02}{:02}{:02}{:02}{:02}",
            d.date.day, d.date.month, d.date.year % 100, d.time.hour, d.time.minute, d.time.second
        );

        if rd16(decl, H_TSK_YEAR) != 0 {
            let _ = write!(
                os,
                "{:02}{:02}{:02}",
                h(H_TSK_DAY) as i32 + 1,
                h(H_TSK_MONTH) as i32 + 1,
                rd16(decl, H_TSK_YEAR) % 100
            );
        } else {
            os.extend_from_slice(b"000000");
        }

        let _ = write!(os, "{:04}{:02}", rd16(decl, H_TSK_NUMBER), count - 2);
        write_string(os, &decl[H_TSK_NAME..], IMIDECL_TASK_NAME_LENGTH);
        os.extend_from_slice(b"\r\n");

        for i in 0..(count as usize + 2) {
            let (sign, deg, mm) = ac_fields(wp_lat(decl, i));
            let _ = write!(os, "C{:02}{:05}{}", deg, mm, if sign != 0 { 'S' } else { 'N' });
            let (sign, deg, mm) = ac_fields(wp_lon(decl, i));
            let _ = write!(os, "{:03}{:05}{}", deg, mm, if sign != 0 { 'W' } else { 'E' });
            write_string(os, &decl[D_WP + 32 * i + 8..], IMIDECL_WP_NAME_LENGTH);
            os.extend_from_slice(b"\r\n");
        }
    }

    let _ = write!(os, "LIMIFLIGHTOFDAY:{:03}\r\n", rd16(decl, H_FLIGHT_OF_DAY));

    // first fix must be full
    set_bits(&mut st.fix_b_last_full, 0, 3, 0);
}

fn angle_add(dw_a: u32, diff: i64) -> u32 {
    let (sign, degrees, milliminutes) = ac_fields(dw_a);
    let mut mm_a: i64 = 60 * 1000 * degrees as i64 + milliminutes as i64;
    if sign != 0 {
        mm_a = -mm_a;
    }
    mm_a += diff;
    let new_sign: u32;
    if mm_a < 0 {
        new_sign = 1;
        mm_a = -mm_a;
    } else {
        new_sign = 0;
    }
    let new_deg = ((mm_a / (60 * 1000)) as u64 & 0xff) as u32;
    let new_mm = ((mm_a - 60 * 1000 * new_deg as i64) as u64 & 0xffff) as u32;
    // Bits 25..31 von `value` bleiben unverändert
    (dw_a & 0xfe00_0000) | (new_sign << 24) | (new_deg << 16) | new_mm
}

// FixB-Bitfelder
fn fb_id(f: &[u8]) -> u32 { get_bits(f, 0, 3) as u32 }
fn fb_time(f: &[u8]) -> u32 { get_bits(f, 3, 17) as u32 }
fn fb_fv(f: &[u8]) -> u32 { get_bits(f, 20, 2) as u32 }
fn fb_enl(f: &[u8]) -> u32 { get_bits(f, 22, 10) as u32 }
fn fb_lat(f: &[u8]) -> u64 { get_bits(f, 32, 25) }
fn fb_lon(f: &[u8]) -> u64 { get_bits(f, 57, 25) }
fn fb_gpsalt(f: &[u8]) -> u32 { get_bits(f, 82, 14) as u32 }
fn fb_alt(f: &[u8]) -> u32 { get_bits(f, 96, 14) as u32 }
fn fb_fxa(f: &[u8]) -> u32 { get_bits(f, 110, 10) as u32 }

fn split_b2_fix(fix_b2: &[u8], fix_full: &[u8], fix1: &mut [u8; 16], fix2: &mut [u8; 16]) -> bool {
    if get_bits(fix_b2, 0, 3) as u32 != IMIFIX_ID_B2_RECORD || fb_id(fix_full) != IMIFIX_ID_B_RECORD {
        return false;
    }
    let time1 = get_bits(fix_b2, 3, 5) as i64;
    let time2 = get_bits(fix_b2, 8, 4) as i64;
    let enl1 = get_bits(fix_b2, 12, 10);
    let enl2 = get_bits(fix_b2, 22, 10);
    let lat1 = get_bits_signed(fix_b2, 32, 11);
    let lon1 = get_bits_signed(fix_b2, 43, 11);
    let lat2 = get_bits_signed(fix_b2, 54, 10);
    let lon2 = get_bits_signed(fix_b2, 64, 10);
    let alt1 = get_bits_signed(fix_b2, 74, 8);
    let alt2 = get_bits_signed(fix_b2, 82, 7);
    let gpsalt2 = get_bits_signed(fix_b2, 89, 7);
    let gpsalt1 = get_bits_signed(fix_b2, 96, 8);
    let fxa1 = get_bits_signed(fix_b2, 104, 8);
    let fxa2 = get_bits_signed(fix_b2, 112, 8);

    *fix1 = [0; 16];
    set_bits(fix1, 0, 3, IMIFIX_ID_B_RECORD as u64);
    set_bits(fix1, 20, 2, fb_fv(fix_full) as u64);
    set_bits(fix1, 3, 17, (fb_time(fix_full) as i64 + time1 + 1) as u64);
    set_bits(fix1, 22, 10, enl1);
    set_bits(fix1, 96, 14, (fb_alt(fix_full) as i64 + alt1) as u64);
    set_bits(fix1, 82, 14, (fb_gpsalt(fix_full) as i64 + gpsalt1) as u64);
    set_bits(fix1, 32, 25, angle_add(fb_lat(fix_full) as u32, lat1) as u64);
    set_bits(fix1, 57, 25, angle_add(fb_lon(fix_full) as u32, lon1) as u64);
    set_bits(fix1, 110, 10, (fb_fxa(fix_full) as i64 + fxa1) as u64);
    fix1[15] = fix_checksum(&fix1[..FIX_CHECKSUM]);

    *fix2 = [0; 16];
    set_bits(fix2, 0, 3, IMIFIX_ID_B_RECORD as u64);
    set_bits(fix2, 20, 2, fb_fv(fix_full) as u64);
    set_bits(fix2, 3, 17, (fb_time(fix1) as i64 + time2 + 1) as u64);
    set_bits(fix2, 22, 10, enl2);
    set_bits(fix2, 96, 14, (fb_alt(fix1) as i64 + alt2) as u64);
    set_bits(fix2, 82, 14, (fb_gpsalt(fix1) as i64 + gpsalt2) as u64);
    set_bits(fix2, 32, 25, angle_add(fb_lat(fix1) as u32, lat2) as u64);
    set_bits(fix2, 57, 25, angle_add(fb_lon(fix1) as u32, lon2) as u64);
    set_bits(fix2, 110, 10, (fb_fxa(fix1) as i64 + fxa2) as u64);
    fix2[15] = fix_checksum(&fix2[..FIX_CHECKSUM]);
    true
}

fn write_time(os: &mut Os, fix_time: u32) {
    let t = convert_to_date_time(fix_time);
    let _ = write!(os, "{:02}{:02}{:02}", t.time.hour, t.time.minute, t.time.second);
}

#[allow(clippy::needless_range_loop)] // bitgleich zu C++: Indexschleife wie Original
pub fn write_fix(st: &mut IgcState, os: &mut Os, fix: &[u8; SIZEOF_FIX], from_b2: bool, no_enl: i32) {
    let mut append_line_break = false;

    if fix[FIX_CHECKSUM] != fix_checksum(&fix[..FIX_CHECKSUM]) {
        set_bits(&mut st.fix_b_last_full, 0, 3, 0);
        return;
    }

    let id = get_bits(fix, 0, 3) as u32;
    let ftime = get_bits(fix, 3, 17) as u32;

    if id == IMIFIX_ID_B_RECORD {
        os.push(b'B');
        write_time(os, ftime);

        let (sign, deg, mm) = ac_fields(fb_lat(fix) as u32);
        let _ = write!(os, "{:02}{:05}{}", deg, mm, if sign != 0 { 'S' } else { 'N' });
        let (sign, deg, mm) = ac_fields(fb_lon(fix) as u32);
        let _ = write!(os, "{:03}{:05}{}", deg, mm, if sign != 0 { 'W' } else { 'E' });

        os.push(b"VA??"[fb_fv(fix) as usize]);

        let alt: i32 = fb_alt(fix) as i32 - 1000;
        if alt < 0 {
            let _ = write!(os, "{:04}", alt);
        } else {
            let _ = write!(os, "{:05}", alt);
        }
        let gpsalt: i32 = fb_gpsalt(fix) as i32 - 1000;
        if gpsalt < 0 {
            let _ = write!(os, "{:04}", gpsalt);
        } else {
            let _ = write!(os, "{:05}", gpsalt);
        }

        let _ = write!(os, "{:03}{:02}", fb_fxa(fix), st.siu);

        if no_enl == 0 {
            let _ = write!(os, "{:03}", fb_enl(fix));
        }

        append_line_break = true;

        if !from_b2 {
            st.fix_b_last_full = *fix;
        }
    } else if id == IMIFIX_ID_B2_RECORD {
        let full = st.fix_b_last_full;
        let mut f1 = st.fix_b1;
        let mut f2 = st.fix_b2;
        let ok = split_b2_fix(fix, &full, &mut f1, &mut f2);
        st.fix_b1 = f1;
        st.fix_b2 = f2;
        if ok {
            write_fix(st, os, &f1, true, no_enl);
            write_fix(st, os, &f2, true, no_enl);
        }
    } else if id == IMIFIX_ID_K_RECORD {
        os.push(b'K');
        write_time(os, ftime);
        let _ = write!(os, "{:03}{:03}", get_bits(fix, 64, 9), get_bits(fix, 40, 10));
        append_line_break = true;
    } else if id == IMIFIX_ID_E_RECORD {
        let typ = get_bits(fix, 20, 4) as u8;
        let text = &fix[3..15];
        if typ == IMIFIX_E_TYPE_SATELLITES {
            st.siu = 0;
            os.push(b'F');
            write_time(os, ftime);
            for i in 0..text.len() {
                if text[i] > 0 {
                    let _ = write!(os, "{:02}", text[i]);
                    st.siu += 1;
                }
            }
            append_line_break = true;
        } else if typ == IMIFIX_E_TYPE_COMMENT {
            os.extend_from_slice(b"LIMI");
            write_time(os, ftime);
            write_string(os, text, text.len());
            append_line_break = true;
        } else if typ == IMIFIX_E_TYPE_PEV {
            os.push(b'E');
            write_time(os, ftime);
            write_string(os, text, text.len());
            append_line_break = true;
        } else if typ == IMIFIX_E_TYPE_TASK {
            os.push(b'E');
            write_time(os, ftime);
            if text[0] == 1 {
                os.extend_from_slice(b"STA");
                write_string(os, &text[2..], text.len() - 2);
            } else {
                if text[0] == 2 {
                    os.extend_from_slice(b"ONT");
                } else if text[0] == 3 {
                    os.extend_from_slice(b"FIN");
                } else {
                    os.extend_from_slice(b"TPC");
                }
                let _ = write!(os, "{:02}", text[1]);
                write_string(os, &text[2..], text.len() - 2);
            }
            append_line_break = true;
        }
    }

    if append_line_break {
        os.extend_from_slice(b"\r\n");
    }
}

pub fn write_signature(os: &mut Os, sig: &[u8], sn: u16) {
    const HEX: &[u8; 16] = b"0123456789ABCDEF";
    let rsa_bits = rd16(sig, SG_RSA_BITS);
    if sn == 0 {
        os.extend_from_slice(b"GINVALID:Invalid serial number\r\n");
    } else if rsa_bits != 512 && rsa_bits != 768 && rsa_bits != 1024 {
        os.extend_from_slice(b"GINVALID:Invalid RSA key size\r\n");
    } else if sig[SG_TAMPERED] != 0 {
        os.extend_from_slice(b"GINVALID:Tamper detected\r\n");
    } else {
        os.push(b'G');
        let n = (rsa_bits / 8) as usize;
        let mut i = 0usize;
        while i < n {
            let ch = sig[SG_SIGNATURE + i];
            i += 1;
            os.push(HEX[((ch & 0xF0) >> 4) as usize]);
            os.push(HEX[(ch & 0x0F) as usize]);
            if (i & (32 - 1)) == 0 {
                os.extend_from_slice(b"\r\n");
                if i + 1 < n {
                    os.push(b'G');
                }
            }
        }
    }
}
