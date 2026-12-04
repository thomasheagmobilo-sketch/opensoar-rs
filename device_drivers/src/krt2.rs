// SPDX-License-Identifier: GPL-2.0-or-later
// Übersetzt aus OpenSoar/XCSoar (Copyright The XCSoar Project)
// Device/Driver/KRT2.cpp
//
// Der Original-Empfangsfaden (ruft DataReceived, setzt response unter Mutex, weckt LockWaitResponse) ist hier
// einthreadig nachgebildet: Bytes, die der Port "gleichzeitig" empfängt, liegen im gemeinsamen `wire`; `send`
// verarbeitet sie nach dem Schreiben (auch wenn das Schreiben fehlschlug) über data_received. Die 250 ms
// Wartezeit von LockWaitResponse entfällt (Antwort liegt entweder schon vor oder kommt nicht).
use crate::port::{Env, PResult, Port};
use engine_airspace::radio_frequency::RadioFrequency;
use nmea::info::NmeaInfo;
use std::cell::RefCell;
use std::rc::Rc;

pub const NAME: &str = "KRT2";
pub const DISPLAY_NAME: &str = "KRT2";
pub const FLAGS: u32 = 0x20 | 0x40; // NO_TIMEOUT | RAW_GPS_DATA

const CMD_TIMEOUT: i64 = 250_000_000;
const NR_RETRIES: u32 = 3;
const STX: u8 = 0x02;
const ACK: u8 = 0x06;
const NAK: u8 = 0x15;
const NO_RSP: u8 = 0;
const RCQ: u8 = b'S';
const SET_VOLUME: u8 = b'A';
const EXCHANGE_FREQUENCIES: u8 = b'C';
const STANDBY_FREQUENCY: u8 = b'R';
const ACTIVE_FREQUENCY: u8 = b'U';
const SET_FREQUENCY: u8 = b'Z';
const MAX_NAME_LENGTH: usize = 8;
/// sizeof(stx_msg): start, command, mhz, khz, station[8], checksum
const STX_MSG_SIZE: usize = 13;

pub type Wire = Rc<RefCell<Vec<Vec<u8>>>>;

pub struct Krt2Device<'a> {
    pub port: &'a mut dyn Port,
    rx_buf: Vec<u8>,
    response: u8,
    wire: Wire,
}

impl<'a> Krt2Device<'a> {
    pub fn new(port: &'a mut dyn Port, wire: Wire) -> Self {
        Self { port, rx_buf: Vec::new(), response: NO_RSP, wire }
    }

    /// KRT2Device::Send (3 Versuche, je FullWrite 250 ms, ACK = Erfolg)
    fn send(&mut self, msg: &[u8], env: &mut dyn Env, info: &mut NmeaInfo) -> PResult<bool> {
        let mut retries = NR_RETRIES;
        loop {
            self.response = NO_RSP;
            let r = self.port.full_write(msg, env, CMD_TIMEOUT);
            let chunks: Vec<Vec<u8>> = self.wire.borrow_mut().drain(..).collect();
            for c in chunks {
                self.data_received(&c, info);
            }
            r?;
            if self.response == ACK {
                return Ok(true);
            }
            retries -= 1;
            if retries == 0 {
                return Ok(false);
            }
        }
    }

    /// KRT2Device::DataReceived (StaticFifoBuffer<256>)
    pub fn data_received(&mut self, s: &[u8], info: &mut NmeaInfo) -> bool {
        let mut s = s;
        loop {
            let free = 256 - self.rx_buf.len();
            let n = s.len().min(free);
            if n == 0 {
                self.rx_buf.clear();
            } else {
                self.rx_buf.extend_from_slice(&s[..n]);
                s = &s[n..];
                loop {
                    let buf = self.rx_buf.clone();
                    let consumed = self.handle_message(&buf, info);
                    if consumed == 0 {
                        break;
                    }
                    self.rx_buf.drain(..consumed);
                    info.alive.update(info.clock);
                }
            }
            if s.is_empty() {
                break;
            }
        }
        true
    }

    /// GetStationName: IsPrintableASCII = (signed char)c >= 0x20 (0x20..0x7f), höchstens 8 Zeichen, mit Leerzeichen aufgefüllt; name endet am ersten NUL
    fn station_name(name: &[u8]) -> [u8; MAX_NAME_LENGTH] {
        let mut out = [b' '; MAX_NAME_LENGTH];
        let mut d = 0;
        for &c in name.iter().take_while(|&&c| c != 0) {
            if (c as i8) >= 0x20 {
                out[d] = c;
                d += 1;
                if d == MAX_NAME_LENGTH {
                    break;
                }
            }
        }
        out
    }

    fn handle_frequency(msg: &[u8], info: &mut NmeaInfo) {
        let (mhz, khz) = (msg[2], msg[3]);
        if msg[12] != (mhz ^ khz) {
            return;
        }
        let freq = RadioFrequency::from_mega_kilo_hertz(mhz as u32, khz as u32 * 5);
        // StaticString<9>::SetASCII (CopyASCII: Bytes >= 0x80 entfallen), danach c_str() bis zum ersten NUL
        let freq_name: Vec<u8> = msg[4..12].iter().copied().filter(|&c| c < 0x80).take_while(|&c| c != 0).collect();
        if msg[1] == ACTIVE_FREQUENCY {
            info.settings.has_active_frequency.update(info.clock);
            info.settings.active_frequency = freq;
            info.settings.active_freq_name.set(&freq_name);
        } else if msg[1] == STANDBY_FREQUENCY {
            info.settings.has_standby_frequency.update(info.clock);
            info.settings.standby_frequency = freq;
            info.settings.standby_freq_name.set(&freq_name);
        }
    }

    fn handle_stx(src: &[u8], info: &mut NmeaInfo) -> usize {
        if src.len() < 2 {
            return 0;
        }
        match src[1] {
            ACTIVE_FREQUENCY | STANDBY_FREQUENCY => {
                if src.len() < STX_MSG_SIZE {
                    return 0;
                }
                Self::handle_frequency(src, info);
                STX_MSG_SIZE
            }
            SET_FREQUENCY => {
                if src.len() < 14 { 0 } else { 14 }
            }
            SET_VOLUME => {
                if src.len() < 6 { 0 } else { 6 }
            }
            EXCHANGE_FREQUENCIES => {
                info.settings.swap_frequencies.update(info.clock);
                2
            }
            _ => 2,
        }
    }

    fn handle_message(&mut self, src: &[u8], info: &mut NmeaInfo) -> usize {
        if src.is_empty() {
            return 0;
        }
        match src[0] {
            RCQ => {
                // Port::Write(char) darf im noexcept-DataReceived nicht werfen (Original: std::terminate)
                self.port.write_byte(0x01).expect("Port::Write im noexcept-Pfad");
                1
            }
            ACK | NAK => {
                self.response = src[0];
                1
            }
            STX => Self::handle_stx(src, info),
            _ => 1,
        }
    }

    fn put_frequency(&mut self, cmd: u8, frequency: RadioFrequency, name: &[u8], env: &mut dyn Env, info: &mut NmeaInfo) -> PResult<bool> {
        let kh = frequency.get_kilo_hertz();
        let mhz = (kh / 1000) as u8;
        let khz = ((kh % 1000) / 5) as u8;
        let mut msg = vec![STX, cmd, mhz, khz];
        msg.extend_from_slice(&Self::station_name(name));
        msg.push(mhz ^ khz);
        self.send(&msg, env, info)
    }

    pub fn put_active_frequency(&mut self, frequency: RadioFrequency, name: &[u8], env: &mut dyn Env, info: &mut NmeaInfo) -> PResult<bool> {
        self.put_frequency(ACTIVE_FREQUENCY, frequency, name, env, info)
    }

    pub fn put_standby_frequency(&mut self, frequency: RadioFrequency, name: &[u8], env: &mut dyn Env, info: &mut NmeaInfo) -> PResult<bool> {
        self.put_frequency(STANDBY_FREQUENCY, frequency, name, env, info)
    }
}
