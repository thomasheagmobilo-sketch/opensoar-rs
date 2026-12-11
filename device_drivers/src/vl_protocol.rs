// SPDX-License-Identifier: GPL-2.0-or-later
// Übersetzt aus OpenSoar/XCSoar (Copyright The XCSoar Project)

//! Device/Driver/Volkslogger/Protocol.hpp/.cpp

use crate::crc16::{update_crc16_ccitt, update_crc16_ccitt_byte};
use crate::port::*;

pub const STX: u8 = 0x02;
pub const ETX: u8 = 0x03;
pub const ENQ: u8 = 0x05;
pub const ACK: u8 = 0x06;
pub const DLE: u8 = 0x10;
pub const NAK: u8 = 0x15;
pub const CAN: u8 = 0x18;

pub const CMD_INF: u8 = 0x00;
pub const CMD_DIR: u8 = 0x01;
pub const CMD_GFL: u8 = 0x02;
pub const CMD_GFS: u8 = 0x03;
pub const CMD_RDB: u8 = 0x04;
pub const CMD_WPR: u8 = 0x05;
pub const CMD_CFL: u8 = 0x06;
pub const CMD_PDB: u8 = 0x07;
pub const CMD_SIG: u8 = 0x08;
pub const CMD_ERO: u8 = 0x09;
pub const CMD_RST: u8 = 0x0c;

pub fn reset_n(port: &mut dyn Port, env: &mut dyn Env, n: u32) -> PResult<()> {
    let mut n = n;
    while n > 0 {
        n -= 1;
        port.write_byte(CAN)?;
        env.sleep(2 * MS);
    }
    Ok(())
}

pub fn handshake(port: &mut dyn Port, env: &mut dyn Env, timeout_d: i64) -> PResult<()> {
    let timeout = TimeoutClock::new(timeout_d);
    loop {
        port.write_byte(b'R')?;
        let mut remaining = timeout.remaining_signed();
        if remaining < 0 {
            return Err(self::timeout("Handshake timeout"));
        }
        if remaining > 500 * MS {
            remaining = 500 * MS;
        }
        match port.wait_for_byte(b'L', env, remaining) {
            Ok(()) => break,
            Err(PortError::Timeout(_)) => {}
            Err(e) => return Err(e),
        }
    }
    let mut count = 1u32;
    loop {
        let remaining = timeout.remaining_signed();
        if remaining < 0 {
            return Err(self::timeout("Handshake timeout"));
        }
        port.wait_for_byte(b'L', env, remaining)?;
        count += 1;
        if count >= 4 {
            return Ok(());
        }
    }
}

pub fn connect(port: &mut dyn Port, env: &mut dyn Env, timeout_d: i64) -> PResult<()> {
    reset_n(port, env, 10)?;
    handshake(port, env, timeout_d)
}

pub fn connect_and_flush(port: &mut dyn Port, env: &mut dyn Env, timeout_d: i64) -> PResult<()> {
    port.flush();
    connect(port, env, timeout_d)?;
    port.full_flush(env, 50 * MS, 300 * MS)
}

fn send_with_crc(port: &mut dyn Port, src: &[u8], env: &mut dyn Env) -> PResult<()> {
    port.full_write(src, env, 2 * SEC)?;
    let crc16 = update_crc16_ccitt(src, 0);
    port.write_byte((crc16 >> 8) as u8)?;
    port.write_byte((crc16 & 0xff) as u8)
}

pub fn send_command(port: &mut dyn Port, env: &mut dyn Env, cmd: u8, param1: u8, param2: u8) -> PResult<bool> {
    port.full_flush(env, 20 * MS, 100 * MS)?;
    reset_n(port, env, 6)?;
    let cmdarray = [cmd, param1, param2, 0, 0, 0, 0, 0];
    port.write_byte(ENQ)?;
    env.sleep(2 * MS);
    send_with_crc(port, &cmdarray, env)?;
    port.wait_read(env, 4 * SEC)?;
    Ok(port.read_byte()? == 0)
}

/// Reset(port, env) ohne n: SendCommand(RST) == 0 (Original vergleicht bool mit 0, also "Befehl fehlgeschlagen")
pub fn reset(port: &mut dyn Port, env: &mut dyn Env) -> PResult<bool> {
    Ok(!send_command(port, env, CMD_RST, 0, 0)?)
}

fn get_baud_rate_index(baud_rate: u32) -> i32 {
    match baud_rate {
        9600 => 1,
        19200 => 2,
        38400 => 3,
        57600 => 4,
        115200 => 5,
        _ => -1,
    }
}

pub fn send_command_switch_baud_rate(
    port: &mut dyn Port,
    env: &mut dyn Env,
    cmd: u8,
    param1: u8,
    baud_rate: u32,
) -> PResult<bool> {
    let idx = get_baud_rate_index(baud_rate);
    if idx < 0 {
        return Ok(false);
    }
    if !send_command(port, env, cmd, param1, idx as u8)? {
        return Ok(false);
    }
    port.set_baudrate(baud_rate);
    Ok(true)
}

pub fn wait_for_ack(port: &mut dyn Port, env: &mut dyn Env) -> PResult<()> {
    port.wait_for_byte(ACK, env, 30 * SEC)
}

/// ReadBulk: füllt `buffer[..max_length]` zuerst mit 0xff. Rückgabe wie im Original (-1, 0, Länge ohne CRC).
pub fn read_bulk(
    port: &mut dyn Port,
    env: &mut dyn Env,
    buffer: &mut [u8],
    max_length: usize,
    timeout_firstchar: i64,
) -> PResult<i32> {
    let mut nbytes: u32 = 0;
    let mut dle_r = false;
    let mut crc16: u16 = 0;
    let mut start = false;
    let mut ende = false;
    for b in &mut buffer[..max_length] {
        *b = 0xff;
    }
    let mut p = 0usize;
    const TIMEOUT_NORMAL: i64 = 2 * SEC;
    let timeout_firstchar = if timeout_firstchar == 0 { TIMEOUT_NORMAL } else { timeout_firstchar };

    macro_rules! store {
        ($ch:expr) => {
            if (nbytes as usize) < max_length {
                buffer[p] = $ch;
                p += 1;
            }
            nbytes = nbytes.wrapping_add(1);
            crc16 = update_crc16_ccitt_byte($ch, crc16);
        };
    }

    while !ende {
        port.write_byte(ACK)?;
        let timeout = if start { TIMEOUT_NORMAL } else { timeout_firstchar };
        port.wait_read(env, timeout)?;
        let ch = port.read_byte()?;
        match ch {
            DLE => {
                if !dle_r {
                    dle_r = true;
                } else {
                    dle_r = false;
                    if start {
                        store!(ch);
                    }
                }
            }
            ETX => {
                if !dle_r {
                    if start {
                        store!(ch);
                    }
                } else if start {
                    ende = true;
                    dle_r = false;
                }
            }
            STX => {
                if !dle_r {
                    if start {
                        store!(ch);
                    }
                } else {
                    start = true;
                    dle_r = false;
                    crc16 = 0;
                }
            }
            _ => {
                if start {
                    store!(ch);
                }
            }
        }
    }
    env.sleep(100 * MS);
    if crc16 != 0 {
        return Ok(-1);
    }
    if nbytes < 2 {
        return Ok(0);
    }
    Ok((nbytes - 2) as i32)
}

pub fn write_bulk(port: &mut dyn Port, env: &mut dyn Env, buffer: &[u8]) -> PResult<()> {
    let length = buffer.len();
    env.set_progress_range(length as u32);
    let mut crc16: u16 = 0;
    let mut p = 0usize;
    while p < length {
        let mut n = length - p;
        if n > 400 {
            n = 400;
        }
        n = port.write(&buffer[p..p + n])?;
        crc16 = update_crc16_ccitt(&buffer[p..p + n], crc16);
        p += n;
        env.set_progress_position(p as u32);
        env.sleep(100 * MS);
    }
    port.write_byte((crc16 >> 8) as u8)?;
    port.write_byte((crc16 & 0xff) as u8)
}

pub fn send_command_read_bulk(
    port: &mut dyn Port,
    env: &mut dyn Env,
    cmd: u8,
    buffer: &mut [u8],
    max_length: usize,
    timeout_firstchar: i64,
) -> PResult<i32> {
    if send_command(port, env, cmd, 0, 0)? {
        read_bulk(port, env, buffer, max_length, timeout_firstchar)
    } else {
        Ok(-1)
    }
}

#[allow(clippy::too_many_arguments)] // API 1:1 zu C++-Signatur
pub fn send_command_read_bulk_baud(
    port: &mut dyn Port,
    baud_rate: u32,
    env: &mut dyn Env,
    cmd: u8,
    param1: u8,
    buffer: &mut [u8],
    max_length: usize,
    timeout_firstchar: i64,
) -> PResult<i32> {
    let old_baud_rate = port.get_baudrate();
    if old_baud_rate != 0 {
        if !send_command_switch_baud_rate(port, env, cmd, param1, baud_rate)? {
            return Ok(-1);
        }
        env.sleep(300 * MS);
    } else if !send_command(port, env, cmd, param1, 0)? {
        return Ok(-1);
    }
    let nbytes = read_bulk(port, env, buffer, max_length, timeout_firstchar)?;
    if old_baud_rate != 0 {
        port.set_baudrate(old_baud_rate);
    }
    Ok(nbytes)
}

pub fn send_command_write_bulk(port: &mut dyn Port, env: &mut dyn Env, cmd: u8, data: &[u8]) -> PResult<bool> {
    if !send_command(port, env, cmd, 0, 0)? {
        return Ok(false);
    }
    wait_for_ack(port, env)?;
    env.sleep(100 * MS);
    write_bulk(port, env, data)?;
    wait_for_ack(port, env)?;
    Ok(true)
}

pub fn read_info(port: &mut dyn Port, env: &mut dyn Env, buffer: &mut [u8], max_length: usize) -> PResult<i32> {
    send_command_read_bulk(port, env, CMD_INF, buffer, max_length, 0)
}

pub fn read_database(
    port: &mut dyn Port,
    baud_rate: u32,
    env: &mut dyn Env,
    buffer: &mut [u8],
    max_length: usize,
) -> PResult<i32> {
    send_command_read_bulk_baud(port, baud_rate, env, CMD_RDB, 0, buffer, max_length, 0)
}

pub fn write_database(port: &mut dyn Port, env: &mut dyn Env, buffer: &[u8]) -> PResult<bool> {
    send_command_write_bulk(port, env, CMD_PDB, buffer)
}

pub fn read_flight_list(port: &mut dyn Port, env: &mut dyn Env, buffer: &mut [u8], max_length: usize) -> PResult<i32> {
    send_command_read_bulk(port, env, CMD_DIR, buffer, max_length, 0)
}

pub fn read_flight(
    port: &mut dyn Port,
    databaud: u32,
    env: &mut dyn Env,
    flightnr: u32,
    secmode: bool,
    buffer: &mut [u8],
    buffersize: usize,
) -> PResult<usize> {
    let cmd = if secmode { CMD_GFS } else { CMD_GFL };
    let timeout_firstchar = 600 * SEC;
    let groesse = send_command_read_bulk_baud(
        port, databaud, env, cmd, flightnr as u8, buffer, buffersize, timeout_firstchar,
    )?;
    if groesse <= 0 {
        return Ok(0);
    }
    env.sleep(300 * MS);
    let g = groesse as usize;
    // Abweichung vom Original (w32): meldet das Gerät mehr Bytes als der Puffer fasst, läuft dort
    // `buffersize - g` über und die Signatur wird hinter den Puffer geschrieben (undefiniert).
    if g > buffersize {
        return Ok(0);
    }
    let sgr = send_command_read_bulk(port, env, CMD_SIG, &mut buffer[g..], buffersize - g, 0)?;
    if sgr <= 0 {
        return Ok(0);
    }
    Ok(g + sgr as usize)
}

pub fn read_all_flights(
    port: &mut dyn Port,
    baud_rate: u32,
    env: &mut dyn Env,
    buffer: &mut [u8],
    max_length: usize,
) -> PResult<i32> {
    send_command_read_bulk_baud(port, baud_rate, env, CMD_ERO, 0, buffer, max_length, 0)
}
