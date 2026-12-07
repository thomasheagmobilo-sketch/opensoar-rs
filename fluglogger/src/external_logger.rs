// SPDX-License-Identifier: GPL-2.0-or-later
// Übersetzt aus OpenSoar/XCSoar (Copyright The XCSoar Project)

//! Logger/ExternalLogger.cpp: die UI- und geräte-freien Teile (`ReadIGCMetaData`,
//! `GetFlightNumber`, Listenzeile und Dateiname). `Declare`, `DownloadFlightFrom` und die
//! Auftragsklassen (Dialoge, Geräte, Threads) sind nicht übersetzt.

use basis_core::time::BrokenDate;
use device_drivers::decl::{RecordedFlightInfo, RecordedFlightList};
use igc::cscan::cstr;
use igc::igc_header::IgcHeader;
use igc::igc_parser::{igc_parse_date_record, igc_parse_header};
use profile_core::line_reader::BufferedReader;

/// `ReadIGCMetaData(path, header, date)`: `file` ist der Dateiinhalt, `None` bei nicht lesbarer Datei.
pub fn read_igc_meta_data(file: Option<&[u8]>, header: &mut IgcHeader, date: &mut BrokenDate, today_utc: BrokenDate) {
    header.manufacturer = [b'X', b'X', b'X', 0];
    header.id = [b'0', b'0', b'0', 0];
    header.flight = 0;

    let Some(file) = file else {
        *date = today_utc;
        return;
    };
    let mut reader = BufferedReader::new(file);

    if let Some(line) = reader.read_line() {
        igc_parse_header(cstr(&line), header);
    }

    match reader.read_line() {
        Some(line) if igc_parse_date_record(cstr(&line), date) => {}
        _ => *date = today_utc,
    }
}

/// `GetFlightNumber`: 1-99, Flugnummer des Tages.
pub fn get_flight_number(flight_list: &RecordedFlightList, flight: &RecordedFlightInfo) -> u32 {
    let mut flight_number = 1;
    for f in &flight_list.v {
        if flight.date == f.date && time_gt(&flight.start_time, &f.start_time) {
            flight_number += 1;
        }
    }
    flight_number
}

/// `BrokenTime::operator>`
fn time_gt(a: &basis_core::time::BrokenTime, b: &basis_core::time::BrokenTime) -> bool {
    a.hour > b.hour
        || (a.hour == b.hour && (a.minute > b.minute || (a.minute == b.minute && a.second > b.second)))
}

/// Zeile der Flugauswahl (`ShowFlightList`): `%04u/%02u/%02u %02u:%02u-%02u:%02u`.
pub fn flight_list_line(flight: &RecordedFlightInfo) -> String {
    format!(
        "{:04}/{:02}/{:02} {:02}:{:02}-{:02}:{:02}",
        flight.date.year as u32,
        flight.date.month as u32,
        flight.date.day as u32,
        flight.start_time.hour as u32,
        flight.start_time.minute as u32,
        flight.end_time.hour as u32,
        flight.end_time.minute as u32
    )
}
