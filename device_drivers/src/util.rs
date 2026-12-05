// SPDX-License-Identifier: GPL-2.0-or-later
// Übersetzt aus OpenSoar/XCSoar (Copyright The XCSoar Project)

//! Lesehilfen: die Überladungen von `CSVLine::ReadChecked` (int / unsigned / long / unsigned long / double).
use nmea::input_line::NmeaInputLine;

/// ReadChecked(int &): über long, dann Abschneiden auf int.
pub fn rc_int(line: &mut NmeaInputLine) -> Option<i32> {
    let mut v = 0i64;
    if line.read_checked_long(&mut v) { Some(v as i32) } else { None }
}

/// ReadChecked(unsigned &): über unsigned long, dann Abschneiden auf unsigned.
pub fn rc_uint(line: &mut NmeaInputLine) -> Option<u32> {
    let mut v = 0u32;
    if line.read_checked_u32(&mut v) { Some(v) } else { None }
}

pub fn rc_f64(line: &mut NmeaInputLine) -> Option<f64> {
    let mut v = 0.0f64;
    if line.read_checked_f64(&mut v) { Some(v) } else { None }
}

// Meldungen (Message::AddMessage) werden gesammelt, damit der Treibervergleich sie prüfen kann.
thread_local! {
    static MESSAGES: std::cell::RefCell<Vec<u8>> = const { std::cell::RefCell::new(Vec::new()) };
}

/// Message::AddMessage(text, data): `data` None = nullptr.
pub fn add_message(text: &[u8], data: Option<&[u8]>) {
    MESSAGES.with(|m| {
        let mut m = m.borrow_mut();
        m.extend_from_slice(text);
        m.push(b'|');
        m.extend_from_slice(data.unwrap_or(b"<null>"));
        m.push(b';');
    });
}

pub fn messages() -> Vec<u8> {
    MESSAGES.with(|m| m.borrow().clone())
}

pub fn clear_messages() {
    MESSAGES.with(|m| m.borrow_mut().clear());
}

/// ReadHexChecked(unsigned)
pub fn rh(line: &mut NmeaInputLine) -> Option<u32> {
    let mut v = 0u32;
    if line.read_hex_checked(&mut v) { Some(v) } else { None }
}

/// strtol(s, &end, 16) (glibc/bionic/libc++-Verhalten): Some(Wert) wenn eine Umwandlung stattfand
/// (endptr != s), sonst None. Überlauf sättigt auf LONG_MAX/LONG_MIN. Der Text endet am ersten NUL.
#[allow(clippy::identity_op)] // bitgleich zu C++
pub fn strtol16(s: &[u8]) -> Option<i64> {
    let mut i = 0;
    while i < s.len() && matches!(s[i], b' ' | b'\t' | b'\n' | 0x0b | 0x0c | b'\r') {
        i += 1;
    }
    let mut neg = false;
    if i < s.len() && (s[i] == b'+' || s[i] == b'-') {
        neg = s[i] == b'-';
        i += 1;
    }
    let hexval = |c: u8| -> Option<u32> { (c as char).to_digit(16) };
    if i + 2 < s.len() + 0 && s[i] == b'0' && (s[i + 1] == b'x' || s[i + 1] == b'X') && hexval(s[i + 2]).is_some() {
        i += 2;
    }
    let start = i;
    let mut acc: u128 = 0;
    let mut over = false;
    while i < s.len() {
        let Some(d) = hexval(s[i]) else { break };
        if !over {
            acc = acc * 16 + d as u128;
            if acc > (1u128 << 64) {
                over = true;
            }
        }
        i += 1;
    }
    if i == start {
        return None;
    }
    let lim_pos = i64::MAX as u128;
    let lim_neg = (i64::MAX as u128) + 1;
    Some(if neg {
        if over || acc > lim_neg { i64::MIN } else { (acc as i128).wrapping_neg() as i64 }
    } else if over || acc > lim_pos {
        i64::MAX
    } else {
        acc as i64
    })
}

/// ReadAltitude (EWMicroRecorder.cpp/AltairPro.cpp, identisch): Wert, danach Einheitenzeichen (f/F = Fuß).
pub fn read_altitude(line: &mut NmeaInputLine, value_r: &mut f64) -> bool {
    let mut value = 0.0;
    let available = line.read_checked_f64(&mut value);
    let unit = line.read_first_char();
    if !available {
        return false;
    }
    if unit == b'f' || unit == b'F' {
        value = basis_core::units::system::to_sys_unit(value, basis_core::Unit::Feet);
    }
    *value_r = value;
    true
}

/// StaticString<capacity>::SetASCII: Nicht-ASCII-Zeichen weglassen, auf capacity-1 Zeichen kürzen.
pub fn set_ascii(src: &[u8], capacity: usize) -> Vec<u8> {
    let mut out = Vec::new();
    for &ch in src {
        if ch >= 0x80 {
            continue;
        }
        if out.len() == capacity - 1 {
            break;
        }
        out.push(ch);
    }
    out
}
