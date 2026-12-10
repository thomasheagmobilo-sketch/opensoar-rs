// SPDX-License-Identifier: GPL-2.0-or-later
// Übersetzt aus OpenSoar/XCSoar (Copyright The XCSoar Project): src/Input/InputParser.cpp,
// io/StringConverter.cpp (Charset::UTF8), util/EscapeBackslash.cpp

use crate::buffered_reader::BufferedReader;
use crate::input_config::{InputConfig, truncate_static};
use crate::input_keys::parse_key_code;
use crate::input_lookup::{find_event, find_gce, find_ne};
use profile_core::number_parser::parse_unsigned;
use profile_core::utf8::validate_utf8;

const UTF8_BOM: &[u8] = b"\xef\xbb\xbf";

/// Fehler: ungültiges UTF-8 in einem Wert (im Original std::runtime_error("Invalid UTF-8"))
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct UngueltigesUtf8;

/// StringConverter(UTF8).Convert(string_view): entfernt eine UTF-8-Kennung am Anfang; ungültiges UTF-8 ist ein Fehler
/// (im Original std::runtime_error("Invalid UTF-8"))
fn convert(src: &[u8]) -> Result<&[u8], UngueltigesUtf8> {
    let src = src.strip_prefix(UTF8_BOM).unwrap_or(src);
    if src.is_empty() {
        return Ok(src);
    }
    if validate_utf8(src) { Ok(src) } else { Err(UngueltigesUtf8) }
}

/// UnescapeBackslash(): \r, \n und \\ werden ersetzt, höchstens 2045 Zeichen Ausgabe
pub fn unescape_backslash(old: &[u8]) -> Vec<u8> {
    // old_string[i + 1] hinter dem Ende liest das NUL des C-Strings
    let at = |i: usize| if i < old.len() { old[i] } else { 0 };
    let mut out = Vec::new();
    let mut i = 0;
    while i < old.len() {
        if out.len() < 2045 {
            if old[i] == b'\\' {
                match at(i + 1) {
                    b'r' => {
                        out.push(b'\r');
                        i += 1;
                    }
                    b'n' => {
                        out.push(b'\n');
                        i += 1;
                    }
                    b'\\' => {
                        out.push(b'\\');
                        i += 1;
                    }
                    _ => out.push(old[i]),
                }
            } else {
                out.push(old[i]);
            }
        }
        i += 1;
    }
    out
}

/// EventBuilder
#[derive(Default)]
struct EventBuilder {
    event_id: u32,
    location: u32,
    mode: Vec<u8>,
    type_: Vec<u8>,
    data: Vec<u8>,
    label: Vec<u8>,
}

fn log(logs: &mut Vec<Vec<u8>>, parts: &[&[u8]]) {
    logs.push(parts.concat());
}

impl EventBuilder {
    fn clear(&mut self) {
        *self = EventBuilder::default();
    }

    fn commit(&mut self, config: &mut InputConfig, line: u32, logs: &mut Vec<Vec<u8>>) {
        if self.mode.is_empty() {
            return;
        }
        let mut new_label: Option<Vec<u8>> = None;
        let ln = line.to_string().into_bytes();
        for token in self.mode.split(|&b| b == b' ') {
            if token.is_empty() {
                continue;
            }
            let mode_id = config.make_mode(token);
            if mode_id < 0 {
                log(logs, &[b"Too many modes: ", token, b" at ", &ln]);
                continue;
            }
            let mode_id = mode_id as usize;
            if self.location > 0 {
                if new_label.is_none() {
                    new_label = Some(unescape_backslash(&self.label));
                }
                config.append_menu(mode_id, new_label.as_ref().unwrap(), self.location, self.event_id);
            }
            match self.type_.as_slice() {
                b"key" => {
                    let key = parse_key_code(&self.data);
                    if key > 0 {
                        config.set_key_event(mode_id, key, self.event_id);
                    } else {
                        log(logs, &[b"Invalid key data: ", &self.data, b" at ", &ln]);
                    }
                }
                b"gce" => {
                    let key = find_gce(&self.data);
                    if key >= 0 {
                        config.gc2event[key as usize] = self.event_id as i16;
                    } else {
                        log(logs, &[b"Invalid GCE data: ", &self.data, b" at ", &ln]);
                    }
                }
                b"gesture" => {
                    let valid = self.data.iter().all(|c| matches!(c, b'U' | b'D' | b'R' | b'L'));
                    if valid {
                        config.gesture2event.remove(&self.data);
                        config.gesture2event.add(&self.data, self.event_id);
                    } else {
                        log(logs, &[b"Invalid gesture data: ", &self.data, b" at ", &ln]);
                    }
                }
                b"ne" => {
                    let key = find_ne(&self.data);
                    if key >= 0 {
                        config.n2event[key as usize] = self.event_id as i16;
                    } else {
                        // der Text steht im Original auch hier so ("GCE")
                        log(logs, &[b"Invalid GCE data: ", &self.data, b" at ", &ln]);
                    }
                }
                b"label" => {}
                _ => log(logs, &[b"Invalid type: ", &self.type_, b" at ", &ln]),
            }
        }
    }
}

/// ParseInputFile(): liest `data` zeilenweise in `config`. Meldungen (LogFormat/LogFmt des Originals) landen in `logs`.
/// Err = Ausnahme "Invalid UTF-8" des Originals: `config` bleibt so, wie sie bis dahin war; der laufende Block geht verloren.
pub fn parse_input_file(config: &mut InputConfig, data: &[u8], logs: &mut Vec<Vec<u8>>) -> Result<(), UngueltigesUtf8> {
    let mut reader = BufferedReader::new(data);
    let mut current = EventBuilder::default();
    let mut line: u32 = 0;

    while let Some(raw) = reader.read_line() {
        // StripRight(): Zeichen <= 0x20 am Ende entfernen
        let mut n = raw.len();
        while n > 0 && raw[n - 1] <= 0x20 {
            n -= 1;
        }
        let buffer = &raw[..n];
        line += 1;
        let ln = line.to_string().into_bytes();

        if line == 1 && buffer == b"#CLEAR" {
            config.set_defaults();
        } else if buffer.is_empty() {
            current.commit(config, line, logs);
            current.clear();
        } else if buffer[0] == b'#' {
            // Kommentar
        } else if let Some(p) = buffer.iter().position(|&c| c == b'=').filter(|&p| p != 0) {
            let key = &buffer[..p];
            let value = &buffer[p + 1..];
            match key {
                b"mode" => current.mode = truncate_static(convert(value)?, 1024),
                b"type" => current.type_ = truncate_static(convert(value)?, 256),
                b"data" => current.data = truncate_static(convert(value)?, 256),
                b"event" => {
                    // Split(value, ' '): erstes Leerzeichen trennt
                    let (d_event, d_misc) = match value.iter().position(|&c| c == b' ') {
                        Some(s) => (&value[..s], &value[s + 1..]),
                        None => (value, &value[value.len()..]),
                    };
                    if d_event.is_empty() {
                        log(logs, &[b"Invalid event type at ", &ln]);
                        continue;
                    }
                    let event = match find_event(convert(d_event)?) {
                        Some(e) => e,
                        None => {
                            log(logs, &[b"Invalid event type: ", d_event, b" at ", &ln]);
                            continue;
                        }
                    };
                    let allocated = unescape_backslash(convert(d_misc)?);
                    current.event_id = config.append_event(event as u16, &allocated, current.event_id) as u32;
                }
                b"label" => current.label = truncate_static(convert(value)?, 256),
                b"location" => current.location = parse_unsigned(value, 10).0,
                _ => log(logs, &[b"Invalid key/value pair ", key, b"=", value, b" at ", &ln]),
            }
        } else {
            log(logs, &[b"Invalid line at ", &ln]);
        }
    }
    current.commit(config, line, logs);
    Ok(())
}
