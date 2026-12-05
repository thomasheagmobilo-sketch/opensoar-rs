// SPDX-License-Identifier: GPL-2.0-or-later
// Übersetzt aus OpenSoar/XCSoar (Copyright The XCSoar Project)

//! Device/Driver/IMI/Protocol/MessageParser.hpp/.cpp

use crate::imi_checksum::crc16_checksum;
use crate::imi_types::*;

#[derive(PartialEq, Eq, Clone, Copy)]
enum State {
    NotSync,
    CommMsg,
}

pub struct MessageParser {
    state: State,
    buffer: [u8; SIZEOF_TMSG],
    buffer_pos: u32,
    bytes_left: u32,
}

impl MessageParser {
    #[allow(clippy::new_without_default)] // API 1:1 zu C++-Konstruktor
    pub fn new() -> Self {
        // das Original lässt den Puffer unbelegt; hier Nullen (Reste hinter payload_size sind nie ausgewertet)
        Self { state: State::NotSync, buffer: [0u8; SIZEOF_TMSG], buffer_pos: 0, bytes_left: 0 }
    }

    pub fn reset(&mut self) {
        self.bytes_left = 0;
        self.buffer_pos = 0;
        self.state = State::NotSync;
    }

    fn get_message(&self) -> TMsg {
        TMsg::from_raw(&self.buffer)
    }

    fn check(&self, size: u32) -> bool {
        // minimal size of comm message
        if (size as usize) < IMICOMM_MSG_HEADER_SIZE + IMICOMM_CRC_LEN {
            return false;
        }
        let m = &self.buffer;
        if m[0] != IMICOMM_SYNC_CHAR1 || m[1] != IMICOMM_SYNC_CHAR2 {
            return false;
        }
        let payload_size = rd16(m, 10) as u32;
        // size ist IMIDWORD (unsigned): Rechnung modulo 2^32 wie im Original
        if payload_size != size.wrapping_sub(IMICOMM_MSG_HEADER_SIZE as u32).wrapping_sub(IMICOMM_CRC_LEN as u32) {
            return false;
        }
        let n = IMICOMM_MSG_HEADER_SIZE + payload_size as usize - IMICOMM_SYNC_LEN;
        let crc1 = crc16_checksum(&m[IMICOMM_SYNC_LEN..IMICOMM_SYNC_LEN + n]);
        let s = size as usize;
        let crc2 = (m[s - 1] as u16) | ((m[s - 2] as u16) << 8);
        crc1 == crc2
    }

    pub fn parse(&mut self, data: &[u8]) -> Option<TMsg> {
        let mut msg: Option<TMsg> = None;
        for &byte in data {
            if self.state == State::NotSync {
                if byte == IMICOMM_SYNC_CHAR1 && self.buffer_pos == 0 {
                    self.buffer[self.buffer_pos as usize] = byte;
                    self.buffer_pos += 1;
                } else if byte == IMICOMM_SYNC_CHAR2 && self.buffer_pos == 1 {
                    self.buffer[self.buffer_pos as usize] = byte;
                    self.buffer_pos += 1;
                    self.state = State::CommMsg;
                } else {
                    self.buffer_pos = 0;
                }
            } else if self.state == State::CommMsg {
                if (self.buffer_pos as usize) < IMICOMM_MSG_HEADER_SIZE {
                    self.buffer[self.buffer_pos as usize] = byte;
                    self.buffer_pos += 1;
                } else {
                    if self.buffer_pos as usize == IMICOMM_MSG_HEADER_SIZE {
                        self.bytes_left = rd16(&self.buffer, 10) as u32 + IMICOMM_CRC_LEN as u32;
                        if self.bytes_left as usize > COMM_MAX_PAYLOAD_SIZE + IMICOMM_CRC_LEN {
                            self.reset();
                            continue;
                        }
                    }
                    self.bytes_left = self.bytes_left.wrapping_sub(1);
                    if (self.buffer_pos as usize) < SIZEOF_TMSG {
                        self.buffer[self.buffer_pos as usize] = byte;
                        self.buffer_pos += 1;
                    }
                    if self.bytes_left == 0 {
                        if self.check(self.buffer_pos) {
                            msg = Some(self.get_message());
                        }
                        self.reset();
                    }
                }
            }
        }
        msg
    }
}
