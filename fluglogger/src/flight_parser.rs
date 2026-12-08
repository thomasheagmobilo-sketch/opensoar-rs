// SPDX-License-Identifier: GPL-2.0-or-later
// Übersetzt aus OpenSoar/XCSoar (Copyright The XCSoar Project)

//! Logger/FlightParser.hpp + FlightParser.cpp: liest das Flugbuch von `FlightLogger`.

use basis_core::time::{BrokenDate, BrokenDateTime, BrokenTime};
use igc::cscan::{Scanner, cstr};
use profile_core::line_reader::BufferedReader;

/// FlightInfo.hpp
#[derive(Clone, Copy, Debug)]
pub struct FlightInfo {
    pub date: BrokenDate,
    pub start_time: BrokenTime,
    pub end_time: BrokenTime,
}

/// Zeilenquelle (`NLineReader::ReadLine`); `None` = Ende.
pub trait LineSource {
    fn read_line(&mut self) -> Option<Vec<u8>>;
}

impl LineSource for BufferedReader<'_> {
    fn read_line(&mut self) -> Option<Vec<u8>> {
        BufferedReader::read_line(self)
    }
}

pub struct FlightParser<R: LineSource> {
    reader: R,
    /// zurückgelegte Zeile (im Original ein Zeiger in den Lesepuffer)
    last: Option<Vec<u8>>,
    current_line: Vec<u8>,
}

impl<R: LineSource> FlightParser<R> {
    pub fn new(reader: R) -> Self {
        Self { reader, last: None, current_line: vec![] }
    }

    pub fn read(&mut self, flight: &mut FlightInfo) -> bool {
        flight.date = BrokenDate::invalid();
        flight.start_time = BrokenTime::invalid();
        flight.end_time = BrokenTime::invalid();

        loop {
            let mut dt = BrokenDateTime::invalid();
            let Some(line) = self.read_line_dt(&mut dt) else {
                return flight.start_time.is_plausible();
            };

            if line == b"start" {
                if flight.start_time.is_plausible() {
                    /* this is the next flight: unread this line, return */
                    self.last = Some(self.current_line.clone());
                    return true;
                }

                flight.date = dt.date;
                flight.start_time = dt.time;
            } else if line == b"landing" {
                if flight.date.is_plausible() {
                    // we have a start date/time
                    let duration = dt.difference(&BrokenDateTime::from_date_time(flight.date, flight.start_time));
                    if (0..=14 * 3600).contains(&duration) {
                        // landing entry is likely belonging to start entry
                        flight.end_time = dt.time;
                    } else {
                        // landing time only since duration is improbable
                        self.last = Some(self.current_line.clone());
                    }
                    return true;
                } else {
                    flight.date = dt.date;
                }

                flight.end_time = dt.time;
                return true;
            }
        }
    }

    fn read_line(&mut self) -> Option<Vec<u8>> {
        match self.last.take() {
            Some(l) => Some(l),
            None => self.reader.read_line(),
        }
    }

    /// `ReadLine(BrokenDateTime &dt)`: liefert den Rest nach dem ersten Leerzeichen.
    fn read_line_dt(&mut self, dt: &mut BrokenDateTime) -> Option<Vec<u8>> {
        while let Some(line) = self.read_line() {
            self.current_line = line.clone();
            let c = cstr(&line);

            let Some(space) = c.iter().position(|&b| b == b' ') else { continue };

            if let Some(parsed) = scan_date_time(c) {
                *dt = parsed;
                if dt.is_plausible() {
                    return Some(c[space + 1..].to_vec());
                }
            }
        }
        None
    }
}

/// `sscanf(line, "%04u-%02u-%02uT%02u:%02u:%02u", ...) == 6`
fn scan_date_time(line: &[u8]) -> Option<BrokenDateTime> {
    let mut s = Scanner::new(line);
    let year = s.read_u32(4).ok()?;
    s.expect(b'-').ok()?;
    let month = s.read_u32(2).ok()?;
    s.expect(b'-').ok()?;
    let day = s.read_u32(2).ok()?;
    s.expect(b'T').ok()?;
    let hour = s.read_u32(2).ok()?;
    s.expect(b':').ok()?;
    let minute = s.read_u32(2).ok()?;
    s.expect(b':').ok()?;
    let second = s.read_u32(2).ok()?;
    // Zuweisung an uint16_t/uint8_t schneidet ab
    Some(BrokenDateTime::from_parts(year as u16, month as u8, day as u8, hour as u8, minute as u8, second as u8, 0))
}
