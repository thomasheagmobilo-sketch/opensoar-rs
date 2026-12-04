// SPDX-License-Identifier: GPL-2.0-or-later
// Übersetzt aus OpenSoar/XCSoar (Copyright The XCSoar Project)
// Device/Driver/ATR833/{Protocol.hpp, Buffer.hpp, Device.cpp, Register.cpp}
use crate::port::{Env, PResult, Port};
use basis_core::time::PeriodClock;
use engine_airspace::radio_frequency::RadioFrequency;
use nmea::info::NmeaInfo;

pub const NAME: &str = "ATR833";
pub const DISPLAY_NAME: &str = "ATR833";
pub const FLAGS: u32 = 0x40; // RAW_GPS_DATA

pub const STX: u8 = 0x02;
pub const SYNC: u8 = b'r';
pub const ACK: u8 = 0x06;
pub const NAK: u8 = 0x15;
pub const ALIVE: u8 = 0x10;
pub const EXCHANGE: u8 = 0x11;
pub const SETSTANDBY: u8 = 0x12;
pub const SETACTIVE: u8 = 0x13;
pub const ALLDATA: u8 = 0x42;
pub const REQUESTDATA: u8 = 0x82;

const TWO_S: i64 = 2_000_000_000;

/// ATRBuffer (Buffer.hpp): STX, SYNC, msg_id, Nutzdaten (STX verdoppelt), XOR-Prüfsumme über alles außer dem ersten STX
pub struct AtrBuffer {
    data: Vec<u8>,
    checksum: u8,
}

impl AtrBuffer {
    pub fn new(msg_id: u8) -> Self {
        let mut b = Self { data: vec![STX], checksum: 0 };
        b.put(SYNC);
        b.put(msg_id);
        b
    }
    pub fn put(&mut self, byte: u8) {
        self.data.push(byte);
        self.checksum ^= byte;
        if byte == STX {
            self.data.push(byte);
            self.checksum ^= byte;
        }
    }
    pub fn put_frequency(&mut self, f: RadioFrequency) {
        self.put((f.get_kilo_hertz() / 1000) as u8);
        self.put(((f.get_kilo_hertz() % 1000) / 5) as u8);
    }
    pub fn finish(mut self) -> Vec<u8> {
        self.data.push(self.checksum);
        self.data
    }
}

/// WithSTX<size> (Protocol.hpp): Rückgabe = verbrauchte Bytes oder 0 (unvollständig); f wird mit den entschachtelten Nutzdaten aufgerufen.
pub fn with_stx<F: FnMut(&[u8])>(src: &[u8], size: usize, mut f: F) -> usize {
    if src.len() < size {
        return 0;
    }
    let mut checksum = src[1] ^ src[2];
    let mut s = 3usize;
    let mut dest: Vec<u8> = Vec::with_capacity(size);
    while dest.len() != size {
        if s == src.len() {
            return 0;
        }
        checksum ^= src[s];
        if src[s] == STX {
            if s + 1 == src.len() {
                return 0;
            }
            if src[s + 1] != STX {
                return s;
            }
            s += 1;
        }
        checksum ^= STX;
        dest.push(src[s]);
        s += 1;
    }
    if s == src.len() {
        return 0;
    }
    let c = src[s];
    s += 1;
    if c != checksum {
        return 3;
    }
    f(&dest);
    s
}

pub fn read_radio_frequency(src: &[u8]) -> RadioFrequency {
    RadioFrequency::from_mega_kilo_hertz(src[0] as u32, src[1] as u32 * 5)
}

pub struct Atr833Device<'a> {
    pub port: &'a mut dyn Port,
    rx_buf: Vec<u8>,
    pub status_clock: PeriodClock,
}

impl<'a> Atr833Device<'a> {
    pub fn new(port: &'a mut dyn Port) -> Self {
        Self { port, rx_buf: Vec::new(), status_clock: PeriodClock::new() }
    }

    /// ATR833Device::DataReceived (StaticFifoBuffer<256>: freier Platz = 256 - Füllstand)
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
                    let consumed = Self::handle_message(&self.rx_buf, info);
                    if consumed == 0 {
                        break;
                    }
                    self.rx_buf.drain(..consumed);
                }
            }
            if s.is_empty() {
                break;
            }
        }
        true
    }

    fn handle_stx(src: &[u8], info: &mut NmeaInfo) -> usize {
        if src.len() < 3 {
            return 0;
        }
        if src[1] != SYNC {
            return 1;
        }
        match src[2] {
            SETACTIVE => with_stx(src, 2, |p| {
                info.alive.update(info.clock);
                let f = read_radio_frequency(&p[0..2]);
                if f.is_defined() {
                    info.settings.has_active_frequency.update(info.clock);
                    info.settings.active_frequency = f;
                }
            }),
            SETSTANDBY => with_stx(src, 2, |p| {
                info.alive.update(info.clock);
                let f = read_radio_frequency(&p[0..2]);
                if f.is_defined() {
                    info.settings.has_standby_frequency.update(info.clock);
                    info.settings.standby_frequency = f;
                }
            }),
            EXCHANGE => with_stx(src, 0, |_| {
                info.alive.update(info.clock);
                info.settings.swap_frequencies.update(info.clock);
            }),
            ALLDATA => with_stx(src, 12, |p| {
                info.alive.update(info.clock);
                let f = read_radio_frequency(&p[0..2]);
                if f.is_defined() {
                    info.settings.has_active_frequency.update(info.clock);
                    info.settings.active_frequency = f;
                }
                let f = read_radio_frequency(&p[2..4]);
                if f.is_defined() {
                    info.settings.has_standby_frequency.update(info.clock);
                    info.settings.standby_frequency = f;
                }
            }),
            ACK => with_stx(src, 1, |_| {}),
            NAK => with_stx(src, 2, |_| {}),
            ALIVE => with_stx(src, 0, |_| {
                info.alive.update(info.clock);
            }),
            _ => 3,
        }
    }

    fn handle_message(src: &[u8], info: &mut NmeaInfo) -> usize {
        if src.is_empty() {
            return 0;
        }
        match src[0] {
            STX => Self::handle_stx(src, info),
            _ => 1,
        }
    }

    pub fn put_active_frequency(&mut self, f: RadioFrequency, _name: &[u8], env: &mut dyn Env) -> PResult<bool> {
        let mut b = AtrBuffer::new(SETACTIVE);
        b.put_frequency(f);
        self.port.full_write(&b.finish(), env, TWO_S)?;
        Ok(true)
    }

    pub fn put_standby_frequency(&mut self, f: RadioFrequency, _name: &[u8], env: &mut dyn Env) -> PResult<bool> {
        let mut b = AtrBuffer::new(SETSTANDBY);
        b.put_frequency(f);
        self.port.full_write(&b.finish(), env, TWO_S)?;
        Ok(true)
    }

    pub fn link_timeout(&mut self) -> PResult<()> {
        self.port.write(&AtrBuffer::new(ALIVE).finish())?;
        self.port.write(&AtrBuffer::new(REQUESTDATA).finish())?;
        Ok(())
    }

    pub fn enable_nmea(&mut self, env: &mut dyn Env) -> PResult<bool> {
        self.port.full_write(&AtrBuffer::new(ALIVE).finish(), env, TWO_S)?;
        self.port.full_write(&AtrBuffer::new(REQUESTDATA).finish(), env, TWO_S)?;
        Ok(true)
    }

    pub fn on_sys_ticker(&mut self) -> PResult<()> {
        if self.status_clock.check_update(5_000_000_000) {
            self.port.write(&AtrBuffer::new(ALIVE).finish())?;
            self.port.write(&AtrBuffer::new(REQUESTDATA).finish())?;
        }
        Ok(())
    }
}
