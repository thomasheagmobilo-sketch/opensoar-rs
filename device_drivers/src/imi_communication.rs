// SPDX-License-Identifier: GPL-2.0-or-later
// Übersetzt aus OpenSoar/XCSoar (Copyright The XCSoar Project)

//! Device/Driver/IMI/Protocol/Communication.hpp/.cpp
//! `_serialNumber` (globale Variable in Protocol.cpp) und die IGC-Statics liegen in `ImiCtx`.

use crate::crc16::update_crc16_ccitt;
use crate::imi_igc::IgcState;
use crate::imi_message_parser::MessageParser;
use crate::imi_types::*;
use crate::port::*;

pub struct ImiCtx {
    pub serial_number: u16,
    pub igc: IgcState,
}

impl ImiCtx {
    #[allow(clippy::new_without_default)] // API 1:1 zu C++-Konstruktor
    pub fn new() -> Self {
        Self { serial_number: 0, igc: IgcState::new() }
    }
}

#[allow(clippy::too_many_arguments)] // API 1:1 zu C++-Signatur
pub fn send(
    ctx: &ImiCtx,
    port: &mut dyn Port,
    env: &mut dyn Env,
    msg_id: u8,
    payload: &[u8],
    parameter1: u8,
    parameter2: u16,
    parameter3: u16,
) -> PResult<()> {
    port.full_write(&[IMICOMM_SYNC_CHAR1, IMICOMM_SYNC_CHAR2], env, SEC)?;

    let mut header = [0u8; 10];
    wr16(&mut header, 0, ctx.serial_number);
    header[2] = msg_id;
    header[3] = parameter1;
    wr16(&mut header, 4, parameter2);
    wr16(&mut header, 6, parameter3);
    wr16(&mut header, 8, payload.len() as u16);

    let mut crc: u16 = 0xffff;
    crc = update_crc16_ccitt(&header, crc);
    port.full_write(&header, env, SEC)?;

    if !payload.is_empty() {
        port.full_write(payload, env, 2 * SEC)?;
        crc = update_crc16_ccitt(payload, crc);
    }

    // ToBE16: High-Byte zuerst
    let be = [(crc >> 8) as u8, crc as u8];
    port.full_write(&be, env, SEC)
}

/// Original: `sizeof(IMI::IMICOMM_MSG_HEADER_SIZE)` ist die Größe des size_t-Wertes, also 8 (nicht 12).
pub fn calc_payload_timeout(payload_size: usize, baud_rate: u32) -> i64 {
    let baud_rate: u64 = if baud_rate == 0 { 9600 } else { baud_rate as u64 };
    let ms: u64 = 10000u64.wrapping_mul(payload_size as u64 + 8 + 10) / baud_rate;
    (ms as i64) * MS
}

pub fn receive(
    port: &mut dyn Port,
    env: &mut dyn Env,
    extra_timeout: i64,
    expected_payload_size: u32,
) -> PResult<TMsg> {
    let mut expected = expected_payload_size;
    if expected as usize > COMM_MAX_PAYLOAD_SIZE {
        expected = COMM_MAX_PAYLOAD_SIZE as u32;
    }
    let payload_timeout = calc_payload_timeout(expected as usize, port.get_baudrate());
    let timeout = TimeoutClock::new(extra_timeout + payload_timeout);

    let mut mp = MessageParser::new();
    loop {
        let mut buffer = [0u8; 64];
        let bytes_read = port.wait_and_read_clock(&mut buffer, env, timeout)?;
        if let Some(msg) = mp.parse(&buffer[..bytes_read]) {
            return Ok(msg);
        }
    }
}

#[allow(clippy::too_many_arguments)] // API 1:1 zu C++-Signatur
pub fn send_ret(
    ctx: &ImiCtx,
    port: &mut dyn Port,
    env: &mut dyn Env,
    msg_id: u8,
    payload: &[u8],
    re_msg_id: u8,
    ret_payload_size: u16,
    parameter1: u8,
    parameter2: u16,
    parameter3: u16,
    extra_timeout: i64,
    retry: i32,
) -> PResult<TMsg> {
    let extra_timeout = extra_timeout + calc_payload_timeout(payload.len(), port.get_baudrate());
    let mut retry = retry;
    loop {
        send(ctx, port, env, msg_id, payload, parameter1, parameter2, parameter3)?;
        match receive(port, env, extra_timeout, ret_payload_size as u32) {
            Ok(msg) => {
                if msg.msg_id == re_msg_id && (ret_payload_size == 0xFFFF || msg.payload_size == ret_payload_size) {
                    return Ok(msg);
                }
            }
            Err(PortError::Timeout(m)) => {
                let r = retry;
                retry -= 1;
                if r == 0 {
                    return Err(PortError::Timeout(m));
                }
            }
            Err(e) => return Err(e),
        }
    }
}

fn rle_decompress(dest: &mut [u8], src: &[u8], size: u32, dest_size: u32) -> bool {
    let mut size = size;
    let mut dest_size = dest_size;
    if size > dest_size {
        return false;
    }
    if size == dest_size {
        dest[..size as usize].copy_from_slice(&src[..size as usize]);
        return true;
    }
    let mut s = 0usize;
    let mut d = 0usize;
    while size != 0 {
        size -= 1;
        let b = src[s];
        s += 1;
        let t = dest_size;
        dest_size = dest_size.wrapping_sub(1);
        if t == 0 {
            return false;
        }
        dest[d] = b;
        d += 1;
        if b == 0 || b == 0xFF {
            // Original liest `*src++` vor der Längenprüfung; Lesen hinter dem Payload ist harmlos
            // (liest dort die CRC-Bytes), das Ergebnis ist bei size==0 immer `false`.
            let t2 = size;
            size = size.wrapping_sub(1);
            if t2 == 0 {
                return false;
            }
            let mut count = src[s] as u32;
            s += 1;
            while count != 0 {
                count -= 1;
                let t3 = dest_size;
                dest_size = dest_size.wrapping_sub(1);
                if t3 == 0 {
                    return false;
                }
                dest[d] = b;
                d += 1;
            }
        }
    }
    dest_size == 0
}

pub fn flash_read(
    ctx: &ImiCtx,
    port: &mut dyn Port,
    buffer: &mut [u8],
    address: u32,
    size: u32,
    env: &mut dyn Env,
) -> PResult<bool> {
    if size == 0 {
        return Ok(true);
    }
    let msg = send_ret(
        ctx,
        port,
        env,
        MSG_FLASH,
        &[],
        MSG_FLASH,
        0xFFFF,
        imicomm_bigparam1(address),
        imicomm_bigparam2(address) as u16,
        size as u16,
        3 * SEC,
        2,
    )?;
    if size != msg.parameter3 as u32 {
        return Err(runtime("Wrong FLASH result size"));
    }
    if !rle_decompress(buffer, &msg.payload, msg.payload_size as u32, size) {
        return Err(runtime("RLE decompression error"));
    }
    Ok(true)
}
