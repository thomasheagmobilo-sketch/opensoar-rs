// SPDX-License-Identifier: GPL-2.0-or-later
// Übersetzt aus OpenSoar/XCSoar (Copyright The XCSoar Project)

//! Device/Driver/LX_EOS/LXEosDeclare.cpp (+ WriteAndWaitForACK, CopyStringSpacePadded, ConvertCoord aus
//! LXEosDevice.cpp): Aufgabendeklaration an LX Eos/Era als Binärpakete (Deklaration 352 Byte, je Wendepunkt
//! eine Beobachtungszone mit 31 Byte, Wettbewerbsklasse 12 Byte).
use crate::crc8::update_crc8;
use crate::decl::{Declaration, Shape};
use crate::port::{Env, PResult, Port, MS};
use math_core::constants::DEG_TO_RAD;

const COMMUNICATION_TIMEOUT: i64 = 3000 * MS;
const ACK: u8 = 0x06;

/// LXEosDevice::WriteAndWaitForACK
pub fn write_and_wait_for_ack(port: &mut dyn Port, message: &[u8], env: &mut dyn Env) -> PResult<()> {
    port.full_flush(env, 50 * MS, 200 * MS)?;
    port.full_write(message, env, COMMUNICATION_TIMEOUT)?;
    port.wait_for_byte(ACK, env, COMMUNICATION_TIMEOUT)
}

/// LXEosDevice::CopyStringSpacePadded: `len - 1` Zeichen, nach dem NUL der Quelle Leerzeichen, zuletzt NUL.
pub fn copy_string_space_padded(src: &[u8], len: usize) -> Vec<u8> {
    let mut dest = Vec::with_capacity(len);
    let mut end_reached = false;
    for i in 0..len - 1 {
        if !end_reached && (i >= src.len() || src[i] == 0) {
            end_reached = true;
        }
        dest.push(if end_reached { b' ' } else { src[i] });
    }
    dest.push(0);
    dest
}

/// LXEosDevice::ConvertCoord: Grad * 60000 als int32, big-endian.
fn convert_coord(degrees: f64) -> [u8; 4] {
    ((degrees * 60000.0) as i32).to_be_bytes()
}

fn float_le(deg: f64) -> [u8; 4] {
    ((DEG_TO_RAD * deg) as f32).to_le_bytes()
}

/// LXEosDevice::Declare (ohne `home`, im Original unbenutzt). Jede Ausnahme wird zu `false`.
pub fn declare(port: &mut dyn Port, declaration: &Declaration, env: &mut dyn Env) -> bool {
    // Declaration can have maximum 12 items, including takeoff and landing
    if declaration.size() < 2 || declaration.size() > 10 {
        return false;
    }
    port.stop_rx_thread();
    env.set_progress_range(declaration.size() as u32 + 2);
    let r: PResult<()> = (|| {
        send_declaration(port, declaration, env)?;
        env.set_progress_position(1);
        for tp in 1..=declaration.size() {
            send_obs_zone(port, tp, declaration, env)?;
            env.set_progress_position(tp as u32 + 1);
        }
        send_competition_class(port, env)?;
        env.set_progress_position(declaration.size() as u32 + 2);
        Ok(())
    })();
    if r.is_err() {
        return false;
    }
    port.start_rx_thread();
    true
}

fn send_declaration(port: &mut dyn Port, declaration: &Declaration, env: &mut dyn Env) -> PResult<()> {
    let n = declaration.size();
    let mut d = vec![0u8; 352];
    d[0] = 0x02; // syn
    d[1] = 0xCA; // cmd
    d[5..24].copy_from_slice(&copy_string_space_padded(&declaration.pilot_name, 19));
    d[24..36].copy_from_slice(&copy_string_space_padded(&declaration.aircraft_type, 12));
    d[36..44].copy_from_slice(&copy_string_space_padded(&declaration.aircraft_registration, 8));
    d[44..48].copy_from_slice(&copy_string_space_padded(&declaration.competition_id, 4));
    d[48] = 0; // Klasse Standard
    d[134] = (n - 2) as u8; // num_of_tp
    let (prg, lon, lat, name) = (135usize, 147usize, 195usize, 243usize);
    let mut set = |i: usize, p: u8, la: [u8; 4], lo: [u8; 4], nm: Vec<u8>| {
        d[prg + i] = p;
        d[lat + 4 * i..lat + 4 * i + 4].copy_from_slice(&la);
        d[lon + 4 * i..lon + 4 * i + 4].copy_from_slice(&lo);
        d[name + 9 * i..name + 9 * i + 9].copy_from_slice(&nm);
    };
    // Takeoff
    set(0, 3, [0; 4], [0; 4], copy_string_space_padded(b"TAKEOFF", 9));
    for i in 1..=n {
        let loc = declaration.get_location(i - 1);
        set(
            i,
            1,
            convert_coord(loc.latitude.degrees_value()),
            convert_coord(loc.longitude.degrees_value()),
            copy_string_space_padded(declaration.get_name(i - 1), 9),
        );
    }
    // Landing (Eos ignoriert den Namen, siehe Original)
    set(n + 1, 2, [0; 4], [0; 4], copy_string_space_padded(b"LANDING", 9));
    for i in n + 2..12 {
        set(i, 0, [0; 4], [0; 4], vec![0; 9]);
    }
    // CRC nur über die Datenbytes (ohne SYN und CMD), Startwert 0xFF
    d[351] = update_crc8(&d[2..351], 0xFF);
    write_and_wait_for_ack(port, &d, env)
}

fn send_obs_zone(port: &mut dyn Port, tp_nr: usize, declaration: &Declaration, env: &mut dyn Env) -> PResult<()> {
    // (Die Prüfung "Invalid TP number" des Originals ist von Declare aus unerreichbar.)
    let n = declaration.size();
    let tp = &declaration.turnpoints[tp_nr - 1];
    let mut d = [0u8; 31];
    d[0] = 0x02;
    d[1] = 0xF4;
    d[2] = tp_nr as u8;
    d[3] = if tp_nr == 1 {
        2 // Next
    } else if tp_nr == n {
        3 // Previous
    } else {
        0 // Symmetric
    };
    d[4] = 1; // bAutoNext
    d[5] = (tp.shape == Shape::Line) as u8;
    let a1;
    let (mut a2, mut r2) = ([0u8; 4], 0u32);
    match tp.shape {
        Shape::Line => a1 = float_le(90.0),
        Shape::Cylinder => a1 = float_le(180.0),
        Shape::DaecKeyhole => {
            a1 = float_le(45.0);
            a2 = float_le(180.0);
            r2 = 500;
        }
        Shape::Sector => a1 = float_le(45.0),
    }
    d[6..10].copy_from_slice(&a1);
    d[10..14].copy_from_slice(&a2);
    // fA21 bleibt 0
    d[18..22].copy_from_slice(&tp.radius.to_le_bytes());
    d[22..26].copy_from_slice(&r2.to_le_bytes());
    d[26..30].copy_from_slice(&(tp.waypoint.elevation.unwrap_or(0.0) as f32).to_le_bytes());
    // CRC über alle Bytes (mit SYN und CMD), Startwert 0x44
    d[30] = update_crc8(&d[..30], 0x44);
    write_and_wait_for_ack(port, &d, env)
}

fn send_competition_class(port: &mut dyn Port, env: &mut dyn Env) -> PResult<()> {
    let mut d = [0u8; 12];
    d[0] = 0x02;
    d[1] = 0xD0;
    d[2..11].copy_from_slice(&copy_string_space_padded(b"", 9));
    d[11] = update_crc8(&d[2..11], 0xFF);
    write_and_wait_for_ack(port, &d, env)
}

/// LXEosRegister.cpp: DeviceRegister lx_eos_driver (Name, Anzeigename, Flags).
pub const NAME: &str = "LxEos";
pub const DISPLAY_NAME: &str = "Lx Eos / Era";
/// RECEIVE_SETTINGS (0x80) | SEND_SETTINGS (0x100) | DECLARE (0x2) | LOGGER (0x4)
pub const FLAGS: u32 = 0x80 | 0x100 | 0x2 | 0x4;

#[cfg(test)]
mod register_tests {
    use super::*;
    #[test]
    fn register_eintrag() {
        assert_eq!(NAME, "LxEos");
        assert_eq!(DISPLAY_NAME, "Lx Eos / Era");
        assert_eq!(FLAGS, 0x186);
    }
}
