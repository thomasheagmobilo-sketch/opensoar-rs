// SPDX-License-Identifier: GPL-2.0-or-later
// Übersetzt aus OpenSoar/XCSoar (Copyright The XCSoar Project)

//! Device/Driver/FLARM/{Device,Mode,TextProtocol,Declare,Settings,Parser,Register}.cpp.
//! Zeichenketten sind Rohbytes (C-Strings; ab dem ersten NUL ist die Kette zu Ende).

use crate::decl::Declaration;
use crate::port::*;
use nmea::c_parse::strtoul;
use nmea::checksum::{nmea_checksum, verify_nmea_checksum};
use nmea::info::NmeaInfo;
use nmea::input_line::NmeaInputLine;
use std::collections::HashMap;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Mode {
    Unknown,
    Nmea,
    Text,
    Binary,
}

/// Register.cpp: `flarm_driver` = { "FLARM", "FLARM", DECLARE | LOGGER | MANAGE }.
pub const DRIVER_NAME: &[u8] = b"FLARM";
pub const DRIVER_DISPLAY_NAME: &[u8] = b"FLARM";
pub const DRIVER_FLAG_DECLARE: u32 = 1 << 0;
pub const DRIVER_FLAG_LOGGER: u32 = 1 << 1;
pub const DRIVER_FLAG_MANAGE: u32 = 1 << 4;

/// system/Sleep.h: Sleep(ms) auf dem Gerät; in der Prüfung wird die Funktion durch einen Zähler ersetzt.
pub fn real_sleep(ms: u32) {
    std::thread::sleep(std::time::Duration::from_millis(ms as u64));
}

pub struct FlarmDevice<'a> {
    pub port: &'a mut dyn Port,
    pub mode: Mode,
    pub sequence_number: u16,
    pub settings: HashMap<Vec<u8>, Vec<u8>>,
    pub sleep_fn: fn(u32),
}

fn cstr(s: &[u8]) -> &[u8] {
    match s.iter().position(|&c| c == 0) {
        Some(p) => &s[..p],
        None => s,
    }
}

/// StaticString<90>::Format("...%s...%s"): Stücke als C-Strings aneinandergehängt, auf 89 Bytes gekappt.
fn format90(parts: &[&[u8]]) -> Vec<u8> {
    let mut v: Vec<u8> = Vec::new();
    for p in parts {
        v.extend_from_slice(cstr(p));
    }
    v.truncate(89);
    v
}

/// TextProtocol.cpp: CopyCleanFlarmString (hängt höchstens `max_bytes` erlaubte Zeichen an).
pub fn copy_clean_flarm_string(dest: &mut Vec<u8>, src: &[u8], max_bytes: usize) {
    let mut i = 0usize;
    let mut s = 0usize;
    while i < max_bytes {
        let ch = if s < src.len() { src[s] } else { 0 };
        s += 1;
        if ch == 0 {
            break;
        }
        if !(ch < 0x20 || ch == b'$' || ch == b'*') {
            dest.push(ch);
            i += 1;
        }
    }
}

/// printf("%05.0f", v) für v >= 0 oder -0.0: Runden auf ganze Zahl nach dem genauen Binärwert (halbe zur geraden).
fn printf_05_0f(v: f64) -> String {
    let neg = v.is_sign_negative();
    let a = v.abs();
    let fl = a.floor();
    let frac = a - fl;
    let mut n = fl as u64;
    if frac > 0.5 || (frac == 0.5 && n % 2 == 1) {
        n += 1;
    }
    let digits = n.to_string();
    let width = 5usize;
    let sign = if neg { "-" } else { "" };
    let pad = width.saturating_sub(sign.len() + digits.len());
    format!("{}{}{}", sign, "0".repeat(pad), digits)
}

/// ParseUnsigned(buffer, &end_ptr, 10): (unsigned)strtoul; None = keine Ziffer (end_ptr == buffer).
fn parse_unsigned(buffer: &[u8]) -> Option<u32> {
    let c = cstr(buffer);
    let (v, end) = strtoul(c, 0, 10);
    if end == 0 { None } else { Some(v as u32) }
}

impl<'a> FlarmDevice<'a> {
    pub fn new(port: &'a mut dyn Port) -> Self {
        Self { port, mode: Mode::Unknown, sequence_number: 0, settings: HashMap::new(), sleep_fn: real_sleep }
    }

    // ---- Device.cpp ----

    pub fn link_timeout(&mut self) {
        self.mode = Mode::Unknown;
    }

    pub fn put_pilot_event(&mut self, env: &mut dyn Env) -> PResult<bool> {
        self.send(b"PFLAI,PILOTEVENT", env)?;
        Ok(true)
    }

    pub fn get_stealth_mode(&mut self, enabled: &mut bool, env: &mut dyn Env) -> PResult<bool> {
        let mut buffer = [0u8; 2];
        if !self.get_config(b"PRIV", &mut buffer, env)? {
            return Ok(false);
        }
        if buffer[0] == b'1' {
            *enabled = true;
        } else if buffer[0] == b'0' {
            *enabled = false;
        } else {
            return Ok(false);
        }
        Ok(true)
    }

    pub fn set_stealth_mode(&mut self, enabled: bool, env: &mut dyn Env) -> PResult<bool> {
        self.set_config(b"PRIV", if enabled { b"1" } else { b"0" }, env)
    }

    pub fn get_range(&mut self, range: &mut u32, env: &mut dyn Env) -> PResult<bool> {
        let mut buffer = [0u8; 12];
        if !self.get_config(b"RANGE", &mut buffer, env)? {
            return Ok(false);
        }
        match parse_unsigned(&buffer) {
            None => Ok(false),
            Some(v) => {
                *range = v;
                Ok(true)
            }
        }
    }

    pub fn set_range(&mut self, range: u32, env: &mut dyn Env) -> PResult<bool> {
        self.set_config(b"RANGE", range.to_string().as_bytes(), env)
    }

    pub fn get_baud_rate(&mut self, baud_id: &mut u32, env: &mut dyn Env) -> PResult<bool> {
        let mut buffer = [0u8; 12];
        if !self.get_config(b"BAUD", &mut buffer, env)? {
            return Ok(false);
        }
        match parse_unsigned(&buffer) {
            None => Ok(false),
            Some(v) => {
                *baud_id = v;
                Ok(true)
            }
        }
    }

    pub fn set_baud_rate(&mut self, baud_id: u32, env: &mut dyn Env) -> PResult<bool> {
        self.set_config(b"BAUD", baud_id.to_string().as_bytes(), env)
    }

    pub fn get_pilot(&mut self, buffer: &mut [u8], env: &mut dyn Env) -> PResult<bool> {
        self.get_config(b"PILOT", buffer, env)
    }

    pub fn set_pilot(&mut self, pilot_name: &[u8], env: &mut dyn Env) -> PResult<bool> {
        self.set_config(b"PILOT", pilot_name, env)
    }

    pub fn get_co_pilot(&mut self, buffer: &mut [u8], env: &mut dyn Env) -> PResult<bool> {
        self.get_config(b"COPIL", buffer, env)
    }

    pub fn set_co_pilot(&mut self, copilot_name: &[u8], env: &mut dyn Env) -> PResult<bool> {
        self.set_config(b"COPIL", copilot_name, env)
    }

    pub fn get_plane_type(&mut self, buffer: &mut [u8], env: &mut dyn Env) -> PResult<bool> {
        self.get_config(b"GLIDERTYPE", buffer, env)
    }

    pub fn set_plane_type(&mut self, plane_type: &[u8], env: &mut dyn Env) -> PResult<bool> {
        self.set_config(b"GLIDERTYPE", plane_type, env)
    }

    pub fn get_plane_registration(&mut self, buffer: &mut [u8], env: &mut dyn Env) -> PResult<bool> {
        self.get_config(b"GLIDERID", buffer, env)
    }

    pub fn set_plane_registration(&mut self, registration: &[u8], env: &mut dyn Env) -> PResult<bool> {
        self.set_config(b"GLIDERID", registration, env)
    }

    pub fn get_competition_id(&mut self, buffer: &mut [u8], env: &mut dyn Env) -> PResult<bool> {
        self.get_config(b"COMPID", buffer, env)
    }

    pub fn set_competition_id(&mut self, competition_id: &[u8], env: &mut dyn Env) -> PResult<bool> {
        self.set_config(b"COMPID", competition_id, env)
    }

    pub fn get_competition_class(&mut self, buffer: &mut [u8], env: &mut dyn Env) -> PResult<bool> {
        self.get_config(b"COMPCLASS", buffer, env)
    }

    pub fn set_competition_class(&mut self, competition_class: &[u8], env: &mut dyn Env) -> PResult<bool> {
        self.set_config(b"COMPCLASS", competition_class, env)
    }

    pub fn get_config(&mut self, setting: &[u8], buffer: &mut [u8], env: &mut dyn Env) -> PResult<bool> {
        let request = format90(&[b"PFLAC,R,", setting]);
        let mut expected_answer = request.clone();
        expected_answer[6] = b'A';
        expected_answer.push(b',');
        self.send(&request, env)?;
        self.receive(&expected_answer, buffer, env, 2 * SEC)
    }

    /// ExpectChecksum: Stern und zwei Hexziffern lesen und mit der Prüfsumme vergleichen.
    fn expect_checksum(&mut self, checksum: u8, env: &mut dyn Env) -> PResult<bool> {
        let mut data = [0u8; 4];
        self.port.full_read(&mut data[..3], env, 500 * MS, 500 * MS, 500 * MS)?;
        if data[0] != b'*' {
            return Ok(false);
        }
        data[3] = 0;
        let (v, _) = strtoul(&data[..3], 1, 16);
        Ok(v == checksum as u64)
    }

    pub fn set_config(&mut self, setting: &[u8], value: &[u8], env: &mut dyn Env) -> PResult<bool> {
        let buffer = format90(&[b"PFLAC,S,", setting, b",", value]);
        let mut expected_answer = buffer.clone();
        expected_answer[6] = b'A';
        self.send(&buffer, env)?;
        self.port.expect_string(&expected_answer, env, 2 * SEC)?;
        self.expect_checksum(nmea_checksum(&expected_answer), env)
    }

    pub fn restart(&mut self, env: &mut dyn Env) -> PResult<()> {
        self.send(b"PFLAR,0", env)
    }

    // ---- Mode.cpp ----

    /// Wie im Original (Mode.cpp:9-41): bool, in jedem erreichbaren Zweig `true`.
    pub fn enable_nmea(&mut self, env: &mut dyn Env) -> PResult<bool> {
        match self.mode {
            Mode::Unknown => {
                self.binary_reset(env, 500 * MS)?;
                self.mode = Mode::Nmea;
                self.send(b"PFLAE,R", env)?;
                self.send(b"PFLAV,R", env)?;
                Ok(true)
            }
            Mode::Nmea => Ok(true),
            Mode::Text => {
                self.mode = Mode::Nmea;
                Ok(true)
            }
            Mode::Binary => {
                self.mode = Mode::Unknown;
                self.binary_reset(env, 500 * MS)?;
                self.mode = Mode::Nmea;
                Ok(true)
            }
        }
    }

    pub fn binary_mode(&mut self, env: &mut dyn Env) -> PResult<bool> {
        if self.mode == Mode::Binary {
            return Ok(true);
        }
        self.port.stop_rx_thread();
        self.send(b"PFLAX", env)?;
        self.mode = Mode::Unknown;
        for _ in 0..10u32 {
            if self.binary_ping(env, 500 * MS)? {
                self.mode = Mode::Binary;
                return Ok(true);
            }
        }
        Ok(false)
    }

    // ---- TextProtocol.cpp ----

    pub fn text_mode(&mut self, env: &mut dyn Env) -> PResult<bool> {
        // Original TextProtocol.cpp:51: `if (!EnableNMEA(env)) return false;`
        // Der Zweig ist unerreichbar: EnableNMEA liefert in jedem Zweig true
        // (Mode.cpp:15,28,35,38); `return false` (Mode.cpp:43) steht hinter gcc_unreachable.
        if !self.enable_nmea(env)? {
            return Ok(false);
        }
        self.port.stop_rx_thread();
        self.mode = Mode::Text;
        Ok(true)
    }

    pub fn send(&mut self, sentence: &[u8], env: &mut dyn Env) -> PResult<()> {
        self.port.write_byte(b'\n')?;
        port_write_nmea(self.port, sentence, env)
    }

    pub fn receive(&mut self, prefix: &[u8], buffer: &mut [u8], env: &mut dyn Env, timeout_d: i64) -> PResult<bool> {
        let timeout = TimeoutClock::new(timeout_d);
        self.port.expect_string(prefix, env, timeout_d)?;
        let end = buffer.len();
        let mut p = 0usize;
        loop {
            let nbytes = self.port.wait_and_read_clock(&mut buffer[p..end], env, timeout)?;
            if let Some(q) = buffer[p..p + nbytes].iter().position(|&c| c == b'*') {
                buffer[p + q] = 0;
                return Ok(true);
            }
            p += nbytes;
            if p >= end {
                return Ok(false);
            }
        }
    }

    // ---- Declare.cpp ----

    pub fn declare(&mut self, declaration: &Declaration, env: &mut dyn Env) -> PResult<bool> {
        // Declare.cpp:14 `if (!TextMode(env)) return false;` (TextMode liefert immer true)
        if !self.text_mode(env)? {
            return Ok(false);
        }
        if !self.declare_internal(declaration, env)? {
            self.mode = Mode::Unknown;
            return Ok(false);
        }
        Ok(true)
    }

    fn declare_internal(&mut self, declaration: &Declaration, env: &mut dyn Env) -> PResult<bool> {
        let size = declaration.size() as u32;
        env.set_progress_range(6 + size);
        env.set_progress_position(0);
        if !self.set_pilot(&declaration.pilot_name, env)? {
            return Ok(false);
        }
        env.set_progress_position(1);
        if !self.set_plane_registration(&declaration.aircraft_registration, env)? {
            return Ok(false);
        }
        env.set_progress_position(2);
        if !self.set_plane_type(&declaration.aircraft_type, env)? {
            return Ok(false);
        }
        env.set_progress_position(3);
        if !self.set_config(b"NEWTASK", b"Task", env)? {
            return Ok(false);
        }
        env.set_progress_position(4);
        if !self.set_config(b"ADDWP", b"0000000N,00000000E,T", env)? {
            return Ok(false);
        }
        env.set_progress_position(5);
        for i in 0..size {
            let loc = declaration.get_location(i as usize);
            let mut tmp = loc.latitude.degrees_value();
            let nos;
            if tmp < 0.0 {
                nos = 'S';
                tmp = -tmp;
            } else {
                nos = 'N';
            }
            let deg_lat = tmp as i32;
            let min_lat = (tmp - deg_lat as f64) * 60.0 * 1000.0;
            tmp = loc.longitude.degrees_value();
            let eow;
            if tmp < 0.0 {
                eow = 'W';
                tmp = -tmp;
            } else {
                eow = 'E';
            }
            let deg_lon = tmp as i32;
            let min_lon = (tmp - deg_lon as f64) * 60.0 * 1000.0;
            let head = format!(
                "{:02}{}{},{:03}{}{},",
                deg_lat,
                printf_05_0f(min_lat),
                nos,
                deg_lon,
                printf_05_0f(min_lon),
                eow
            );
            let mut buffer = head.into_bytes();
            copy_clean_flarm_string(&mut buffer, declaration.get_short_name(i as usize), 6);
            if !self.set_config(b"ADDWP", &buffer, env)? {
                return Ok(false);
            }
            env.set_progress_position(6 + i);
        }
        if !self.set_config(b"ADDWP", b"0000000N,00000000E,L", env)? {
            return Ok(false);
        }
        env.set_progress_position(6 + size);
        self.restart(env)?;
        Ok(true)
    }

    // ---- Settings.cpp ----

    pub fn send_setting(&mut self, name: &[u8], value: &[u8], env: &mut dyn Env) -> PResult<()> {
        self.settings.remove(cstr(name));
        let mut buffer = b"PFLAC,S,".to_vec();
        buffer.extend_from_slice(cstr(name));
        buffer.push(b',');
        buffer.extend_from_slice(cstr(value));
        self.send(&buffer, env)
    }

    pub fn request_all_settings(&mut self, settings: &[&[u8]], env: &mut dyn Env) -> bool {
        match self.request_all_settings_inner(settings, env) {
            Ok(()) => true,
            Err(PortError::Cancelled) => false,
            Err(PortError::Timeout(m)) | Err(PortError::Runtime(m)) => {
                env.set_error_message(m.as_bytes());
                false
            }
        }
    }

    fn request_all_settings_inner(&mut self, settings: &[&[u8]], env: &mut dyn Env) -> PResult<()> {
        for s in settings {
            self.request_setting(s, env)?;
        }
        for s in settings {
            self.wait_for_setting(s, 500);
        }
        Ok(())
    }

    pub fn request_setting(&mut self, name: &[u8], env: &mut dyn Env) -> PResult<()> {
        let mut buffer = b"PFLAC,R,".to_vec();
        buffer.extend_from_slice(cstr(name));
        self.send(&buffer, env)
    }

    pub fn wait_for_setting(&mut self, name: &[u8], timeout_ms: u32) -> bool {
        for _ in 0..timeout_ms / 100 {
            if self.setting_exists(name) {
                return true;
            }
            (self.sleep_fn)(100);
        }
        false
    }

    pub fn setting_exists(&self, name: &[u8]) -> bool {
        self.get_setting(name).is_some()
    }

    pub fn get_setting(&self, name: &[u8]) -> Option<Vec<u8>> {
        self.settings.get(cstr(name)).cloned()
    }

    pub fn get_unsigned_value(&self, name: &[u8], default_value: u32) -> u32 {
        if let Some(x) = self.get_setting(name) {
            let x = cstr(&x);
            let (y, end) = strtoul(x, 0, 10);
            if end > 0 && end == x.len() {
                return y as u32;
            }
        }
        default_value
    }

    // ---- Parser.cpp ----

    fn parse_pflac(&mut self, line: &mut NmeaInputLine) -> bool {
        let _responsetype = line.read_view();
        let name = line.read_view();
        if name == b"ERROR" {
            return true;
        }
        let value = line.read_view();
        self.settings.insert(name, value);
        true
    }
}

impl crate::Device for FlarmDevice<'_> {
    fn parse_nmea(&mut self, line: &[u8], _info: &mut NmeaInfo) -> bool {
        let line = cstr(line);
        if !verify_nmea_checksum(line) {
            return false;
        }
        let mut input = NmeaInputLine::new(line);
        let ty = input.read_view();
        if ty == b"$PFLAC" { self.parse_pflac(&mut input) } else { false }
    }
}
