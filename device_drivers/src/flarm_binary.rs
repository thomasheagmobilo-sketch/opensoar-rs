// SPDX-License-Identifier: GPL-2.0-or-later
// Übersetzt aus OpenSoar/XCSoar (Copyright The XCSoar Project)

//! Device/Driver/FLARM/BinaryProtocol.hpp/.cpp und CRC16.cpp: Rahmenformat, Escape-Kodierung,
//! Senden/Empfangen mit Escape, Warten auf ACK/NACK, Ping und Reset.

use crate::crc16::update_crc16_ccitt;
use crate::flarm::FlarmDevice;
use crate::port::*;

pub const START_FRAME: u8 = 0x73;
pub const ESCAPE: u8 = 0x78;
pub const ESCAPE_ESCAPE: u8 = 0x55;
pub const ESCAPE_START: u8 = 0x31;

/// enum class MessageType : uint8_t (jeder Wert kann im Rahmenkopf vorkommen).
pub type MessageType = u8;
pub const MT_ERROR: MessageType = 0x00;
pub const MT_ACK: MessageType = 0xA0;
pub const MT_NACK: MessageType = 0xB7;
pub const MT_PING: MessageType = 0x01;
pub const MT_EXIT: MessageType = 0x12;
pub const MT_SELECTRECORD: MessageType = 0x20;
pub const MT_GETRECORDINFO: MessageType = 0x21;
pub const MT_GETIGCDATA: MessageType = 0x22;

/// struct FrameHeader (8 Byte, gepackt, Little Endian).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct FrameHeader {
    pub length: u16,
    pub version: u8,
    pub sequence_number: u16,
    pub msg_type: u8,
    pub crc: u16,
}

impl FrameHeader {
    pub fn to_bytes(&self) -> [u8; 8] {
        let l = self.length.to_le_bytes();
        let s = self.sequence_number.to_le_bytes();
        let c = self.crc.to_le_bytes();
        [l[0], l[1], self.version, s[0], s[1], self.msg_type, c[0], c[1]]
    }

    pub fn from_bytes(b: &[u8; 8]) -> Self {
        Self {
            length: u16::from_le_bytes([b[0], b[1]]),
            version: b[2],
            sequence_number: u16::from_le_bytes([b[3], b[4]]),
            msg_type: b[5],
            crc: u16::from_le_bytes([b[6], b[7]]),
        }
    }
}

/// FLARM::CalculateCRC: CRC16-CCITT über die ersten 6 Kopfbytes und die Nutzdaten.
pub fn calculate_crc(header: &FrameHeader, payload: &[u8]) -> u16 {
    let hb = header.to_bytes();
    let crc = update_crc16_ccitt(&hb[..6], 0);
    update_crc16_ccitt(payload, crc)
}

/// FLARM::PrepareFrameHeader(unsigned sequence_number, ...): Länge und Folgenummer werden auf 16 Bit gekürzt.
pub fn prepare_frame_header_seq(sequence_number: u32, message_type: MessageType, payload: &[u8]) -> FrameHeader {
    let mut header = FrameHeader {
        length: (8 + payload.len()) as u16,
        version: 0,
        sequence_number: sequence_number as u16,
        msg_type: message_type,
        crc: 0,
    };
    header.crc = calculate_crc(&header, payload);
    header
}

/// FLARM::SendEscaped
pub fn send_escaped(port: &mut dyn Port, src: &[u8], env: &mut dyn Env, timeout_d: i64) -> PResult<()> {
    let timeout = TimeoutClock::new(timeout_d);
    let mut p = 0usize;
    loop {
        let special = src[p..]
            .iter()
            .position(|&b| b == START_FRAME || b == ESCAPE)
            .map_or(src.len(), |i| p + i);
        if special != p {
            port.full_write(&src[p..special], env, timeout.remaining_or_zero())?;
            p = special;
        }
        if p == src.len() {
            break;
        }
        if src[p] == START_FRAME {
            port.write_byte(ESCAPE)?;
            port.write_byte(ESCAPE_START)?;
        } else {
            port.write_byte(ESCAPE)?;
            port.write_byte(ESCAPE_ESCAPE)?;
        }
        p += 1;
    }
    Ok(())
}

/// ReceiveSomeUnescape: Ergebnis `None` = unbekannte Escape-Folge (nullptr), sonst die neue Endposition.
fn receive_some_unescape(
    port: &mut dyn Port,
    dest: &mut [u8],
    env: &mut dyn Env,
    timeout: TimeoutClock,
) -> PResult<Option<usize>> {
    let nbytes = port.wait_and_read_clock(dest, env, timeout)?;
    let mut p = 0usize;
    let mut src = 0usize;
    while src != nbytes {
        if dest[src] == ESCAPE {
            src += 1;
            let ch;
            if src == nbytes {
                port.wait_read(env, timeout.remaining_or_zero())?;
                ch = port.read_byte()?;
            } else {
                ch = dest[src];
                src += 1;
            }
            if ch == ESCAPE_START {
                dest[p] = START_FRAME;
                p += 1;
            } else if ch == ESCAPE_ESCAPE {
                dest[p] = ESCAPE;
                p += 1;
            } else {
                return Ok(None);
            }
        } else {
            dest[p] = dest[src];
            p += 1;
            src += 1;
        }
    }
    Ok(Some(p))
}

/// FLARM::ReceiveEscaped
pub fn receive_escaped(port: &mut dyn Port, dest: &mut [u8], env: &mut dyn Env, timeout_d: i64) -> PResult<bool> {
    let timeout = TimeoutClock::new(timeout_d);
    let mut p = 0usize;
    while p < dest.len() {
        match receive_some_unescape(port, &mut dest[p..], env, timeout)? {
            None => return Ok(false),
            Some(n) => p += n,
        }
    }
    Ok(true)
}

impl FlarmDevice<'_> {
    pub(crate) fn send_start_byte(&mut self) -> PResult<()> {
        self.port.write_byte(START_FRAME)
    }

    fn wait_for_start_byte(&mut self, env: &mut dyn Env, timeout: i64) -> PResult<()> {
        self.port.wait_for_byte(START_FRAME, env, timeout)
    }

    pub(crate) fn prepare_frame_header(&mut self, message_type: MessageType, payload: &[u8]) -> FrameHeader {
        let seq = self.sequence_number;
        self.sequence_number = self.sequence_number.wrapping_add(1);
        prepare_frame_header_seq(seq as u32, message_type, payload)
    }

    pub(crate) fn send_frame_header(&mut self, header: &FrameHeader, env: &mut dyn Env, timeout: i64) -> PResult<()> {
        send_escaped(self.port, &header.to_bytes(), env, timeout)
    }

    pub(crate) fn send_escaped(&mut self, src: &[u8], env: &mut dyn Env, timeout: i64) -> PResult<()> {
        send_escaped(self.port, src, env, timeout)
    }

    fn receive_frame_header(&mut self, env: &mut dyn Env, timeout: i64) -> PResult<Option<FrameHeader>> {
        let mut b = [0u8; 8];
        if receive_escaped(self.port, &mut b, env, timeout)? {
            Ok(Some(FrameHeader::from_bytes(&b)))
        } else {
            Ok(None)
        }
    }

    /// WaitForACKOrNACK mit Nutzdaten. `data` verhält sich wie AllocatedArray (GrowDiscard: wächst nur);
    /// `length` behält den letzten gesetzten Wert (Ausgabeparameter).
    pub(crate) fn wait_for_ack_or_nack_data(
        &mut self,
        sequence_number: u16,
        data: &mut Vec<u8>,
        length: &mut u16,
        env: &mut dyn Env,
        timeout_d: i64,
    ) -> PResult<MessageType> {
        let timeout = TimeoutClock::new(timeout_d);
        while !timeout.has_expired() {
            self.wait_for_start_byte(env, timeout.remaining_or_zero())?;
            let header = match self.receive_frame_header(env, timeout.remaining_or_zero())? {
                None => continue,
                Some(h) => h,
            };
            *length = header.length;
            if *length <= 8 {
                continue;
            }
            *length -= 8;
            let len = *length as usize;
            if len > data.len() {
                *data = vec![0u8; len];
            }
            if !receive_escaped(self.port, &mut data[..len], env, timeout.remaining_or_zero())? {
                continue;
            }
            if header.crc != calculate_crc(&header, &data[..len]) {
                continue;
            }
            if header.msg_type != MT_ACK && header.msg_type != MT_NACK {
                continue;
            }
            if *length < 2 {
                continue;
            }
            if u16::from_le_bytes([data[0], data[1]]) == sequence_number {
                return Ok(header.msg_type);
            }
        }
        Ok(MT_ERROR)
    }

    pub(crate) fn wait_for_ack_or_nack(&mut self, sequence_number: u16, env: &mut dyn Env, timeout: i64) -> PResult<MessageType> {
        let mut data: Vec<u8> = Vec::new();
        let mut length = 0u16;
        self.wait_for_ack_or_nack_data(sequence_number, &mut data, &mut length, env, timeout)
    }

    pub(crate) fn wait_for_ack(&mut self, sequence_number: u16, env: &mut dyn Env, timeout: i64) -> PResult<bool> {
        Ok(self.wait_for_ack_or_nack(sequence_number, env, timeout)? == MT_ACK)
    }

    /// FlarmDevice::BinaryPing: `DeviceTimeout` ergibt false, andere Ausnahmen laufen weiter.
    pub fn binary_ping(&mut self, env: &mut dyn Env, timeout_d: i64) -> PResult<bool> {
        match self.binary_ping_inner(env, timeout_d) {
            Err(PortError::Timeout(_)) => Ok(false),
            other => other,
        }
    }

    fn binary_ping_inner(&mut self, env: &mut dyn Env, timeout_d: i64) -> PResult<bool> {
        let timeout = TimeoutClock::new(timeout_d);
        let header = self.prepare_frame_header(MT_PING, &[]);
        self.send_start_byte()?;
        self.send_frame_header(&header, env, timeout.remaining_or_zero())?;
        self.wait_for_ack(header.sequence_number, env, timeout.remaining_or_zero())
    }

    /// FlarmDevice::BinaryReset
    pub fn binary_reset(&mut self, env: &mut dyn Env, timeout_d: i64) -> PResult<()> {
        let timeout = TimeoutClock::new(timeout_d);
        let header = self.prepare_frame_header(MT_EXIT, &[]);
        self.send_start_byte()?;
        self.send_frame_header(&header, env, timeout.remaining_or_zero())
    }
}
