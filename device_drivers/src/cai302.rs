// SPDX-License-Identifier: GPL-2.0-or-later
// Übersetzt aus OpenSoar/XCSoar (Copyright The XCSoar Project)
//! Device/Driver/CAI302/*.cpp (Declare, Logger, Manage, Mode, Parser, PocketNav, Protocol, Register, Settings).
//!
//! Die gepackten Strukturen des Originals (Protocol.hpp, `#pragma pack(1)`) liegen hier als Byte-Felder vor;
//! jedes Feld wird einzeln aus den Bytes gelesen (Big-Endian, `FromBE16`).
//! Abweichungen: siehe berichte/w8d.md (Schritt 2.8).
use crate::decl::{Declaration, RecordedFlightInfo, RecordedFlightList};
use crate::port::*;
use crate::util::*;
use crate::Device;
use basis_core::atmosphere::pressure::AtmosphericPressure;
use basis_core::time::{BrokenDate, BrokenTime};
use basis_core::units::system::{to_sys_unit, to_user_unit};
use basis_core::Unit;
use geo_core::{GeoPoint, SpeedVector};
use math_core::Angle;
use nmea::checksum::verify_nmea_checksum;
use nmea::info::NmeaInfo;
use nmea::input_line::NmeaInputLine;

// ---- Register.cpp ----
pub const NAME: &str = "CAI 302";
pub const DISPLAY_NAME: &str = "Cambridge CAI302";
/// DECLARE(0x2) | LOGGER(0x4) | BULK_BAUD_RATE(0x8) | MANAGE(0x10) | RECEIVE_SETTINGS(0x80) | SEND_SETTINGS(0x100)
pub const FLAGS: u32 = 0x2 | 0x4 | 0x8 | 0x10 | 0x80 | 0x100;

// ---- Protocol.hpp: Größen der gepackten Strukturen ----
pub const GENERAL_INFO_SIZE: usize = 32;
pub const FILE_LIST_SIZE: usize = 289;
pub const FILE_ASCII_SIZE: usize = 5;
pub const FILE_BINARY_SIZE: usize = 8;
pub const FILE_SIGNATURE_SIZE: usize = 203;
pub const POLAR_META_SIZE: usize = 1;
pub const POLAR_SIZE: usize = 38;
pub const PILOT_META_SIZE: usize = 2;
pub const PILOT_META_ACTIVE_SIZE: usize = 3;
pub const PILOT_SIZE: usize = 50;
pub const NAVPOINT_META_SIZE: usize = 3;
pub const NAVPOINT_SIZE: usize = 38;

pub type Pilot = [u8; PILOT_SIZE];
pub type Polar = [u8; POLAR_SIZE];
pub type Navpoint = [u8; NAVPOINT_SIZE];

/// FromBE16 auf zwei Bytes.
fn be16(b: &[u8]) -> u32 {
    ((b[0] as u32) << 8) | b[1] as u32
}

/// Bytes bis zum ersten NUL (C-Zeichenkette über den Rohpuffer).
fn cstr(s: &[u8]) -> &[u8] {
    match s.iter().position(|&c| c == 0) {
        Some(p) => &s[..p],
        None => s,
    }
}

/// `%-<width>s`: Bytes, mit Leerzeichen auf `width` aufgefüllt (längere Zeichenketten werden nicht gekürzt).
fn pad_s(out: &mut Vec<u8>, s: &[u8], width: usize) {
    out.extend_from_slice(s);
    for _ in s.len()..width {
        out.push(b' ');
    }
}

/// snprintf(buffer, 256, ...): höchstens 255 Bytes.
fn snprintf256(mut v: Vec<u8>) -> Vec<u8> {
    v.truncate(255);
    v
}

/// printf("%07.4f"): nichtendliche Werte werden nie mit Nullen aufgefüllt.
fn pf_zero_4(v: f64) -> String {
    if v.is_nan() {
        format!("{:>7}", "nan")
    } else if v.is_infinite() {
        format!("{:>7}", "inf") /* nie negativ: FormatGeoPoint macht tmp vorher >= 0 (Protocol.cpp) */
    } else {
        format!("{:07.4}", v)
    }
}

// ---- Pilot: Feldzugriffe (Protocol.hpp struct Pilot) ----
pub fn pilot_get_unit_bits(p: &Pilot, bit: u32, n: u32) -> u32 {
    (be16(&p[44..46]) >> bit) & (0xffffu32 >> (16 - n))
}

pub fn pilot_set_unit_bits(p: &mut Pilot, bit: u32, n: u32, value: u32) {
    let mask = (0xffffu32 >> (16 - n)) << bit;
    let w = (be16(&p[44..46]) & !mask) | (value << bit);
    p[44] = (w >> 8) as u8;
    p[45] = w as u8;
}

pub fn pilot_get_vario_unit(p: &Pilot) -> u32 {
    pilot_get_unit_bits(p, 0, 1)
}
pub fn pilot_set_vario_unit(p: &mut Pilot, unit: u32) {
    pilot_set_unit_bits(p, 0, 1, unit)
}
pub fn pilot_get_altitude_unit(p: &Pilot) -> u32 {
    pilot_get_unit_bits(p, 1, 1)
}
pub fn pilot_set_altitude_unit(p: &mut Pilot, unit: u32) {
    pilot_set_unit_bits(p, 1, 1, unit)
}
pub fn pilot_get_temperature_unit(p: &Pilot) -> u32 {
    pilot_get_unit_bits(p, 2, 1)
}
pub fn pilot_set_temperature_unit(p: &mut Pilot, unit: u32) {
    pilot_set_unit_bits(p, 2, 1, unit)
}
pub fn pilot_get_pressure_unit(p: &Pilot) -> u32 {
    pilot_get_unit_bits(p, 3, 1)
}
pub fn pilot_set_pressure_unit(p: &mut Pilot, unit: u32) {
    pilot_set_unit_bits(p, 3, 1, unit)
}
pub fn pilot_get_distance_unit(p: &Pilot) -> u32 {
    pilot_get_unit_bits(p, 4, 2)
}
pub fn pilot_set_distance_unit(p: &mut Pilot, unit: u32) {
    pilot_set_unit_bits(p, 4, 2, unit)
}
pub fn pilot_get_speed_unit(p: &Pilot) -> u32 {
    pilot_get_unit_bits(p, 6, 2)
}
pub fn pilot_set_speed_unit(p: &mut Pilot, unit: u32) {
    pilot_set_unit_bits(p, 6, 2, unit)
}
pub fn pilot_get_sink_tone(p: &Pilot) -> u32 {
    p[26] as u32
}
pub fn pilot_set_sink_tone(p: &mut Pilot, v: u32) {
    p[26] = v as u8;
}

// ---- Protocol.cpp ----
pub fn write_string(port: &mut dyn Port, s: &[u8], env: &mut dyn Env) -> PResult<()> {
    port.full_write(s, env, 2 * SEC)
}

pub fn command_mode_quick(port: &mut dyn Port) -> PResult<()> {
    port.write_byte(0x03)
}

fn wait_command_prompt(port: &mut dyn Port, env: &mut dyn Env, timeout: i64) -> PResult<()> {
    port.expect_string(b"cmd>", env, timeout)
}

pub fn command_mode(port: &mut dyn Port, env: &mut dyn Env) -> PResult<()> {
    port.flush();
    command_mode_quick(port)?;
    wait_command_prompt(port, env, 2 * SEC)
}

pub fn send_command_quick(port: &mut dyn Port, cmd: &[u8], env: &mut dyn Env) -> PResult<()> {
    command_mode(port, env)?;
    port.flush();
    write_string(port, cmd, env)
}

pub fn send_command(port: &mut dyn Port, cmd: &[u8], env: &mut dyn Env, timeout: i64) -> PResult<()> {
    send_command_quick(port, cmd, env)?;
    wait_command_prompt(port, env, timeout)
}

pub fn log_mode_quick(port: &mut dyn Port, env: &mut dyn Env) -> PResult<()> {
    command_mode_quick(port)?;
    write_string(port, b"LOG 0\r", env)
}

pub fn log_mode(port: &mut dyn Port, env: &mut dyn Env) -> PResult<()> {
    send_command_quick(port, b"LOG 0\r", env)
}

fn wait_upload_prompt(port: &mut dyn Port, env: &mut dyn Env, timeout: i64) -> PResult<()> {
    port.expect_string(b"up>", env, timeout)
}

pub fn upload_mode(port: &mut dyn Port, env: &mut dyn Env) -> PResult<()> {
    send_command_quick(port, b"UPLOAD 1\r", env)?;
    wait_upload_prompt(port, env, 2 * SEC)
}

/// Rückgabe: Anzahl der Nutzbytes, -1 bei zu kurzem Kopf.
pub fn read_short_reply(port: &mut dyn Port, dest: &mut [u8], env: &mut dyn Env, timeout: i64) -> PResult<i32> {
    let mut header = [0u8; 3];
    port.full_read_single(&mut header, env, timeout)?;

    let mut size = header[0] as usize;
    if size < header.len() {
        return Ok(-1);
    }

    size -= header.len();
    if size > dest.len() {
        size = dest.len();
    }

    port.full_read_single(&mut dest[..size], env, timeout)?;

    // XXX verify the checksum (Original: unverändert)

    /* fill the rest with zeroes */
    for b in dest[size..].iter_mut() {
        *b = 0;
    }

    Ok(size as i32)
}

/// Rückgabe: Anzahl der Nutzbytes, -1 Fehler, -2 Übertragungsfehler mit "up>"-Eingabeaufforderung.
pub fn read_large_reply(port: &mut dyn Port, dest: &mut [u8], env: &mut dyn Env, timeout: i64) -> PResult<i32> {
    let mut header = [0u8; 5];
    port.full_read_single(&mut header, env, timeout)?;

    if header[0] == 0x09 && header[1] >= 0x10 && header[3] == 0x0d && header[4] == 0x0a {
        /* probably a "short" reply with an upload prompt, due to a transmission error */
        let mut prompt = [0u8; 4];
        if port.read(&mut prompt)? == 4 && prompt[0] == 0x0a && prompt[1] == b'u' && prompt[2] == b'p' && prompt[3] == b'>' {
            return Ok(-2);
        }
        return Ok(-1);
    }

    let mut size = ((header[0] as usize) << 8) | header[1] as usize;
    if size < header.len() {
        return Ok(-1);
    }

    size -= header.len();
    if size > dest.len() {
        size = dest.len();
    }

    port.full_read_single(&mut dest[..size], env, timeout)?;

    // XXX verify the checksum (Original: unverändert)

    for b in dest[size..].iter_mut() {
        *b = 0;
    }

    Ok(size as i32)
}

pub fn upload_short(port: &mut dyn Port, command: &[u8], response: &mut [u8], env: &mut dyn Env, timeout: i64) -> PResult<i32> {
    port.flush();
    write_string(port, command, env)?;

    let nbytes = read_short_reply(port, response, env, timeout)?;
    if nbytes < 0 {
        return Ok(nbytes);
    }

    wait_upload_prompt(port, env, 2 * SEC)?;
    Ok(nbytes)
}

pub fn upload_large(port: &mut dyn Port, command: &[u8], response: &mut [u8], env: &mut dyn Env, timeout: i64) -> PResult<i32> {
    port.flush();
    write_string(port, command, env)?;

    let mut nbytes = read_large_reply(port, response, env, timeout)?;

    if nbytes == -2 {
        /* transmission error - try again */
        write_string(port, command, env)?;
        nbytes = read_large_reply(port, response, env, timeout)?;
    }

    if nbytes < 0 {
        return Ok(nbytes);
    }

    wait_upload_prompt(port, env, 2 * SEC)?;
    Ok(nbytes)
}

pub fn upload_general_info(port: &mut dyn Port, data: &mut [u8; GENERAL_INFO_SIZE], env: &mut dyn Env) -> PResult<bool> {
    Ok(upload_short(port, b"W\r", data, env, 2 * SEC)? == GENERAL_INFO_SIZE as i32)
}

pub fn upload_file_list(port: &mut dyn Port, i: u32, data: &mut [u8; FILE_LIST_SIZE], env: &mut dyn Env) -> PResult<bool> {
    let cmd = format!("B {}\r", 196u32.wrapping_add(i));
    Ok(upload_large(port, cmd.as_bytes(), data, env, 8 * SEC)? == FILE_LIST_SIZE as i32)
}

pub fn upload_file_ascii(port: &mut dyn Port, i: u32, data: &mut [u8; FILE_ASCII_SIZE], env: &mut dyn Env) -> PResult<bool> {
    let cmd = format!("B {}\r", 64u32.wrapping_add(i));
    Ok(upload_large(port, cmd.as_bytes(), data, env, 8 * SEC)? == FILE_ASCII_SIZE as i32)
}

pub fn upload_file_binary(port: &mut dyn Port, i: u32, data: &mut [u8; FILE_BINARY_SIZE], env: &mut dyn Env) -> PResult<bool> {
    let cmd = format!("B {}\r", 256u32.wrapping_add(i));
    Ok(upload_large(port, cmd.as_bytes(), data, env, 8 * SEC)? == FILE_BINARY_SIZE as i32)
}

pub fn upload_file_data(port: &mut dyn Port, next: bool, dest: &mut [u8], env: &mut dyn Env) -> PResult<i32> {
    upload_large(port, if next { b"B N\r" } else { b"B R\r" }, dest, env, 15 * SEC)
}

pub fn upload_file_signature_ascii(port: &mut dyn Port, data: &mut [u8; FILE_SIGNATURE_SIZE], env: &mut dyn Env) -> PResult<bool> {
    Ok(upload_large(port, b"B S\r", data, env, 8 * SEC)? == FILE_SIGNATURE_SIZE as i32)
}

pub fn upload_polar_meta(port: &mut dyn Port, data: &mut [u8; POLAR_META_SIZE], env: &mut dyn Env) -> PResult<bool> {
    Ok(upload_short(port, b"G\r", data, env, 2 * SEC)? > 0)
}

pub fn upload_polar(port: &mut dyn Port, data: &mut Polar, env: &mut dyn Env) -> PResult<bool> {
    Ok(upload_short(port, b"G 0\r", data, env, 2 * SEC)? > 0)
}

pub fn upload_pilot_meta(port: &mut dyn Port, data: &mut [u8; PILOT_META_SIZE], env: &mut dyn Env) -> PResult<bool> {
    Ok(upload_short(port, b"O\r", data, env, 2 * SEC)? > 0)
}

pub fn upload_pilot_meta_active(port: &mut dyn Port, data: &mut [u8; PILOT_META_ACTIVE_SIZE], env: &mut dyn Env) -> PResult<bool> {
    Ok(upload_short(port, b"O A\r", data, env, 2 * SEC)? > 0)
}

pub fn upload_pilot(port: &mut dyn Port, i: u32, data: &mut Pilot, env: &mut dyn Env) -> PResult<bool> {
    let cmd = format!("O {}\r", i);
    Ok(upload_short(port, cmd.as_bytes(), data, env, 2 * SEC)? > 0)
}

/// `buffer` muss mindestens count*record_size Bytes haben.
#[allow(clippy::manual_is_multiple_of)] // bitgleich zu C++: Ganzzahlausdruck wie Original
pub fn upload_pilot_block(
    port: &mut dyn Port,
    start: u32,
    count: u32,
    record_size: u32,
    buffer: &mut [u8],
    env: &mut dyn Env,
) -> PResult<i32> {
    let cmd = format!("O B {} {}\r", start, count);

    /* the CAI302 data port user's guide 2.2 says that the "O B" response is "large", but this seems wrong */
    let n = (count * record_size) as usize;
    let nbytes = upload_short(port, cmd.as_bytes(), &mut buffer[..n], env, 2 * SEC)?;
    Ok(if nbytes >= 0 && (nbytes as u32) % record_size == 0 { nbytes / record_size as i32 } else { -1 })
}

fn wait_download_prompt(port: &mut dyn Port, env: &mut dyn Env) -> PResult<()> {
    port.expect_string(b"dn>", env, 2 * SEC)
}

pub fn download_mode(port: &mut dyn Port, env: &mut dyn Env) -> PResult<()> {
    send_command_quick(port, b"DOWNLOAD 1\r", env)?;
    wait_download_prompt(port, env)
}

/// Der Zeitüberschreitungs-Parameter des Originals ist unbenutzt ([[maybe_unused]]).
pub fn download_command(port: &mut dyn Port, command: &[u8], env: &mut dyn Env) -> PResult<()> {
    write_string(port, command, env)?;
    wait_download_prompt(port, env)
}

pub fn download_pilot(port: &mut dyn Port, pilot: &Pilot, ordinal: u32, env: &mut dyn Env) -> PResult<()> {
    let mut b: Vec<u8> = b"O,".to_vec();
    pad_s(&mut b, cstr(&pilot[..]), 24);
    let v = |o: usize| be16(&pilot[o..o + 2]) as i32;
    let tail = format!(
        ",{},{},{},{},{},{},{},{},{},{},{},{},{},{},{},{}\r",
        ((ordinal << 8) | pilot[24] as u32) as i32,
        pilot[25],
        pilot[26],
        pilot[27],
        pilot[28],
        pilot[29],
        v(30),
        v(32),
        v(34),
        v(36),
        v(38),
        v(40),
        pilot[42],
        pilot[43],
        v(44),
        v(48)
    );
    b.extend_from_slice(tail.as_bytes());
    download_command(port, &snprintf256(b), env)
}

pub fn download_polar(port: &mut dyn Port, polar: &Polar, env: &mut dyn Env) -> PResult<()> {
    let mut b: Vec<u8> = b"G,".to_vec();
    pad_s(&mut b, cstr(&polar[0..]), 12);
    b.push(b',');
    pad_s(&mut b, cstr(&polar[12..]), 12);
    let v = |o: usize| be16(&polar[o..o + 2]) as i32;
    let tail = format!(",{},{},{},{},{},{},{},{}\r", polar[24], polar[25], polar[26], v(28), v(30), 0, v(34), v(36));
    b.extend_from_slice(tail.as_bytes());
    download_command(port, &snprintf256(b), env)
}

pub fn upload_navpoint_meta(port: &mut dyn Port, data: &mut [u8; NAVPOINT_META_SIZE], env: &mut dyn Env) -> PResult<bool> {
    Ok(upload_short(port, b"C\r", data, env, 2 * SEC)? > 0)
}

pub fn upload_navpoint(port: &mut dyn Port, i: u32, data: &mut Navpoint, env: &mut dyn Env) -> PResult<bool> {
    let cmd = format!("C {}\r", i);
    Ok(upload_short(port, cmd.as_bytes(), data, env, 2 * SEC)? > 0)
}

/// FormatGeoPoint: sprintf(buffer, "%02d%07.4f%c,%03d%07.4f%c") in einen Puffer von 32 Bytes.
fn format_geo_point(location: &GeoPoint) -> String {
    let mut tmp = location.latitude.degrees_value();
    let mut nos = 'N';
    if tmp < 0.0 {
        nos = 'S';
        tmp = -tmp;
    }
    let deg_lat = tmp as i32;
    let min_lat = (tmp - deg_lat as f64) * 60.0;

    let mut tmp = location.longitude.degrees_value();
    let mut eow = 'E';
    if tmp < 0.0 {
        eow = 'W';
        tmp = -tmp;
    }
    let deg_lon = tmp as i32;
    let min_lon = (tmp - deg_lon as f64) * 60.0;

    format!("{:02}{}{},{:03}{}{}", deg_lat, pf_zero_4(min_lat), nos, deg_lon, pf_zero_4(min_lon), eow)
}

#[allow(clippy::too_many_arguments)]
pub fn download_navpoint(
    port: &mut dyn Port,
    location: &GeoPoint,
    altitude: i32,
    id: u32,
    turnpoint: bool,
    airfield: bool,
    markpoint: bool,
    landing_point: bool,
    start_point: bool,
    finish_point: bool,
    home_point: bool,
    thermal_point: bool,
    waypoint: bool,
    airspace: bool,
    name: &[u8],
    remark: &[u8],
    env: &mut dyn Env,
) -> PResult<()> {
    let location_string = format_geo_point(location);

    let attr: u32 = (turnpoint as u32)
        | ((airfield as u32) << 1)
        | ((markpoint as u32) << 2)
        | ((landing_point as u32) << 3)
        | ((start_point as u32) << 4)
        | ((finish_point as u32) << 5)
        | ((home_point as u32) << 6)
        | ((thermal_point as u32) << 7)
        | ((waypoint as u32) << 8)
        | ((airspace as u32) << 9);

    let mut b: Vec<u8> = format!("C,0,{},{},{},{},", location_string, altitude, id, attr).into_bytes();
    pad_s(&mut b, cstr(name), 12);
    b.push(b',');
    pad_s(&mut b, cstr(remark), 12);
    b.push(b'\r');
    download_command(port, &snprintf256(b), env)
}

pub fn close_navpoints(port: &mut dyn Port, env: &mut dyn Env) -> PResult<()> {
    download_command(port, b"C,-1\r", env)
}

pub fn declare_tp(port: &mut dyn Port, i: u32, location: &GeoPoint, altitude: i32, name: &[u8], env: &mut dyn Env) -> PResult<()> {
    let location_string = format_geo_point(location);

    let mut b: Vec<u8> = format!("D,{},{},", 128u32.wrapping_add(i) as i32, location_string).into_bytes();
    b.extend_from_slice(cstr(name));
    b.extend_from_slice(format!(",{}\r", altitude).as_bytes());
    download_command(port, &snprintf256(b), env)
}

pub fn declare_save(port: &mut dyn Port, env: &mut dyn Env) -> PResult<()> {
    download_command(port, b"D,255\r", env)
}

pub fn reboot(port: &mut dyn Port, env: &mut dyn Env) -> PResult<()> {
    send_command_quick(port, b"SIF 0 0\r", env)
}

pub fn power_off(port: &mut dyn Port, env: &mut dyn Env) -> PResult<()> {
    send_command_quick(port, b"DIE\r", env)
}

pub fn start_logging(port: &mut dyn Port, env: &mut dyn Env) -> PResult<()> {
    send_command(port, b"START\r", env, 2 * SEC)
}

pub fn stop_logging(port: &mut dyn Port, env: &mut dyn Env) -> PResult<()> {
    send_command(port, b"STOP\r", env, 2 * SEC)
}

pub fn set_volume(port: &mut dyn Port, volume: u32, env: &mut dyn Env) -> PResult<()> {
    let cmd = format!("VOL {}\r", volume);
    send_command(port, cmd.as_bytes(), env, 2 * SEC)
}

pub fn clear_points(port: &mut dyn Port, env: &mut dyn Env) -> PResult<()> {
    send_command(port, b"CLEAR POINTS\r", env, 5 * SEC)
}

pub fn clear_pilot(port: &mut dyn Port, env: &mut dyn Env) -> PResult<()> {
    send_command(port, b"CLEAR PILOT\r", env, 5 * SEC)
}

pub fn clear_log(port: &mut dyn Port, env: &mut dyn Env) -> PResult<()> {
    send_command(port, b"CLEAR LOG\r", env, 60 * SEC)
}

fn convert_baud_rate(baud_rate: u32) -> u32 {
    match baud_rate {
        1200 => 4,
        2400 => 5,
        4800 => 6,
        9600 => 7,
        19200 => 8,
        38400 => 9,
        57600 => 10,
        115200 => 11,
        _ => 0,
    }
}

pub fn set_baud_rate(port: &mut dyn Port, baud_rate: u32, env: &mut dyn Env) -> PResult<()> {
    let n = convert_baud_rate(baud_rate);
    if n == 0 {
        return Err(runtime("Baud rate not supported by CAI302"));
    }

    let cmd = format!("BAUD {}\r", n);
    send_command_quick(port, cmd.as_bytes(), env)
}

// ---- PocketNav.cpp ----
pub fn put_mac_cready(port: &mut dyn Port, mc: f64, env: &mut dyn Env) -> PResult<bool> {
    let mac_cready = (to_user_unit(mc * 10.0, Unit::Knots) + 0.5) as u32;
    let s = format!("!g,m{}\r", mac_cready);
    port.full_write(s.as_bytes(), env, 100 * MS)?;
    Ok(true)
}

pub fn put_bugs(port: &mut dyn Port, bugs: f64, env: &mut dyn Env) -> PResult<bool> {
    let bugs2 = (bugs * 100.0 + 0.5) as u32;
    let s = format!("!g,u{}\r", bugs2);
    port.full_write(s.as_bytes(), env, 100 * MS)?;
    Ok(true)
}

pub fn put_ballast(port: &mut dyn Port, fraction: f64, env: &mut dyn Env) -> PResult<bool> {
    let ballast = (fraction * 10.0 + 0.5) as u32;
    let s = format!("!g,b{}\r", ballast);
    port.full_write(s.as_bytes(), env, 100 * MS)?;
    Ok(true)
}

// ---- Internal.hpp / Mode.cpp ----
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Mode {
    Unknown = 0,
    Nmea = 1,
    Command = 2,
    Upload = 3,
    Download = 4,
}

/// Die vom Treiber benutzten Felder von DeviceConfig.
#[derive(Clone, Copy, Debug)]
pub struct Config {
    /// DeviceConfig::UsesSpeed()
    pub uses_speed: bool,
    pub bulk_baud_rate: u32,
    pub baud_rate: u32,
}

/// Waypoint (nur die von WriteNavpoint benutzten Felder).
#[derive(Clone, Debug)]
pub struct NavWaypoint {
    pub location: GeoPoint,
    pub name: Vec<u8>,
    pub comment: Vec<u8>,
    pub has_elevation: bool,
    pub elevation: f64,
    /// Type::AIRFIELD
    pub airfield: bool,
    /// Type::OUTLANDING
    pub outlanding: bool,
    pub turn_point: bool,
    pub start_point: bool,
    pub finish_point: bool,
    pub home: bool,
}

impl NavWaypoint {
    pub fn is_landable(&self) -> bool {
        self.airfield || self.outlanding
    }
    pub fn get_elevation_or_zero(&self) -> f64 {
        if self.has_elevation { self.elevation } else { 0.0 }
    }
}

/// NoCancelOperationEnvironment: nie abgebrochen, Sleep() geht immer durch (system/Sleep.h).
pub struct NoCancelEnv<'e> {
    pub other: &'e mut dyn Env,
    pub sleep_fn: fn(u32),
}

impl Env for NoCancelEnv<'_> {
    fn is_cancelled(&self) -> bool {
        false
    }
    fn sleep(&mut self, duration: i64) {
        (self.sleep_fn)((duration / MS) as u32);
    }
    fn set_progress_range(&mut self, range: u32) {
        self.other.set_progress_range(range)
    }
    fn set_progress_position(&mut self, position: u32) {
        self.other.set_progress_position(position)
    }
    fn set_error_message(&mut self, text: &[u8]) {
        self.other.set_error_message(text)
    }
}

/// system/Sleep.h: Sleep(ms) auf dem Gerät; in der Prüfung wird die Funktion durch einen Zähler ersetzt.
pub fn real_sleep(ms: u32) {
    std::thread::sleep(std::time::Duration::from_millis(ms as u64));
}

pub struct Cai302Device<'a> {
    pub config: Config,
    pub port: &'a mut dyn Port,
    pub mode: Mode,
    pub sleep_fn: fn(u32),
}

/// Manage.cpp ToASCII: höchstens dest_size-1 druckbare Zeichen.
/// Abweichung: das Original kommt bei einem nicht druckbaren Zeichen nie weiter (src wird nur im
/// druckbaren Zweig erhöht, Endlosschleife); hier wird ein solches Zeichen übersprungen.
fn to_ascii(dest_size: usize, src: &[u8]) -> Vec<u8> {
    let mut out: Vec<u8> = Vec::new();
    let mut i = 0usize;
    while i < src.len() && src[i] != 0 && out.len() < dest_size - 1 {
        // IsPrintableASCII: (signed char)ch >= 0x20
        if (src[i] as i8) >= 0x20 {
            out.push(src[i]);
        }
        i += 1;
    }
    out
}

/// Declare.cpp convert_string: strncpy(dest, src, size - 1), dest[size - 1] = 0.
fn convert_string(dest: &mut [u8], src: &[u8]) {
    let n = dest.len() - 1;
    let s = cstr(src);
    for (i, d) in dest.iter_mut().enumerate().take(n) {
        *d = if i < s.len() { s[i] } else { 0 };
    }
    dest[n] = 0;
}

impl<'a> Cai302Device<'a> {
    pub fn new(config: Config, port: &'a mut dyn Port, sleep_fn: fn(u32)) -> Self {
        Self { config, port, mode: Mode::Unknown, sleep_fn }
    }

    fn command_mode(&mut self, env: &mut dyn Env) -> PResult<()> {
        if self.mode == Mode::Command {
            return Ok(());
        }

        self.port.stop_rx_thread();

        self.mode = Mode::Unknown;
        command_mode(self.port, env)?;
        self.mode = Mode::Command;
        Ok(())
    }

    fn download_mode(&mut self, env: &mut dyn Env) -> PResult<()> {
        if self.mode == Mode::Download {
            return Ok(());
        }

        self.port.stop_rx_thread();

        self.mode = Mode::Unknown;
        download_mode(self.port, env)?;
        self.mode = Mode::Download;
        Ok(())
    }

    fn upload_mode(&mut self, env: &mut dyn Env) -> PResult<()> {
        if self.mode == Mode::Upload {
            return Ok(());
        }

        self.port.stop_rx_thread();

        self.mode = Mode::Unknown;
        upload_mode(self.port, env)?;
        self.mode = Mode::Upload;
        Ok(())
    }

    fn set_baud_rate(&mut self, baud_rate: u32, env: &mut dyn Env) -> PResult<bool> {
        self.command_mode(env)?;
        set_baud_rate(self.port, baud_rate, env)?;

        if !self.port.drain() {
            return Ok(false);
        }

        /* the CAI302 needs some time to apply the new baud rate; if we switch too early, it'll cancel the command */
        env.sleep(500 * MS);

        self.port.set_baudrate(baud_rate);

        command_mode(self.port, env)?;
        Ok(true)
    }

    pub fn enable_bulk_mode(&mut self, env: &mut dyn Env) -> PResult<bool> {
        /* this operation should not be cancellable, because we don't know what to do with a partial result */
        let mut env2 = NoCancelEnv { other: env, sleep_fn: self.sleep_fn };

        let c = self.config;
        Ok(!c.uses_speed || c.bulk_baud_rate == 0 || c.bulk_baud_rate == c.baud_rate || self.set_baud_rate(c.bulk_baud_rate, &mut env2)?)
    }

    pub fn disable_bulk_mode(&mut self, env: &mut dyn Env) -> PResult<bool> {
        /* even if the operation was cancelled, switch back to the normal baud rate safely */
        let mut env2 = NoCancelEnv { other: env, sleep_fn: self.sleep_fn };

        let c = self.config;
        Ok(!c.uses_speed || c.bulk_baud_rate == 0 || c.bulk_baud_rate == c.baud_rate || self.set_baud_rate(c.baud_rate, &mut env2)?)
    }

    pub fn link_timeout(&mut self) {
        self.mode = Mode::Unknown;
    }

    pub fn enable_nmea(&mut self, env: &mut dyn Env) -> PResult<bool> {
        if self.mode == Mode::Nmea {
            return Ok(true);
        }

        self.port.stop_rx_thread();

        self.mode = Mode::Unknown;
        log_mode(self.port, env)?;
        self.mode = Mode::Nmea;
        Ok(true)
    }

    // ---- Settings.cpp ----
    pub fn put_mac_cready(&mut self, mc: f64, env: &mut dyn Env) -> PResult<bool> {
        put_mac_cready(self.port, mc, env)
    }

    pub fn put_bugs(&mut self, bugs: f64, env: &mut dyn Env) -> PResult<bool> {
        put_bugs(self.port, bugs, env)
    }

    pub fn put_ballast(&mut self, fraction: f64, _overload: f64, env: &mut dyn Env) -> PResult<bool> {
        put_ballast(self.port, fraction, env)
    }

    // ---- Declare.cpp ----
    fn declare_inner(&mut self, declaration: &Declaration, elevations: &[f64], env: &mut dyn Env) -> PResult<bool> {
        let size = declaration.size() as u32;

        env.set_progress_range(6 + size);
        env.set_progress_position(0);

        let mut pilot_meta = [0u8; PILOT_META_SIZE];
        if !upload_pilot_meta(self.port, &mut pilot_meta, env)? {
            return Ok(false);
        }

        env.set_progress_position(1);

        let mut pilot: Pilot = [0u8; PILOT_SIZE];
        if !upload_pilot(self.port, 0, &mut pilot, env)? {
            return Ok(false);
        }

        env.set_progress_position(2);

        let mut polar_meta = [0u8; POLAR_META_SIZE];
        if !upload_polar_meta(self.port, &mut polar_meta, env)? {
            return Ok(false);
        }

        env.set_progress_position(3);

        let mut polar: Polar = [0u8; POLAR_SIZE];
        if !upload_polar(self.port, &mut polar, env)? {
            return Ok(false);
        }

        env.set_progress_position(4);

        download_mode(self.port, env)?;

        convert_string(&mut pilot[0..24], &declaration.pilot_name);
        download_pilot(self.port, &pilot, 0, env)?;

        env.set_progress_position(5);

        convert_string(&mut polar[0..12], &declaration.aircraft_type);
        convert_string(&mut polar[12..24], &declaration.aircraft_registration);
        download_polar(self.port, &polar, env)?;

        env.set_progress_position(6);

        for i in 0..size {
            let wp = &declaration.turnpoints[i as usize].waypoint;
            let mut name = [0u8; 13];
            convert_string(&mut name, &wp.name);
            let elevation = elevations.get(i as usize).copied().unwrap_or(0.0);
            declare_tp(self.port, i, &wp.location, elevation as i32, &name, env)?;
            env.set_progress_position(7 + i);
        }

        declare_save(self.port, env)?;
        Ok(true)
    }

    /// `elevations[i]` ist Waypoint::GetElevationOrZero() des i-ten Wegpunkts der Deklaration.
    pub fn declare(&mut self, declaration: &Declaration, elevations: &[f64], env: &mut dyn Env) -> PResult<bool> {
        self.upload_mode(env)?;

        if !self.declare_inner(declaration, elevations, env)? {
            self.mode = Mode::Unknown;
            return Ok(false);
        }

        Ok(true)
    }

    // ---- Logger.cpp ----
    fn read_flight_list_inner(&mut self, flight_list: &mut RecordedFlightList, env: &mut dyn Env) -> PResult<bool> {
        env.set_progress_range(8);

        let mut i = 0u32;
        while i < 8 && !flight_list.full() {
            let mut file_list = [0u8; FILE_LIST_SIZE];
            if !upload_file_list(self.port, i, &mut file_list, env)? {
                break;
            }

            let mut j = 0u32;
            while j < 8 && !flight_list.full() {
                let f = &file_list[1 + 36 * j as usize..1 + 36 * (j as usize + 1)];
                if f[1] > 0 {
                    let mut dest = RecordedFlightInfo::new();
                    dest.date = BrokenDate { year: f[0] as u16 + 2000, month: f[1], day: f[2], day_of_week: 0 };
                    dest.start_time = BrokenTime { hour: f[3], minute: f[4], second: f[5] };
                    dest.end_time = BrokenTime { hour: f[9], minute: f[10], second: f[11] };
                    dest.cai302 = (i * 8 + j) as u8;
                    flight_list.append(dest);
                }
                j += 1;
            }

            env.set_progress_position(i);
            i += 1;
        }

        Ok(!flight_list.v.is_empty())
    }

    pub fn read_flight_list(&mut self, flight_list: &mut RecordedFlightList, env: &mut dyn Env) -> PResult<bool> {
        if !self.enable_bulk_mode(env)? {
            return Ok(false);
        }

        let r = (|| -> PResult<bool> {
            self.upload_mode(env)?;
            let success = self.read_flight_list_inner(flight_list, env)?;
            self.disable_bulk_mode(env)?;
            Ok(success)
        })();
        match r {
            Ok(v) => Ok(v),
            Err(e) => {
                self.mode = Mode::Unknown;
                let _ = self.disable_bulk_mode(env);
                Err(e)
            }
        }
    }

    /// Der Inhalt der Flugdatei (IGC-Text), None wenn das Gerät eine Antwort verweigert (Original: return false).
    fn download_flight_stream(&mut self, flight: &RecordedFlightInfo, env: &mut dyn Env) -> PResult<Option<Vec<u8>>> {
        let mut out: Vec<u8> = Vec::new();

        let mut file_ascii = [0u8; FILE_ASCII_SIZE];
        if !upload_file_ascii(self.port, flight.cai302 as u32, &mut file_ascii, env)? {
            return Ok(None);
        }

        let bytes_per_block = be16(&file_ascii[1..3]);
        let num_blocks = be16(&file_ascii[3..5]);
        env.set_progress_range(num_blocks);

        let allocated_size = 2 + bytes_per_block as usize;
        let mut allocated = vec![0u8; allocated_size];

        let mut current_block = 0u32;
        let mut valid_bytes;
        loop {
            let mut i = upload_file_data(self.port, true, &mut allocated, env)?;
            if i < 2 {
                return Ok(None);
            }

            i -= 2;

            valid_bytes = be16(&allocated[0..2]);
            if (i as u32) < valid_bytes {
                return Ok(None);
            }

            out.extend_from_slice(&allocated[2..2 + valid_bytes as usize]);

            env.set_progress_position(current_block);
            current_block += 1;
            if valid_bytes != bytes_per_block {
                break;
            }
        }

        let mut signature = [0u8; FILE_SIGNATURE_SIZE];
        if !upload_file_signature_ascii(self.port, &mut signature, env)? {
            return Ok(None);
        }

        valid_bytes = be16(&signature[0..2]);
        if valid_bytes > 201 {
            return Ok(None);
        }

        out.extend_from_slice(&signature[2..2 + valid_bytes as usize]);
        Ok(Some(out))
    }

    /// FileOutputStream/BufferedOutputStream: Zwischendatei, erst bei Erfolg (Commit) umbenannt.
    fn download_flight_inner(&mut self, flight: &RecordedFlightInfo, path: &std::path::Path, env: &mut dyn Env) -> PResult<bool> {
        let mut tmp = path.as_os_str().to_owned();
        tmp.push(".w8c.tmp");
        let tmp = std::path::PathBuf::from(tmp);
        if std::fs::File::create(&tmp).is_err() {
            return Err(runtime("system_error"));
        }
        match self.download_flight_stream(flight, env) {
            Ok(Some(igc)) => {
                let w = std::fs::write(&tmp, &igc).and_then(|_| std::fs::rename(&tmp, path));
                if w.is_err() {
                    let _ = std::fs::remove_file(&tmp);
                    return Err(runtime("system_error"));
                }
                Ok(true)
            }
            Ok(None) => {
                let _ = std::fs::remove_file(&tmp);
                Ok(false)
            }
            Err(e) => {
                let _ = std::fs::remove_file(&tmp);
                Err(e)
            }
        }
    }

    pub fn download_flight(&mut self, flight: &RecordedFlightInfo, path: &std::path::Path, env: &mut dyn Env) -> PResult<bool> {
        if !self.enable_bulk_mode(env)? {
            return Ok(false);
        }

        let r = (|| -> PResult<bool> {
            self.upload_mode(env)?;
            let success = self.download_flight_inner(flight, path, env)?;
            self.disable_bulk_mode(env)?;
            Ok(success)
        })();
        match r {
            Ok(v) => Ok(v),
            Err(e) => {
                self.mode = Mode::Unknown;
                let _ = self.disable_bulk_mode(env);
                Err(e)
            }
        }
    }

    // ---- Manage.cpp ----
    pub fn read_general_info(&mut self, data: &mut [u8; GENERAL_INFO_SIZE], env: &mut dyn Env) -> PResult<bool> {
        self.upload_mode(env)?;
        upload_general_info(self.port, data, env)
    }

    pub fn reboot(&mut self, env: &mut dyn Env) -> PResult<()> {
        self.command_mode(env)?;
        reboot(self.port, env)
    }

    pub fn power_off(&mut self, env: &mut dyn Env) -> PResult<()> {
        self.command_mode(env)?;
        power_off(self.port, env)
    }

    pub fn start_logging(&mut self, env: &mut dyn Env) -> PResult<()> {
        self.command_mode(env)?;
        start_logging(self.port, env)
    }

    pub fn stop_logging(&mut self, env: &mut dyn Env) -> PResult<()> {
        self.command_mode(env)?;
        stop_logging(self.port, env)
    }

    pub fn set_volume(&mut self, volume: u32, env: &mut dyn Env) -> PResult<()> {
        self.command_mode(env)?;
        set_volume(self.port, volume, env)
    }

    pub fn clear_points(&mut self, env: &mut dyn Env) -> PResult<()> {
        self.command_mode(env)?;
        clear_points(self.port, env)
    }

    pub fn clear_pilot(&mut self, env: &mut dyn Env) -> PResult<()> {
        self.command_mode(env)?;
        clear_pilot(self.port, env)
    }

    pub fn clear_log(&mut self, env: &mut dyn Env) -> PResult<()> {
        self.command_mode(env)?;
        clear_log(self.port, env)
    }

    pub fn read_pilot_list(&mut self, list: &mut Vec<Pilot>, active_index: &mut u32, env: &mut dyn Env) -> PResult<bool> {
        self.upload_mode(env)?;

        let mut meta = [0u8; PILOT_META_ACTIVE_SIZE];
        if !upload_pilot_meta_active(self.port, &mut meta, env)? {
            return Ok(false);
        }

        const BLOCK_COUNT: u32 = 8;

        let mut buffer = [0u8; 1024];

        if (meta[1] as usize) < PILOT_SIZE || meta[1] as usize > buffer.len() / BLOCK_COUNT as usize {
            /* weird record size */
            return Ok(false);
        }

        let count = meta[0] as u32;
        let record_size = meta[1] as u32;
        *active_index = meta[2] as u32;

        let mut i = 0u32;
        while i < count {
            let this_block = (count - i).min(BLOCK_COUNT);
            let n = upload_pilot_block(self.port, i, this_block, record_size, &mut buffer, env)?;
            if n != this_block as i32 {
                return Ok(false);
            }

            for j in 0..n as usize {
                let o = j * record_size as usize;
                let mut p: Pilot = [0u8; PILOT_SIZE];
                p.copy_from_slice(&buffer[o..o + PILOT_SIZE]);
                list.push(p);
            }
            i += BLOCK_COUNT;
        }

        Ok(true)
    }

    pub fn read_active_pilot(&mut self, pilot: &mut Pilot, env: &mut dyn Env) -> PResult<bool> {
        self.upload_mode(env)?;

        if !upload_pilot(self.port, 0, pilot, env)? {
            self.mode = Mode::Unknown;
            return Ok(false);
        }

        Ok(true)
    }

    fn write_pilot_ordinal(&mut self, ordinal: u32, pilot: &Pilot, env: &mut dyn Env) -> PResult<bool> {
        self.download_mode(env)?;

        if let Err(e) = download_pilot(self.port, pilot, ordinal, env) {
            self.mode = Mode::Unknown;
            return Err(e);
        }

        Ok(true)
    }

    pub fn write_active_pilot(&mut self, pilot: &Pilot, env: &mut dyn Env) -> PResult<bool> {
        self.write_pilot_ordinal(0, pilot, env)
    }

    pub fn write_pilot(&mut self, index: u32, pilot: &Pilot, env: &mut dyn Env) -> PResult<bool> {
        self.write_pilot_ordinal(64u32.wrapping_add(index), pilot, env)
    }

    pub fn add_pilot(&mut self, pilot: &Pilot, env: &mut dyn Env) -> PResult<bool> {
        self.write_pilot_ordinal(255, pilot, env)
    }

    pub fn read_navpoint_count(&mut self, env: &mut dyn Env) -> PResult<i32> {
        self.upload_mode(env)?;

        let mut meta = [0u8; NAVPOINT_META_SIZE];
        if !upload_navpoint_meta(self.port, &mut meta, env)? {
            self.mode = Mode::Unknown;
            return Ok(-1);
        }

        Ok(be16(&meta[0..2]) as i32)
    }

    pub fn read_navpoint(&mut self, index: u32, navpoint: &mut Navpoint, env: &mut dyn Env) -> PResult<bool> {
        self.upload_mode(env)?;

        if !upload_navpoint(self.port, index, navpoint, env)? {
            self.mode = Mode::Unknown;
            return Ok(false);
        }

        Ok(true)
    }

    pub fn write_navpoint(&mut self, id: u32, wp: &NavWaypoint, env: &mut dyn Env) -> PResult<bool> {
        self.download_mode(env)?;

        let name = to_ascii(64, &wp.name);
        let remark = to_ascii(64, &wp.comment);

        if let Err(e) = download_navpoint(
            self.port,
            &wp.location,
            wp.get_elevation_or_zero() as i32,
            id,
            wp.turn_point,
            wp.airfield,
            false,
            wp.is_landable(),
            wp.start_point,
            wp.finish_point,
            wp.home,
            false,
            wp.turn_point,
            false,
            &name,
            &remark,
            env,
        ) {
            self.mode = Mode::Unknown;
            return Err(e);
        }

        Ok(true)
    }

    pub fn close_navpoints(&mut self, env: &mut dyn Env) -> PResult<()> {
        close_navpoints(self.port, env)
    }
}

// ---- Parser.cpp ----
#[allow(clippy::manual_range_contains)] // bitgleich zu C++: NaN-Verhalten von x<a||x>b
fn read_speed_vector(line: &mut NmeaInputLine, value_r: &mut SpeedVector) -> bool {
    let mut bearing = Angle::zero();
    let mut norm = 0.0f64;

    let bearing_valid = line.read_bearing(&mut bearing);
    let norm_valid = line.read_checked_f64(&mut norm) && norm >= 0.0 && norm < 2000.0;

    if bearing_valid && norm_valid {
        value_r.bearing = bearing;
        value_r.norm = norm / 10.0;
        return true;
    }

    false
}

/// $PCAIB: Zielpunkt-Höhe und Attributwort, ohne Wirkung.
fn cai_pcaib(_line: &mut NmeaInputLine, _info: &mut NmeaInfo) -> bool {
    true
}

fn cai_pcaid(line: &mut NmeaInputLine, data: &mut NmeaInfo) -> bool {
    line.skip();

    if let Some(v) = rc_f64(line) {
        data.provide_pressure_altitude(v);
    }

    if let Some(enl) = rc_uint(line) {
        data.engine_noise_level = enl;
        let clock = data.clock;
        data.engine_noise_level_available.update(clock);
    }

    true
}

fn cai_w(line: &mut NmeaInputLine, info: &mut NmeaInfo) -> bool {
    let mut wind = SpeedVector::zero();
    if read_speed_vector(line, &mut wind) {
        info.provide_external_wind(wind.reciprocal());
    }

    line.skip_n(2);

    if let Some(v) = rc_f64(line) {
        info.provide_baro_altitude_true(v - 1000.0);
    }

    if let Some(v) = rc_f64(line) {
        let clock = info.clock;
        info.settings.provide_qnh(AtmosphericPressure::hecto_pascal(v), clock);
    }

    if let Some(v) = rc_f64(line) {
        info.provide_true_airspeed(v / 100.0);
    }

    if let Some(v) = rc_f64(line) {
        info.provide_total_energy_vario(to_sys_unit((v - 200.0) / 10.0, Unit::Knots));
    }

    line.skip_n(2);

    if let Some(i) = rc_int(line) {
        let clock = info.clock;
        info.settings.provide_mac_cready(to_sys_unit(i as f64 / 10.0, Unit::Knots), clock);
    }

    if let Some(i) = rc_int(line) {
        let clock = info.clock;
        info.settings.provide_ballast_fraction(i as f64 / 100.0, clock);
    }

    if let Some(i) = rc_int(line) {
        let clock = info.clock;
        info.settings.provide_bugs(i as f64 / 100.0, clock);
    }

    true
}

impl Device for Cai302Device<'_> {
    fn parse_nmea(&mut self, string: &[u8], info: &mut NmeaInfo) -> bool {
        if !verify_nmea_checksum(string) {
            return false;
        }

        let mut line = NmeaInputLine::new(string);

        let t = line.read_view();
        if t == b"$PCAIB" {
            cai_pcaib(&mut line, info)
        } else if t == b"$PCAID" {
            cai_pcaid(&mut line, info)
        } else if t == b"!w" {
            cai_w(&mut line, info)
        } else {
            false
        }
    }
}
