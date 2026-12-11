// SPDX-License-Identifier: GPL-2.0-or-later
// Übersetzt aus OpenSoar/XCSoar (Copyright The XCSoar Project)

//! Device/Driver/Volkslogger/Logger.cpp
//! Die Ausgabedatei ist ein Byte-Vektor: `out` enthält nach dem Aufruf den Dateiinhalt;
//! `open_ok = false` bildet ein fehlgeschlagenes `fopen` nach.

use crate::decl::{RecordedFlightInfo, RecordedFlightList};
use crate::port::*;
use crate::vl_grecord::print_g_record;
use crate::vl_protocol as proto;
use crate::vl_vlconv::{conv_dir, convert_gcs, DirEntry};
use basis_core::time::{BrokenDate, BrokenTime};

pub const VLAPI_LOG_MEMSIZE: usize = 81920;

fn convert_directory_to_recorded_flight_list(
    dir: &[DirEntry],
    flight_list: &mut RecordedFlightList,
) -> bool {
    let mut flight_info = RecordedFlightInfo {
        date: BrokenDate::new(0, 0, 0),
        start_time: BrokenTime::new(0, 0, 0),
        end_time: BrokenTime::new(0, 0, 0),
        imi: 0,
        volkslogger: 0,
        flarm: 0,
        cai302: 0,
        nano_filename: [0; 16],
        lx_eos_flight_id: 0,
        lx_eos_file_size: 0,
    };
    let mut i = 0usize;
    while i < dir.len() && !flight_list.full() {
        let flight = &dir[i];
        // Nur Logs mit erkanntem Start anzeigen
        if flight.takeoff == 1 {
            if !flight.firsttime.is_plausible() || !flight.lasttime.is_plausible() {
                return false;
            }
            flight_info.date = BrokenDate::new(
                flight.firsttime.date.year as u32,
                flight.firsttime.date.month as u32,
                flight.firsttime.date.day as u32,
            );
            flight_info.start_time = BrokenTime::new(
                flight.firsttime.time.hour as u32,
                flight.firsttime.time.minute as u32,
                flight.firsttime.time.second as u32,
            );
            flight_info.end_time = BrokenTime::new(
                flight.lasttime.time.hour as u32,
                flight.lasttime.time.minute as u32,
                flight.lasttime.time.second as u32,
            );
            flight_info.volkslogger = i as u8;
            flight_list.v.push(flight_info);
        }
        i += 1;
    }
    true
}

/// Abweichung vom Original (w32): `conv_dir`/`convert_gcs` lesen bei beschädigten oder überlangen Daten hinter
/// den Datenpuffer (undefiniert). Der Port legt dahinter eine Reserve aus 0xff an, die jeden Durchlauf beendet.
const RESERVE: usize = 512;

fn read_flight_list_inner(
    port: &mut dyn Port,
    flight_list: &mut RecordedFlightList,
    env: &mut dyn Env,
) -> PResult<bool> {
    env.set_progress_range(10);
    proto::connect_and_flush(port, env, 20 * SEC)?;
    env.set_progress_position(3);

    let mut dirbuffer = vec![0xffu8; VLAPI_LOG_MEMSIZE + RESERVE];
    let data_length = proto::read_flight_list(port, env, &mut dirbuffer, VLAPI_LOG_MEMSIZE)?;
    if data_length <= 0 {
        return Ok(data_length == 0);
    }

    let mut directory: Vec<DirEntry> = Vec::new();
    if !conv_dir(&mut directory, &dirbuffer, data_length as usize) {
        return Ok(false);
    }
    if directory.is_empty() {
        return Ok(true);
    }
    env.set_progress_position(8);
    if !convert_directory_to_recorded_flight_list(&directory, flight_list) {
        return Ok(false);
    }
    env.set_progress_position(10);
    Ok(true)
}

fn download_flight_inner(
    port: &mut dyn Port,
    bulkrate: u32,
    flight: &RecordedFlightInfo,
    open_ok: bool,
    out: &mut Vec<u8>,
    env: &mut dyn Env,
) -> PResult<bool> {
    proto::connect_and_flush(port, env, 20 * SEC)?;
    let mut logbuffer = vec![0xffu8; VLAPI_LOG_MEMSIZE + RESERVE];
    let length = proto::read_flight(
        port,
        bulkrate,
        env,
        flight.volkslogger as u32,
        true,
        &mut logbuffer,
        VLAPI_LOG_MEMSIZE,
    )?;
    if length == 0 {
        return Ok(false);
    }
    if !open_ok {
        return Ok(false);
    }
    let r = convert_gcs(out, &logbuffer, length, true);
    if r == 0 {
        return Ok(false);
    }
    print_g_record(out, &logbuffer, r);
    Ok(true)
}

fn with_io_baud<T>(
    port: &mut dyn Port,
    f: impl FnOnce(&mut dyn Port) -> PResult<T>,
) -> PResult<T> {
    port.stop_rx_thread();
    let mut old_baud_rate = port.get_baudrate();
    if old_baud_rate == 9600 {
        old_baud_rate = 0;
    } else if old_baud_rate != 0 {
        port.set_baudrate(9600);
    }
    let success = f(port)?;
    if old_baud_rate != 0 {
        port.set_baudrate(old_baud_rate);
    }
    Ok(success)
}

pub fn read_flight_list(
    port: &mut dyn Port,
    flight_list: &mut RecordedFlightList,
    env: &mut dyn Env,
) -> PResult<bool> {
    with_io_baud(port, |p| read_flight_list_inner(p, flight_list, env))
}

pub fn download_flight(
    port: &mut dyn Port,
    bulkrate: u32,
    flight: &RecordedFlightInfo,
    open_ok: bool,
    out: &mut Vec<u8>,
    env: &mut dyn Env,
) -> PResult<bool> {
    with_io_baud(port, |p| download_flight_inner(p, bulkrate, flight, open_ok, out, env))
}
