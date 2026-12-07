// SPDX-License-Identifier: GPL-2.0-or-later
// Übersetzt aus OpenSoar/XCSoar (Copyright The XCSoar Project)

//! Device/Driver/LX_EOS/LXEosDownload.cpp: Flugliste und blockweiser Flugdownload des LX Eos/Era
//! (Binärprotokoll mit CRC-8, je Antwort bis zu 5 Versuche).
use crate::crc8::update_crc8;
use crate::decl::{RecordedFlightInfo, RecordedFlightList};
use crate::imi_out::{FileOut, Os};
use crate::lx_eos_declare::write_and_wait_for_ack;
use crate::port::{runtime, Env, PResult, Port, MS};
use basis_core::time::{BrokenDate, BrokenTime};

const COMMUNICATION_TIMEOUT: i64 = 3000 * MS;
const MAX_ATTEMPT: u32 = 5;

/// Bis zu 5 Versuche; jede Ausnahme (auch Abbruch) wird bis zum letzten Versuch verschluckt.
fn with_retries<T>(mut f: impl FnMut() -> PResult<T>) -> PResult<T> {
    let mut attempt = 1;
    loop {
        match f() {
            Ok(v) => return Ok(v),
            Err(e) if attempt == MAX_ATTEMPT => return Err(e),
            Err(_) => attempt += 1,
        }
    }
}

fn le16(b: &[u8]) -> u16 {
    u16::from_le_bytes([b[0], b[1]])
}

fn le32(b: &[u8]) -> u32 {
    u32::from_le_bytes([b[0], b[1], b[2], b[3]])
}

/// LXEosDevice::ReadFlightList
pub fn read_flight_list(port: &mut dyn Port, flight_list: &mut RecordedFlightList, env: &mut dyn Env) -> bool {
    port.stop_rx_thread();
    env.set_progress_range(1);
    env.set_progress_position(0);
    let r: PResult<()> = (|| {
        let mut flight_count = get_number_of_flights(port, env)? as usize;
        // Maximum number of flights to be obtained is limited by length of the list
        if flight_count > RecordedFlightList::CAPACITY {
            flight_count = RecordedFlightList::CAPACITY;
        }
        env.set_progress_range(flight_count as u32 + 1);
        env.set_progress_position(1);
        for i in 0..flight_count {
            let flight = with_retries(|| get_flight_info(port, i as u8 + 1, env))?;
            flight_list.append(flight);
            env.set_progress_position(i as u32 + 2);
        }
        Ok(())
    })();
    port.start_rx_thread();
    r.is_ok()
}

/// LXEosDevice::DownloadFlight. Fehler beim Anlegen der Datei werden (wie im Original) nicht gefangen.
pub fn download_flight(
    port: &mut dyn Port,
    flight: &RecordedFlightInfo,
    path: &std::path::Path,
    env: &mut dyn Env,
) -> PResult<bool> {
    let fos = FileOut::create(path).map_err(|e| runtime(&e))?;
    let mut bos = Os::with_file(fos);
    port.stop_rx_thread();
    let flight_id = flight.lx_eos_flight_id;
    let file_size = flight.lx_eos_file_size;
    let mut bytes_remaining = file_size;
    env.set_progress_range(100);
    env.set_progress_position(0);
    let r: PResult<()> = (|| {
        // Download blocks until remaining bytes reach zero
        let mut block_id: u16 = 0;
        while bytes_remaining > 0 {
            let block = with_retries(|| get_flight_log_block(port, flight_id, block_id, env))?;
            bos.extend_from_slice(&block);
            bos.check().map_err(|e| runtime(&e))?;
            // Make sure that bytes remaining cannot underflow
            if block.len() as u64 > bytes_remaining as u64 {
                return Err(runtime("Oversize read"));
            }
            bytes_remaining -= block.len() as u32;
            // Progress in percents downloaded
            let progress = 100.0f32 * (1.0f32 - bytes_remaining as f32 / file_size as f32);
            env.set_progress_position(progress.floor() as u32);
            block_id = block_id.wrapping_add(1);
        }
        port.flush();
        // Flush buffered data to the file before committing, otherwise the last bytes are lost.
        bos.commit().map_err(|e| runtime(&e))?;
        env.set_progress_position(100);
        Ok(())
    })();
    port.start_rx_thread();
    Ok(r.is_ok())
}

fn get_number_of_flights(port: &mut dyn Port, env: &mut dyn Env) -> PResult<u8> {
    // Request: alle Bytes konstant
    write_and_wait_for_ack(port, &[0x02, 0xF2, 0x1F], env)?;
    // Read response (ACK byte already read)
    let mut response = [0x06u8, 0, 0];
    port.full_read_single(&mut response[1..], env, COMMUNICATION_TIMEOUT)?;
    if update_crc8(&response, 0xFF) != 0 {
        return Err(runtime("Bad CRC"));
    }
    Ok(response[1])
}

fn get_flight_info(port: &mut dyn Port, index: u8, env: &mut dyn Env) -> PResult<RecordedFlightInfo> {
    // (Die Prüfung "Invalid index" für 0 ist von ReadFlightList aus unerreichbar.)
    let mut req = [0x02, 0xF0, index, 0];
    req[3] = update_crc8(&req[..3], 0xFF);
    write_and_wait_for_ack(port, &req, env)?;
    let mut info = [0u8; 94];
    info[0] = 0x06;
    port.full_read_single(&mut info[1..], env, COMMUNICATION_TIMEOUT)?;
    if update_crc8(&info, 0xFF) != 0 {
        return Err(runtime("Bad CRC"));
    }
    // Flight ID for downloading is the index (1 = newest), not the ID from this message
    let mut flight = RecordedFlightInfo::new();
    flight.lx_eos_flight_id = index as u16;
    flight.date = BrokenDate::from_julian_date(le32(&info[13..17]));
    flight.start_time = second_of_day(le32(&info[17..21]));
    flight.end_time = second_of_day(le32(&info[21..25]));
    flight.lx_eos_file_size = le32(&info[89..93]);
    Ok(flight)
}

/// BrokenTime::FromSecondOfDay ohne die Assertion (im Original ausgeschaltet): Felder auf u8 gekürzt.
fn second_of_day(s: u32) -> BrokenTime {
    let hour = s / 3600;
    let second_of_hour = s % 3600;
    BrokenTime { hour: hour as u8, minute: (second_of_hour / 60) as u8, second: (second_of_hour % 60) as u8 }
}

fn get_flight_log_block(port: &mut dyn Port, flight_id: u16, block_id: u16, env: &mut dyn Env) -> PResult<Vec<u8>> {
    let mut req = [0x02, 0xF1, 0, 0, 0, 0, 0];
    req[2..4].copy_from_slice(&flight_id.to_le_bytes());
    req[4..6].copy_from_slice(&block_id.to_le_bytes());
    req[6] = update_crc8(&req[..6], 0xFF);
    write_and_wait_for_ack(port, &req, env)?;
    // The ACK byte was already read, read remaining bytes of header
    let mut header = [0x06u8, 0, 0, 0, 0];
    port.full_read_single(&mut header[1..], env, COMMUNICATION_TIMEOUT)?;
    // Check that received ID matches the requested one
    if le16(&header[3..5]) != block_id {
        return Err(runtime("Bad ID"));
    }
    let mut block = vec![0u8; le16(&header[1..3]) as usize];
    port.full_read_single(&mut block, env, COMMUNICATION_TIMEOUT)?;
    let mut crc_byte = [0u8; 1];
    port.wait_and_read(&mut crc_byte, env, COMMUNICATION_TIMEOUT)?;
    // Message has 3 parts: header, block, and CRC byte; CRC over all of it must be 0x00
    let crc = update_crc8(&header, 0xFF);
    let crc = update_crc8(&block, crc);
    if update_crc8(&crc_byte, crc) != 0 {
        return Err(runtime("Bad CRC"));
    }
    Ok(block)
}
