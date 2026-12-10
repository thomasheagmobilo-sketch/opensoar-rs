// SPDX-License-Identifier: GPL-2.0-or-later
// Übersetzt aus OpenSoar/XCSoar (Copyright The XCSoar Project)

//! Device/Driver/IMI/Protocol/Protocol.hpp/.cpp

use crate::decl::{Declaration, RecordedFlightInfo, RecordedFlightList};
use crate::imi_communication::*;
use crate::imi_conversion::*;
use crate::imi_igc::*;
use crate::imi_types::*;
use crate::port::*;
use basis_core::time::BrokenTime;

pub fn connect(ctx: &mut ImiCtx, port: &mut dyn Port, env: &mut dyn Env) -> PResult<bool> {
    // `_info` wird im Original nur geschrieben, nie gelesen
    ctx.serial_number = 0;

    let mut i: u32 = 0;
    loop {
        port.flush();
        send(ctx, port, env, MSG_CFG_HELLO, &[], 0, 0, 0)?;
        let msg = match receive(port, env, 2 * SEC, 0) {
            Ok(m) => m,
            Err(PortError::Timeout(m)) => {
                if i >= 3 {
                    return Err(PortError::Timeout(m));
                }
                i += 1;
                continue;
            }
            Err(e) => return Err(e),
        };

        if msg.msg_id == MSG_ACK_INVSTATE && i < 10 {
            env.sleep(SEC);
            port.flush();
            i += 1;
            continue;
        }

        if msg.msg_id != MSG_CFG_HELLO {
            return Err(runtime("No HELLO response"));
        }
        ctx.serial_number = msg.sn;
        break;
    }

    let mut baud_rate = port.get_baudrate();
    if baud_rate == 0 {
        baud_rate = 9600;
    }
    send(ctx, port, env, MSG_CFG_STARTCONFIG, &[], imicomm_bigparam1(baud_rate), imicomm_bigparam2(baud_rate) as u16, 0)?;

    for _ in 0..4 {
        send(ctx, port, env, MSG_CFG_DEVICEINFO, &[], 0, 0, 0)?;
        let msg = receive(port, env, 2 * SEC, SIZEOF_DEVICE_INFO as u32)?;
        if msg.msg_id == MSG_ACK_NOTCONFIG {
            return Ok(false);
        }
        if msg.msg_id != MSG_CFG_DEVICEINFO {
            continue;
        }
        if msg.payload_size as usize == SIZEOF_DEVICE_INFO {
            // memcpy in _info (nie gelesen)
        } else if msg.payload_size == 16 {
            // old version of the structure
        } else {
            return Err(runtime("Invalid DEVICEINFO response"));
        }
        return Ok(true);
    }
    Ok(false)
}

/// Baut die TDeclaration (768 Bytes) aus der Deklaration (ohne Senden). Der Prüftreiber gibt sie aus.
pub fn build_declaration(decl: &Declaration) -> [u8; SIZEOF_DECLARATION] {
    let mut imi = [0u8; SIZEOF_DECLARATION];
    convert_to_char(&decl.pilot_name, &mut imi[H_PLT..], IMIDECL_PLT_LENGTH);
    convert_to_char(&decl.aircraft_type, &mut imi[H_GTY..], IMIDECL_GTY_LENGTH);
    convert_to_char(&decl.aircraft_registration, &mut imi[H_GID..], IMIDECL_GID_LENGTH);
    convert_to_char(&decl.competition_id, &mut imi[H_CID..], IMIDECL_CID_LENGTH);
    convert_to_char(b"XCSOARTASK", &mut imi[H_TSK_NAME..], IMIDECL_TASK_NAME_LENGTH);

    let wp_get = |imi: &[u8; SIZEOF_DECLARATION], i: usize| {
        let mut w = TWaypoint::zeroed();
        w.raw.copy_from_slice(&imi[D_WP + 32 * i..D_WP + 32 * i + 32]);
        w
    };
    let wp_put = |imi: &mut [u8; SIZEOF_DECLARATION], i: usize, w: &TWaypoint| {
        imi[D_WP + 32 * i..D_WP + 32 * i + 32].copy_from_slice(&w.raw);
    };

    let mut w = wp_get(&imi, 0);
    convert_waypoint(&decl.turnpoints[0].waypoint, &mut w);
    wp_put(&mut imi, 0, &w);

    let size = decl.size();
    for i in 0..size {
        let mut w = wp_get(&imi, i + 1);
        convert_waypoint(&decl.turnpoints[i].waypoint, &mut w);
        convert_oz(&decl.turnpoints[i], i == 0, i == size - 1, &mut w);
        wp_put(&mut imi, i + 1, &w);
    }

    let mut w = wp_get(&imi, size + 1);
    convert_waypoint(&decl.turnpoints[size - 1].waypoint, &mut w);
    wp_put(&mut imi, size + 1, &w);
    imi
}

pub fn declaration_write(ctx: &ImiCtx, port: &mut dyn Port, decl: &Declaration, env: &mut dyn Env) -> PResult<()> {
    let imi = build_declaration(decl);
    send_ret(ctx, port, env, MSG_DECLARATION, &imi, MSG_ACK_SUCCESS, 0, 0xFF, 0, 0, 2 * SEC, 4)?;
    Ok(())
}

pub fn read_flight_list(
    ctx: &ImiCtx,
    port: &mut dyn Port,
    flight_list: &mut RecordedFlightList,
    env: &mut dyn Env,
) -> PResult<bool> {
    flight_list.v.clear();

    let mut address: u16 = 0;
    let mut address_stop: u16 = 0xFFFF;
    let mut count: u8 = 1;
    let mut total_count: u8 = 0;

    loop {
        let msg = send_ret(
            ctx, port, env, MSG_FLIGHT_INFO, &[], MSG_FLIGHT_INFO, 0xFFFF, total_count, address, address_stop, 2 * SEC, 6,
        )?;

        total_count = msg.parameter1;
        address = msg.parameter2;
        address_stop = msg.parameter3;

        env.set_progress_range(total_count as u32);
        env.set_progress_position(count as u32);

        for i in 0..(msg.payload_size as usize / SIZEOF_FLIGHT_INFO) {
            let fi = &msg.payload[i * SIZEOF_FLIGHT_INFO..(i + 1) * SIZEOF_FLIGHT_INFO];
            let start = convert_to_date_time(rd32(fi, FI_START));
            let end = convert_to_date_time(rd32(fi, FI_FINISH));
            flight_list.v.push(RecordedFlightInfo {
                date: start.date,
                start_time: start.time,
                end_time: BrokenTime { hour: end.time.hour, minute: end.time.minute, second: end.time.second },
                imi: rd32(fi, FI_ADDRESS),
                volkslogger: 0,
                flarm: 0,
                cai302: 0,
                nano_filename: [0; 16],
                lx_eos_flight_id: 0,
                lx_eos_file_size: 0,
            });
            if flight_list.full() {
                break;
            }
        }

        if msg.payload_size == 0 || address == 0xFFFF || flight_list.full() {
            return Ok(true);
        }
        count = count.wrapping_add(1);
    }
}

/// FlightDownload: schreibt wie das Original über FileOutputStream + BufferedOutputStream (imi_out.rs):
/// tmp-Datei, gepufferte Writes, Commit per rename; Schreibfehler beenden den Ablauf sofort.
pub fn flight_download(
    ctx: &mut ImiCtx,
    port: &mut dyn Port,
    flight_info: &RecordedFlightInfo,
    path: &std::path::Path,
    env: &mut dyn Env,
) -> PResult<bool> {
    let mut flight = [0u8; SIZEOF_FLIGHT];
    if !flash_read(ctx, port, &mut flight, flight_info.imi, SIZEOF_FLIGHT as u32, env)? {
        return Ok(false);
    }

    // FileOutputStream fos(path); BufferedOutputStream bos(fos): tmp-Datei, Fehlertexte wie im Original
    let fos = crate::imi_out::FileOut::create(path).map_err(|m| runtime(&m))?;
    let mut bos: Os = Os::with_file(fos);

    let fixes_count = (COMM_MAX_PAYLOAD_SIZE / SIZEOF_FIX) as u32;
    let mut fix_buffer = vec![0u8; fixes_count as usize * SIZEOF_FIX];

    write_header(&mut ctx.igc, &mut bos, &flight[..SIZEOF_DECLARATION], flight[FL_SIGNATURE + SG_TAMPERED]);
    bos.check().map_err(|m| runtime(&m))?;

    let mut noenl: i32 = 0;
    if (flight[H_SENSOR] as u32 & IMINO_ENL_MASK) != 0 {
        noenl = 1;
    }

    let mut address: u32 = flight_info.imi.wrapping_add(SIZEOF_FLIGHT as u32);
    let mut fixes_remains: u32 = rd32(&flight, FL_FINISH + FF_FIXES);
    env.set_progress_range(fixes_remains);
    let mut position: u32 = 0;
    while fixes_remains != 0 {
        let mut fixes_to_read = fixes_remains;
        if fixes_to_read > fixes_count {
            fixes_to_read = fixes_count;
        }
        if !flash_read(ctx, port, &mut fix_buffer, address, fixes_to_read * SIZEOF_FIX as u32, env)? {
            return Ok(false);
        }
        for i in 0..fixes_to_read as usize {
            let mut p_fix = [0u8; SIZEOF_FIX];
            p_fix.copy_from_slice(&fix_buffer[i * SIZEOF_FIX..(i + 1) * SIZEOF_FIX]);
            if imiis_fix(get_bits(&p_fix, 0, 3) as u32) {
                write_fix(&mut ctx.igc, &mut bos, &p_fix, false, noenl);
                bos.check().map_err(|m| runtime(&m))?;
            }
        }
        address = address.wrapping_add(fixes_to_read * SIZEOF_FIX as u32);
        fixes_remains -= fixes_to_read;
        position += fixes_to_read;
        env.set_progress_position(position);
    }

    write_signature(&mut bos, &flight[FL_SIGNATURE..], rd16(&flight, H_SN));
    bos.check().map_err(|m| runtime(&m))?;

    bos.commit().map_err(|m| runtime(&m))?;
    Ok(true)
}

pub fn disconnect(ctx: &ImiCtx, port: &mut dyn Port, env: &mut dyn Env) -> PResult<()> {
    send(ctx, port, env, MSG_CFG_BYE, &[], 0, 0, 0)
}
