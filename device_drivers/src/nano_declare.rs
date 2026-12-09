// SPDX-License-Identifier: GPL-2.0-or-later
// Übersetzt aus OpenSoar/XCSoar (Copyright The XCSoar Project)

//! Device/Driver/LX/NanoDeclare.cpp: Aufgabendeklaration an den LXNAV Nano (`$PLXVC,DECL,W,...`,
//! Quittung `PLXVC,DECL,C,<zeile>`). `BrokenDateTime::NowUTC()` ist die Wanduhr; `declare_at` nimmt die
//! Zeit als Parameter (Prüfbarkeit), `declare` liest sie wie das Original.
use crate::decl::Declaration;
use crate::nmea_reader::PortNmeaReader;
use crate::port::{port_write_nmea, Env, PResult, Port, TimeoutClock, SEC};
use basis_core::calendar::SystemClock;
use basis_core::time::broken_date_time::BrokenDateTime;
use igc::generator::{
    format_igc_task_timestamp, format_igc_task_turn_point, igc_make_task_landing, igc_make_task_takeoff,
};

/// StaticString<256>::Format: auf 255 Zeichen gekürzt.
fn trunc255(mut v: Vec<u8>) -> Vec<u8> {
    v.truncate(255);
    v
}

fn write_decl(reader: &mut PortNmeaReader, row: u32, n_rows: u32, content: &[u8]) -> PResult<bool> {
    // Format("$PLXVC,DECL,W,%u,%u,%s"): der Puffer beginnt selbst mit '$' (PortWriteNMEA setzt ein weiteres davor)
    let mut buffer = format!("$PLXVC,DECL,W,{},{},", row, n_rows).into_bytes();
    buffer.extend_from_slice(content);
    let buffer = trunc255(buffer);
    {
        let (port, env) = reader.port_env();
        port_write_nmea(port, &buffer, env)?;
    }
    let expected = format!("PLXVC,DECL,C,{}", row).into_bytes();
    let response = reader.expect_line(&expected, TimeoutClock::new(2 * SEC))?;
    Ok(match response {
        Some(r) => r.is_empty() || r[0] == b',',
        None => false,
    })
}

fn write_decl_string(reader: &mut PortNmeaReader, row: u32, n_rows: u32, prefix: &[u8], value: &[u8]) -> PResult<bool> {
    let mut b = prefix.to_vec();
    b.extend_from_slice(value);
    write_decl(reader, row, n_rows, &trunc255(b))
}

fn write_decl_meta(reader: &mut PortNmeaReader, d: &Declaration, total_size: u32) -> PResult<bool> {
    Ok(write_decl_string(reader, 1, total_size, b"HFPLTPILOT:", &d.pilot_name)?
        && write_decl_string(reader, 2, total_size, b"HFCM2CREW2:", &d.copilot_name)?
        && write_decl_string(reader, 3, total_size, b"HFGTYGLIDERTYPE:", &d.aircraft_type)?
        && write_decl_string(reader, 4, total_size, b"HFGIDGLIDERID:", &d.aircraft_registration)?
        && write_decl_string(reader, 5, total_size, b"HFCIDCOMPETITIONID:", &d.competition_id)?
        && write_decl(reader, 6, total_size, b"HFCCLCOMPETITIONCLASS:")?)
}

fn begin_declaration(reader: &mut PortNmeaReader, d: &Declaration, total_size: u32, now: &BrokenDateTime) -> PResult<bool> {
    if !write_decl_meta(reader, d, total_size)? {
        return Ok(false);
    }
    let buffer = format_igc_task_timestamp(now, total_size - 2);
    if !write_decl(reader, 7, total_size, &buffer)? {
        return Ok(false);
    }
    write_decl(reader, 8, total_size, igc_make_task_takeoff())
}

/// Nano::Declare mit vorgegebener Uhrzeit.
pub fn declare_at(port: &mut dyn Port, declaration: &Declaration, env: &mut dyn Env, now: &BrokenDateTime) -> PResult<bool> {
    const PREFIX_SIZE: u32 = 8;
    const SUFFIX_SIZE: u32 = 1;
    let task_size = declaration.size() as u32;
    let total_size = PREFIX_SIZE + task_size + SUFFIX_SIZE;

    env.set_progress_range(total_size);
    port.stop_rx_thread();
    let mut reader = PortNmeaReader::new(port, env);

    if !begin_declaration(&mut reader, declaration, total_size, now)? {
        return Ok(false);
    }

    let mut i = PREFIX_SIZE + 1;
    for tp in &declaration.turnpoints {
        let buffer = format_igc_task_turn_point(128, &tp.waypoint.location, &tp.waypoint.name);
        if !write_decl(&mut reader, i, total_size, &buffer)? {
            return Ok(false);
        }
        i += 1;
    }
    debug_assert_eq!(i, total_size);

    write_decl(&mut reader, total_size, total_size, igc_make_task_landing())
}

/// Nano::Declare (Uhrzeit: `BrokenDateTime::NowUTC()`).
pub fn declare<C: SystemClock>(port: &mut dyn Port, declaration: &Declaration, env: &mut dyn Env) -> PResult<bool> {
    declare_at(port, declaration, env, &BrokenDateTime::now_utc::<C>())
}
