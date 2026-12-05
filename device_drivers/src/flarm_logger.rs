// SPDX-License-Identifier: GPL-2.0-or-later
// Übersetzt aus OpenSoar/XCSoar (Copyright The XCSoar Project)

//! Device/Driver/FLARM/Logger.cpp: Flugliste lesen und IGC-Dateien herunterladen.

use crate::decl::{RecordedFlightInfo, RecordedFlightList};
use crate::flarm::{FlarmDevice, Mode};
use crate::flarm_binary::*;
use crate::port::*;
use basis_core::time::{BrokenDate, BrokenTime};
use nmea::c_parse::strtoul;

fn ends_with_sep(s: &[u8], end: usize, sep: u8) -> bool {
    end < s.len() && s[end] == sep
}

/// ParseDate: Jahr als u16, Monat und Tag als u8 (strtoul-Wert auf die Feldbreite abgeschnitten).
pub fn parse_date(s: &[u8], date: &mut BrokenDate) -> bool {
    let (v, e) = strtoul(s, 0, 10);
    date.year = v as u16;
    if e == 0 || !ends_with_sep(s, e, b'-') {
        return false;
    }
    let s1 = e + 1;
    let (v, e) = strtoul(s, s1, 10);
    date.month = v as u8;
    if e == s1 || !ends_with_sep(s, e, b'-') {
        return false;
    }
    let s2 = e + 1;
    let (v, e) = strtoul(s, s2, 10);
    date.day = v as u8;
    e != s2
}

/// ParseTime
pub fn parse_time(s: &[u8], time: &mut BrokenTime) -> bool {
    let (v, e) = strtoul(s, 0, 10);
    time.hour = v as u8;
    if e == 0 || !ends_with_sep(s, e, b':') {
        return false;
    }
    let s1 = e + 1;
    let (v, e) = strtoul(s, s1, 10);
    time.minute = v as u8;
    if e == s1 || !ends_with_sep(s, e, b':') {
        return false;
    }
    let s2 = e + 1;
    let (v, e) = strtoul(s, s2, 10);
    time.second = v as u8;
    e != s2
}

/// operator+(BrokenTime &, BrokenTime &): u8-Felder mit Überlauf wie im Original.
pub fn add_time(a: &BrokenTime, b: &BrokenTime) -> BrokenTime {
    let mut hour = a.hour.wrapping_add(b.hour);
    let mut minute = a.minute.wrapping_add(b.minute);
    let mut second = a.second.wrapping_add(b.second);
    while second >= 60 {
        second -= 60;
        minute = minute.wrapping_add(1);
    }
    while minute >= 60 {
        minute -= 60;
        hour = hour.wrapping_add(1);
    }
    while hour >= 24 {
        hour -= 24;
    }
    BrokenTime { hour, minute, second }
}

/// strchr(p, '|') auf einer C-Zeichenkette; die Kette endet am ersten NUL (oder am Ende des Puffers).
fn find_sep(buf: &[u8], from: usize) -> Option<usize> {
    let mut i = from;
    while i < buf.len() && buf[i] != 0 {
        if buf[i] == b'|' {
            return Some(i);
        }
        i += 1;
    }
    None
}

fn at(buf: &[u8], i: usize) -> u8 {
    buf[i]
}

fn strlen_from(buf: &[u8], from: usize) -> usize {
    let mut i = from;
    while i < buf.len() && buf[i] != 0 {
        i += 1;
    }
    i - from
}

fn field(buf: &[u8], from: usize) -> &[u8] {
    &buf[from..from + strlen_from(buf, from)]
}

/// ParseRecordInfo(char *record_info, RecordedFlightInfo &flight); `buf` ist der Puffer ab record_info.
#[allow(clippy::ptr_arg)] // Signatur 1:1 zu C++ (std::vector&)
pub fn parse_record_info(buf: &mut Vec<u8>, flight: &mut RecordedFlightInfo) -> bool {
    let mut ri = 0usize;
    let mut p = match find_sep(buf, ri) {
        None => return false,
        Some(p) => p,
    };
    buf[p] = 0;
    p += 1;
    if at(buf, p) == 0 {
        return false;
    }
    if strlen_from(buf, ri) > 10 {
        ri = p;
        p = match find_sep(buf, ri) {
            None => return false,
            Some(p) => p,
        };
        buf[p] = 0;
        p += 1;
        if at(buf, p) == 0 {
            return false;
        }
    }
    if !parse_date(field(buf, ri), &mut flight.date) {
        return false;
    }
    ri = p;
    p = match find_sep(buf, ri) {
        None => return false,
        Some(p) => p,
    };
    buf[p] = 0;
    p += 1;
    if at(buf, p) == 0 {
        return false;
    }
    if !parse_time(field(buf, ri), &mut flight.start_time) {
        return false;
    }
    ri = p;
    p = match find_sep(buf, ri) {
        None => return false,
        Some(p) => p,
    };
    buf[p] = 0;
    p += 1;
    if at(buf, p) == 0 {
        return false;
    }
    let mut duration = BrokenTime { hour: 0, minute: 0, second: 0 };
    if !parse_time(field(buf, ri), &mut duration) {
        return false;
    }
    flight.end_time = add_time(&flight.start_time, &duration);
    true
}

/// Rückgabe von download_flight_stream: Nutzdaten der IGC-Datei bei Erfolg.
type Igc = Vec<u8>;

impl FlarmDevice<'_> {
    pub fn read_flight_info(&mut self, flight: &mut RecordedFlightInfo, env: &mut dyn Env) -> PResult<bool> {
        let header = self.prepare_frame_header(MT_GETRECORDINFO, &[]);
        self.send_start_byte()?;
        self.send_frame_header(&header, env, SEC)?;
        let mut data: Vec<u8> = Vec::new();
        let mut length = 0u16;
        let ack = self.wait_for_ack_or_nack_data(header.sequence_number, &mut data, &mut length, env, 5 * SEC)?;
        if ack != MT_ACK || length <= 2 {
            return Ok(false);
        }
        // Das Original liest die Aufzeichnungsinfo als C-Zeichenkette aus einem unbelegten Puffer; ohne Abschluss-NUL
        // läge das Lesen über das Feldende hinaus (undefiniertes Verhalten, wird nicht nachgebildet): hier endet sie definiert.
        let mut record_info: Vec<u8> = data[2..].to_vec();
        record_info.push(0);
        Ok(parse_record_info(&mut record_info, flight))
    }

    pub fn select_flight(&mut self, record_number: u8, env: &mut dyn Env) -> PResult<MessageType> {
        let data = [record_number];
        let header = self.prepare_frame_header(MT_SELECTRECORD, &data);
        self.send_start_byte()?;
        self.send_frame_header(&header, env, SEC)?;
        self.send_escaped(&data, env, SEC)?;
        self.wait_for_ack_or_nack(header.sequence_number, env, SEC)
    }

    pub fn read_flight_list(&mut self, flight_list: &mut RecordedFlightList, env: &mut dyn Env) -> PResult<bool> {
        if !self.binary_mode(env)? {
            return Ok(false);
        }
        let mut i: u8 = 0;
        while !flight_list.full() {
            let r: PResult<bool> = (|| {
                let ack_result = self.select_flight(i, env)?;
                if ack_result == MT_NACK {
                    return Ok(true);
                }
                if ack_result != MT_ACK {
                    self.mode = Mode::Unknown;
                    return Ok(false);
                }
                let mut info = RecordedFlightInfo::new();
                info.flarm = i;
                if self.read_flight_info(&mut info, env)? {
                    flight_list.append(info);
                }
                Ok(false)
            })();
            match r {
                Ok(true) => break,
                Ok(false) => {
                    if self.mode == Mode::Unknown {
                        return Ok(false);
                    }
                }
                Err(PortError::Timeout(_)) => {}
                Err(e) => return Err(e),
            }
            i = i.wrapping_add(1);
        }
        Ok(true)
    }

    /// DownloadFlight(Path, env): schreibt über eine Zwischendatei und benennt erst bei Erfolg um.
    pub fn download_flight_to_path(&mut self, path: &std::path::Path, env: &mut dyn Env) -> PResult<bool> {
        let mut tmp = path.as_os_str().to_owned();
        tmp.push(".w8c.tmp");
        let tmp = std::path::PathBuf::from(tmp);
        if std::fs::File::create(&tmp).is_err() {
            return Err(runtime("system_error"));
        }
        let r = self.download_flight_stream(env);
        match r {
            Ok(Some(igc)) => {
                let w = std::fs::write(&tmp, &igc).and_then(|_| std::fs::rename(&tmp, path));
                if w.is_err() {
                    let _ = std::fs::remove_file(&tmp);
                    return Err(runtime("system_error"));
                }
                Ok(true)
            }
            Ok(None) => {
                let _ = std::fs::remove_file(&tmp);
                Ok(false)
            }
            Err(e) => {
                let _ = std::fs::remove_file(&tmp);
                Err(e)
            }
        }
    }

    fn download_flight_stream(&mut self, env: &mut dyn Env) -> PResult<Option<Igc>> {
        let mut out: Igc = Vec::new();
        env.set_progress_range(100);
        loop {
            let header = self.prepare_frame_header(MT_GETIGCDATA, &[]);
            self.send_start_byte()?;
            self.send_frame_header(&header, env, SEC)?;
            let mut data: Vec<u8> = Vec::new();
            let mut length = 0u16;
            let ack = self.wait_for_ack_or_nack_data(header.sequence_number, &mut data, &mut length, env, 10 * SEC)?
                == MT_ACK;
            if !ack || length <= 3 {
                return Ok(None);
            }
            length -= 3;
            let progress = data[2] as u32;
            env.set_progress_position(progress.min(100));
            let last_char = *data.last().unwrap();
            let is_last = last_char == 0x1A;
            if is_last {
                length -= 1;
            }
            out.extend_from_slice(&data[3..3 + length as usize]);
            if is_last {
                break;
            }
        }
        Ok(Some(out))
    }

    /// DownloadFlight(const RecordedFlightInfo &, Path, env)
    pub fn download_flight(&mut self, flight: &RecordedFlightInfo, path: &std::path::Path, env: &mut dyn Env) -> PResult<bool> {
        if !self.binary_mode(env)? {
            return Ok(false);
        }
        let ack_result = self.select_flight(flight.flarm, env)?;
        if ack_result != MT_ACK {
            return Ok(false);
        }
        match self.download_flight_to_path(path, env) {
            Ok(true) => return Ok(true),
            Ok(false) => {}
            Err(e) => {
                self.mode = Mode::Unknown;
                return Err(e);
            }
        }
        self.mode = Mode::Unknown;
        Ok(false)
    }
}
