// SPDX-License-Identifier: GPL-2.0-or-later
// Übersetzt aus OpenSoar/XCSoar (Copyright The XCSoar Project)

//! Device/Driver/Volkslogger/Declare.cpp

use crate::decl::{Declaration, Shape, TurnPoint, Waypoint};
use crate::port::*;
use crate::vl_dbbconv::{Dbb, FRM_BEG, FRM_SIZE};
use crate::vl_protocol as proto;
use crate::vl_vlapi2::{self as api, DclWpt, Wpt};

/// CopyToNarrowBuffer: strncpy(dest, src, max-1); dest[max-1] = 0 (src = Text bis NUL).
pub fn copy_to_narrow_buffer(dest: &mut [u8], max_size: usize, src: &[u8]) {
    let n = max_size - 1;
    let mut i = 0;
    while i < n && i < src.len() && src[i] != 0 {
        dest[i] = src[i];
        i += 1;
    }
    while i < n {
        dest[i] = 0;
        i += 1;
    }
    dest[max_size - 1] = 0;
}

fn copy_waypoint(dest: &mut Wpt, src: &Waypoint) {
    copy_to_narrow_buffer(&mut dest.name, 7, &src.name);
    dest.location = src.location;
}

fn copy_turn_point(dest: &mut DclWpt, src: &TurnPoint) {
    copy_waypoint(&mut dest.wpt, &src.waypoint);
    match src.shape {
        Shape::Cylinder => {
            dest.oztyp = api::OZTYP_CYLSKT;
            dest.rz = src.radius;
            dest.rs = 0;
        }
        Shape::DaecKeyhole => {
            dest.oztyp = api::OZTYP_CYLSKT;
            dest.rs = 10000;
            dest.lw = 10000;
            dest.rz = 500;
        }
        Shape::Sector => {
            dest.oztyp = api::OZTYP_CYLSKT;
            dest.rs = src.radius;
            dest.rz = 0;
        }
        Shape::Line => {
            dest.oztyp = api::OZTYP_LINE;
            dest.lw = (src.radius.wrapping_mul(2)) / 1000;
            dest.rz = 0;
            dest.rs = 0;
        }
    }
    // auto direction
    dest.ws = 360;
}

fn declare_inner(
    port: &mut dyn Port,
    bulkrate: u32,
    declaration: &Declaration,
    home: Option<&Waypoint>,
    env: &mut dyn Env,
) -> PResult<bool> {
    proto::connect_and_flush(port, env, 20 * SEC)?;

    let mut vl = api::Declaration::zeroed();
    copy_to_narrow_buffer(&mut vl.flightinfo.pilot, 65, &declaration.pilot_name);
    copy_to_narrow_buffer(&mut vl.flightinfo.gliderid, 8, &declaration.aircraft_registration);
    copy_to_narrow_buffer(&mut vl.flightinfo.glidertype, 13, &declaration.aircraft_type);
    if let Some(h) = home {
        copy_waypoint(&mut vl.flightinfo.homepoint, h);
    }

    copy_turn_point(&mut vl.task.startpoint, &declaration.turnpoints[0]);
    let n = (declaration.size() - 2).min(12);
    for i in 0..n {
        copy_turn_point(&mut vl.task.turnpoints[i], &declaration.turnpoints[i + 1]);
    }
    copy_turn_point(&mut vl.task.finishpoint, declaration.turnpoints.last().unwrap());
    vl.task.nturnpoints = n as u32;

    let mut dbb1 = Dbb::new();
    let size = dbb1.buffer.len();
    if proto::read_database(port, bulkrate, env, &mut dbb1.buffer, size)? <= 0 {
        return Ok(false);
    }
    // die Deklaration aus dem Logger wird nicht benutzt
    for b in &mut dbb1.buffer[FRM_BEG..FRM_BEG + FRM_SIZE] {
        *b = 0xff;
    }
    dbb1.open_dbb();
    vl.put(&mut dbb1);

    proto::connect_and_flush(port, env, 10 * SEC)?;
    let success = proto::write_database(port, env, &dbb1.buffer)?;
    proto::reset(port, env)?;
    Ok(success)
}

/// VolksloggerDevice::Declare
pub fn declare(
    port: &mut dyn Port,
    bulkrate: u32,
    declaration: &Declaration,
    home: Option<&Waypoint>,
    env: &mut dyn Env,
) -> PResult<bool> {
    if declaration.size() < 2 {
        return Ok(false);
    }
    port.stop_rx_thread();
    let mut old_baud_rate = port.get_baudrate();
    if old_baud_rate == 9600 {
        old_baud_rate = 0;
    } else if old_baud_rate != 0 {
        port.set_baudrate(9600);
    }
    let success = declare_inner(port, bulkrate, declaration, home, env)?;
    if old_baud_rate != 0 {
        port.set_baudrate(old_baud_rate);
    }
    Ok(success)
}
