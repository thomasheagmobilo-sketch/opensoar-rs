// SPDX-License-Identifier: GPL-2.0-or-later
// Übersetzt aus OpenSoar/XCSoar (Copyright The XCSoar Project)

//! Device/Driver/LX/NanoLogger.cpp: Flugliste (`PLXVC,LOGBOOKSIZE`/`LOGBOOK`) und Flugdownload
//! (`PLXVC,FLIGHT`) des LXNAV Nano. Datei über FileOutputStream/BufferedOutputStream (imi_out).
use crate::decl::{RecordedFlightInfo, RecordedFlightList};
use crate::imi_out::{FileOut, Os};
use crate::nmea_reader::PortNmeaReader;
use crate::port::{port_write_nmea, runtime, Env, PResult, Port, TimeoutClock, MS, SEC};
use basis_core::time::{BrokenDate, BrokenTime};
use nmea::c_parse::strtoul;
use nmea::input_line::NmeaInputLine;

fn request_logbook_info(port: &mut dyn Port, env: &mut dyn Env) -> PResult<()> {
    port_write_nmea(port, b"PLXVC,LOGBOOKSIZE,R,", env)
}

/// -1 = Fehler; sonst Anzahl (als int wie im Original)
fn get_number_of_flights(reader: &mut PortNmeaReader, timeout: TimeoutClock) -> PResult<i32> {
    reader.flush();
    {
        let (port, env) = reader.port_env();
        request_logbook_info(port, env)?;
    }
    let response: Vec<u8>;
    loop {
        let r = match reader.expect_line(b"PLXVC,LOGBOOK", timeout)? {
            Some(r) => r,
            None => return Ok(-1),
        };
        if let Some(a) = r.strip_prefix(b",A,") {
            // alte Nano-Firmware (z. B. 2.05): "LOGBOOK,A,n"
            response = a.to_vec();
            break;
        } else if let Some(a) = r.strip_prefix(b"SIZE,A,") {
            // neue Nano-Firmware (z. B. 2.10): "LOGBOOKSIZE,A,n"
            response = a.to_vec();
            break;
        }
    }
    let (v, mut end) = strtoul(&response, 0, 10);
    let nflights = v as u32;
    if end == 0 {
        return Ok(-1);
    }
    while end < response.len() && response[end] == b',' {
        end += 1;
    }
    if end != response.len() {
        return Ok(-1);
    }
    Ok(nflights as i32)
}

fn read_date(line: &mut NmeaInputLine, date: &mut BrokenDate) -> bool {
    let buffer = line.read_str(16);
    let mut p = 0usize;
    let (v, end) = strtoul(&buffer, p, 10);
    date.day = v as u8;
    if end == p || end >= buffer.len() || buffer[end] != b'.' {
        return false;
    }
    p = end + 1;
    let (v, end) = strtoul(&buffer, p, 10);
    date.month = v as u8;
    if end == p || end >= buffer.len() || buffer[end] != b'.' {
        return false;
    }
    p = end + 1;
    let (v, end) = strtoul(&buffer, p, 10);
    date.year = v as u16;
    if end == p || end != buffer.len() {
        return false;
    }
    date.is_plausible()
}

fn read_time(line: &mut NmeaInputLine, time: &mut BrokenTime) -> bool {
    let buffer = line.read_str(10);
    let mut p = 0usize;
    let (v, end) = strtoul(&buffer, p, 10);
    time.hour = v as u8;
    if end == p || end >= buffer.len() || buffer[end] != b':' {
        return false;
    }
    p = end + 1;
    let (v, end) = strtoul(&buffer, p, 10);
    time.minute = v as u8;
    if end == p || end >= buffer.len() || buffer[end] != b':' {
        return false;
    }
    p = end + 1;
    let (v, end) = strtoul(&buffer, p, 10);
    time.second = v as u8;
    if end == p || end != buffer.len() {
        return false;
    }
    time.is_plausible()
}

fn request_logbook_contents(port: &mut dyn Port, start: u32, end: u32, env: &mut dyn Env) -> PResult<()> {
    port_write_nmea(port, format!("PLXVC,LOGBOOK,R,{},{},", start, end).as_bytes(), env)
}

fn read_filename(line: &mut NmeaInputLine, info: &mut RecordedFlightInfo) -> bool {
    let s = line.read_str(16);
    // CopyString: Text + NUL, der Rest des Feldes bleibt unberührt
    info.nano_filename[..s.len()].copy_from_slice(&s);
    info.nano_filename[s.len()] = 0;
    info.nano_filename[0] != 0
}

fn parse_logbook_content(l: &[u8], info: &mut RecordedFlightInfo) -> bool {
    let mut line = NmeaInputLine::new(l);
    line.skip();
    let mut n = 0u32;
    line.read_checked_u32(&mut n)
        && read_filename(&mut line, info)
        && read_date(&mut line, &mut info.date)
        && read_time(&mut line, &mut info.start_time)
        && read_time(&mut line, &mut info.end_time)
}

fn read_logbook_content(reader: &mut PortNmeaReader, info: &mut RecordedFlightInfo, timeout: TimeoutClock) -> PResult<bool> {
    loop {
        let line = match reader.expect_line(b"PLXVC,LOGBOOK,A,", timeout)? {
            Some(l) => l,
            None => return Ok(false),
        };
        if parse_logbook_content(&line, info) {
            return Ok(true);
        }
    }
}

fn read_logbook_contents(reader: &mut PortNmeaReader, list: &mut RecordedFlightList, mut n: u32, timeout: TimeoutClock) -> PResult<bool> {
    while n > 0 {
        n -= 1;
        // StaticArray::append(): der Eintrag ist schon angelegt, wenn das Lesen scheitert
        list.append(RecordedFlightInfo::new());
        let info = list.v.last_mut().unwrap();
        if !read_logbook_content(reader, info, timeout)? {
            return Ok(false);
        }
    }
    Ok(true)
}

fn get_logbook_contents(reader: &mut PortNmeaReader, list: &mut RecordedFlightList, start: u32, n: u32, timeout: TimeoutClock) -> PResult<bool> {
    reader.flush();
    {
        let (port, env) = reader.port_env();
        request_logbook_contents(port, start, start.wrapping_add(n), env)?;
    }
    read_logbook_contents(reader, list, n, timeout)
}

/// Nano::ReadFlightList
pub fn read_flight_list(port: &mut dyn Port, flight_list: &mut RecordedFlightList, env: &mut dyn Env) -> PResult<bool> {
    port.stop_rx_thread();
    let mut reader = PortNmeaReader::new(port, env);

    let timeout = TimeoutClock::new(2 * SEC);
    let nflights = get_number_of_flights(&mut reader, timeout)?;
    if nflights <= 0 {
        return Ok(nflights == 0);
    }
    reader.port_env().1.set_progress_range(nflights as u32);

    // Ab dem ersten Flug laden, wenn die Liste alle fasst; sonst nur die neuesten.
    let max_size = RecordedFlightList::CAPACITY as i32;
    let mut requested_tail = std::cmp::max(1, nflights - max_size + 1) as u32;

    loop {
        let room = (RecordedFlightList::CAPACITY - flight_list.v.len()) as u32;
        let remaining = (nflights as u32).wrapping_sub(requested_tail).wrapping_add(1);
        let nmax = room.min(remaining);
        if nmax == 0 {
            break;
        }
        // 8 Datensätze je Anfrage
        let nrequest = nmax.min(8);
        let timeout = TimeoutClock::new(2 * SEC);
        if !get_logbook_contents(&mut reader, flight_list, requested_tail, nrequest, timeout)? {
            return Ok(false);
        }
        requested_tail += nrequest;
        reader.port_env().1.set_progress_position(requested_tail - 1);
    }
    Ok(true)
}

fn request_flight(port: &mut dyn Port, filename: &[u8], start_row: u32, end_row: u32, env: &mut dyn Env) -> PResult<()> {
    let mut b = b"PLXVC,FLIGHT,R,".to_vec();
    b.extend_from_slice(filename);
    b.extend_from_slice(format!(",{},{},", start_row, end_row).as_bytes());
    port_write_nmea(port, &b, env)
}

fn handle_flight_line(l: &[u8], os: &mut Os, i: &mut u32, row_count_r: &mut u32) -> PResult<bool> {
    let mut line = NmeaInputLine::new(l);
    // "filename": mein Nano lässt die Spalte leer, der Wert wird ignoriert
    line.skip();
    let (mut row, mut row_count) = (0u32, 0u32);
    if !line.read_checked_u32(&mut row) || !line.read_checked_u32(&mut row_count) || row < 1 || row > row_count {
        return Ok(false);
    }
    if row != *i {
        // falscher Zeilenindex
        return Ok(false);
    }
    if *row_count_r == 0 {
        *row_count_r = row_count;
    } else if row_count != *row_count_r {
        // Änderungen der Dateigröße nicht erlaubt
        return Ok(false);
    }
    os.extend_from_slice(line.rest());
    os.extend_from_slice(b"\r\n");
    os.check().map_err(|e| runtime(&e))?;
    *i += 1;
    Ok(true)
}

fn download_flight_inner(port: &mut dyn Port, filename: &[u8], os: &mut Os, env: &mut dyn Env) -> PResult<bool> {
    let mut reader = PortNmeaReader::new(port, env);
    let mut row_count = 0u32;
    let mut i = 1u32;

    loop {
        // bis zu 32 Zeilen je Anfrage
        let mut nrequest = if row_count == 0 { 1 } else { 32 };
        if row_count > 0 {
            let remaining = row_count.wrapping_sub(i).wrapping_add(1);
            if nrequest > remaining {
                nrequest = remaining;
            }
        }
        let start = i;
        let end = start.wrapping_add(nrequest);
        let mut request_retry_count = 0u32;

        while i != end {
            if i == start {
                // Bereich beim Nano anfordern
                reader.flush();
                let (port, env) = reader.port_env();
                request_flight(port, filename, start, end, env)?;
                request_retry_count += 1;
            }
            let timeout = TimeoutClock::new(2 * SEC);
            let line = reader.expect_line(b"PLXVC,FLIGHT,A,", timeout)?;
            let ok = match line {
                Some(l) => handle_flight_line(&l, os, &mut i, &mut row_count)?,
                None => false,
            };
            if !ok {
                if request_retry_count > 5 {
                    return Ok(false);
                }
                // Daten verwerfen, die noch unterwegs sind (z. B. im Bluetooth-Stick)
                {
                    let (port, env) = reader.port_env();
                    port.full_flush(env, 200 * MS, 2 * SEC)?;
                }
                // Teile des Bereichs schon korrekt empfangen: neuen Bereich berechnen
                if i != start {
                    break;
                }
                // sonst denselben Bereich erneut anfordern
            }
        }

        if i > row_count {
            // erfolgreich fertig
            return Ok(true);
        }
        let env = reader.port_env().1;
        if start == 1 {
            // Länge der Datei jetzt bekannt
            env.set_progress_range(row_count);
        }
        env.set_progress_position(i - 1);
    }
}

/// Nano::DownloadFlight
pub fn download_flight(port: &mut dyn Port, flight: &RecordedFlightInfo, path: &std::path::Path, env: &mut dyn Env) -> PResult<bool> {
    port.stop_rx_thread();
    let fos = FileOut::create(path).map_err(|e| runtime(&e))?;
    let mut bos = Os::with_file(fos);
    let name = &flight.nano_filename;
    let n = name.iter().position(|&c| c == 0).unwrap_or(name.len());
    let success = download_flight_inner(port, &name[..n], &mut bos, env)?;
    if success {
        bos.commit().map_err(|e| runtime(&e))?;
    }
    Ok(success)
}
