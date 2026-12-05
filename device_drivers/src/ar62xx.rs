// SPDX-License-Identifier: GPL-2.0-or-later
// Übersetzt aus OpenSoar/XCSoar (Copyright The XCSoar Project)
// Device/Driver/AR62xx.cpp
//
// Die Funktions-statics des Originals (rec_buf_len, command[127] in AR620xParseString; ui_last_channel_crc,
// ui_version_crc in AR620xConvertAnswer) gelten prozessweit und über alle Geräteobjekte hinweg: hier thread_local.
// Die Wartezeit rx_cond.wait_for (250 ms, ohne Prädikat, nie benachrichtigt) in Send entfällt; response ist dort
// unmittelbar vor dem Lesen ACK, Send liefert also nach erfolgreichem FullWrite immer true.
use crate::port::{Env, PResult, Port};
use engine_airspace::radio_frequency::RadioFrequency;
use nmea::info::NmeaInfo;
use std::cell::RefCell;

pub const NAME: &str = "AR62xx";
pub const DISPLAY_NAME: &str = "Becker AR62xx";
pub const FLAGS: u32 = 0x20 | 0x40; // NO_TIMEOUT | RAW_GPS_DATA

const CMD_TIMEOUT: i64 = 250_000_000;
const HEADER_ID: u8 = 0xA5;
const PROTID: u8 = 0x14;
const REC_BUFSIZE: usize = 127;

struct ParseState {
    rec_buf_len: u16,
    command: [u8; REC_BUFSIZE],
    ui_last_channel_crc: u16,
    ui_version_crc: u16,
}

thread_local! {
    static STATE: RefCell<ParseState> = RefCell::new(ParseState {
        rec_buf_len: 0,
        command: [0; REC_BUFSIZE],
        ui_last_channel_crc: 0,
        ui_version_crc: 0,
    });
}

pub struct Ar62xxDevice<'a> {
    pub port: &'a mut dyn Port,
    active_frequency: f64,
    passive_frequency: f64,
    b_sending: bool,
}

/// Frq2Idx
fn frq2idx(f_freq: f64) -> i32 {
    (((f_freq) - 118.0) * 3040.0 / (137.00 - 118.0) + 0.5) as i32
}

/// Idx2Freq
fn idx2freq(u_freq_idx: u16) -> f64 {
    let mut f_freq = 118.000 + (u_freq_idx & 0xFFF0) as f64 * (137.000 - 118.000) / 3040.0;
    match u_freq_idx & 0xF {
        0 => f_freq += 0.000,
        1 => f_freq += 0.005,
        2 => f_freq += 0.010,
        3 => f_freq += 0.015,
        4 => f_freq += 0.025,
        5 => f_freq += 0.030,
        6 => f_freq += 0.035,
        7 => f_freq += 0.040,
        8 => f_freq += 0.050,
        9 => f_freq += 0.055,
        10 => f_freq += 0.060,
        11 => f_freq += 0.065,
        12 => f_freq += 0.075,
        13 => f_freq += 0.080,
        14 => f_freq += 0.085,
        _ => f_freq += 0.090,
    }
    f_freq
}

/// Freq2Idx (uint8_t/uint16_t-Abschneiden wie in C; int-Überlauf wie auf arm64: umlaufend)
fn freq2idx(f_freq: f64) -> u16 {
    let mut u_fre_idx = frq2idx(f_freq) as u16;
    u_fre_idx &= 0xFFF0;
    let ui_frac = ((f_freq * 1000.0 + 0.5) as i32).wrapping_sub(((f_freq * 10.0) as i32).wrapping_mul(100)) as u8;
    let add: u16 = match ui_frac {
        5 => 1,
        10 => 2,
        15 => 3,
        25 => 4,
        30 => 5,
        35 => 6,
        40 => 7,
        50 => 8,
        55 => 9,
        60 => 10,
        65 => 11,
        75 => 12,
        80 => 13,
        85 => 14,
        90 => 15,
        _ => 0, // 0, 100 und default: unverändert
    };
    u_fre_idx.wrapping_add(add)
}

/// CRCBitwise (Polynom 0x8005, Start 0, MSB zuerst)
pub fn crc_bitwise(data: &[u8]) -> u16 {
    let mut crc: u16 = 0;
    for &b in data {
        crc ^= (b as u16) << 8;
        for _ in 0..8 {
            if crc & 0x8000 != 0 {
                crc = (crc << 1) ^ 0x8005;
            } else {
                crc <<= 1;
            }
        }
    }
    crc
}

/// AR620xConvertAnswer (len == 0 und NULL kommen von parse_string aus nie vor)
fn convert_answer(dev: &mut Ar62xxDevice, command: &[u8], crc: u16) {
    let channel_changed = STATE.with(|s| {
        let mut s = s.borrow_mut();
        match command[3] & 0x7F {
            0 => {
                if s.ui_version_crc != crc {
                    s.ui_version_crc = crc;
                }
                false
            }
            22 => {
                let changed = s.ui_last_channel_crc != crc;
                if changed {
                    s.ui_last_channel_crc = crc;
                }
                changed
            }
            _ => false,
        }
    });
    if channel_changed {
        dev.active_frequency = idx2freq(((command[4] as u16) << 8) | command[5] as u16);
        dev.passive_frequency = idx2freq(((command[6] as u16) << 8) | command[7] as u16);
    }
}

impl<'a> Ar62xxDevice<'a> {
    pub fn new(port: &'a mut dyn Port) -> Self {
        Self { port, active_frequency: 118.0, passive_frequency: 118.0, b_sending: false }
    }

    /// AR62xxDevice::DataReceived
    pub fn data_received(&mut self, s: &[u8], info: &mut NmeaInfo) -> bool {
        let done_ok = self.parse_string(s);
        info.alive.update(info.clock);
        done_ok
    }

    /// AR620xParseString
    fn parse_string(&mut self, msg: &[u8]) -> bool {
        if msg.is_empty() {
            return false;
        }
        for &byte in msg {
            let complete = STATE.with(|s| {
                let mut s = s.borrow_mut();
                if byte == HEADER_ID {
                    s.rec_buf_len = 0;
                }
                if s.rec_buf_len as usize >= REC_BUFSIZE {
                    s.rec_buf_len = 0;
                }
                let at = s.rec_buf_len as usize;
                s.command[at] = byte;
                s.rec_buf_len += 1;
                if s.rec_buf_len == 2 && s.command[1] != 0x14 {
                    s.rec_buf_len = 0;
                }
                if s.rec_buf_len >= 3 {
                    let command_length = s.command[2] as usize;
                    if s.rec_buf_len as usize >= command_length + 5 {
                        let crc = ((s.command[command_length + 3] as u16) << 8) | s.command[command_length + 4] as u16;
                        let cal_crc = crc_bitwise(&s.command[..command_length + 3]);
                        let out = if cal_crc == crc || crc == 0 {
                            Some((s.command.to_vec(), cal_crc)) // ganzer statischer Puffer: das Original liest bei kurzen Rahmen über das Rahmenende hinaus (alte Bytes)
                        } else {
                            None
                        };
                        s.rec_buf_len = 0;
                        return out;
                    }
                }
                None
            });
            if let Some((command, cal_crc)) = complete {
                if !self.b_sending {
                    convert_answer(self, &command, cal_crc);
                }
            }
        }
        true
    }

    /// SetAR620xStation
    fn set_station(&self, active: bool, f_frequency: f64) -> Vec<u8> {
        let mut active_idx = freq2idx(self.active_frequency);
        let mut passive_idx = freq2idx(self.passive_frequency);
        let mut c = vec![HEADER_ID, PROTID, 5];
        if active {
            active_idx = freq2idx(f_frequency);
        } else {
            passive_idx = freq2idx(f_frequency);
        }
        c.push(22);
        c.push((active_idx >> 8) as u8);
        c.push(active_idx as u8);
        c.push((passive_idx >> 8) as u8);
        c.push(passive_idx as u8);
        let crc = crc_bitwise(&c);
        c.push((crc >> 8) as u8);
        c.push(crc as u8);
        c
    }

    /// AR62xxDevice::Send: b_sending bleibt bei Ausnahme in FullWrite gesetzt (wie im Original)
    fn send(&mut self, msg: &[u8], env: &mut dyn Env) -> PResult<bool> {
        self.b_sending = true;
        self.port.full_write(msg, env, CMD_TIMEOUT)?;
        self.b_sending = false;
        Ok(true)
    }

    pub fn put_active_frequency(&mut self, frequency: RadioFrequency, env: &mut dyn Env) -> PResult<bool> {
        let freq = frequency.get_kilo_hertz() as f64 / 1000.0;
        let cmd = self.set_station(true, freq);
        self.send(&cmd, env)
    }

    pub fn put_standby_frequency(&mut self, frequency: RadioFrequency, env: &mut dyn Env) -> PResult<bool> {
        let freq = frequency.get_kilo_hertz() as f64 / 1000.0;
        let cmd = self.set_station(false, freq);
        self.send(&cmd, env)
    }
}
