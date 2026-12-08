// SPDX-License-Identifier: GPL-2.0-or-later
// Übersetzt aus OpenSoar/XCSoar (Copyright The XCSoar Project)
// Rust-Treiber zu vergleich/drv_k23_alt.cpp (InfoBoxes/Content/Altitude.cpp).
#[path = "../../treiber/k23_common.rs"]
mod common;
use basis_core::AtmosphericPressure;
use basis_core::TimeStamp;
use common::{Ctx, d, val};
use infoboxen::content::altitude as alt;
use infoboxen::data::InfoBoxData;

fn apply(c: &mut Ctx, k: &str, v: u64) -> bool {
    match k {
        "gps_alt_av" => val(&mut c.basic.gps_altitude_available, v),
        "gps_alt" => c.basic.gps_altitude = d(v),
        "baro_alt_av" => val(&mut c.basic.baro_altitude_available, v),
        "baro_alt" => c.basic.baro_altitude = d(v),
        "pres_alt_av" => val(&mut c.basic.pressure_altitude_available, v),
        "pres_alt" => c.basic.pressure_altitude = d(v),
        "agl_valid" => c.calc.terrain.altitude_agl_valid = v != 0,
        "agl" => c.calc.terrain.altitude_agl = d(v),
        "safety" => c.settings.task.route_planner.safety_height_terrain = d(v),
        "takeoff" => c.calc.flight.takeoff_time = if v != 0 { TimeStamp::new(1.0) } else { TimeStamp::undefined() },
        "takeoff_alt" => c.calc.flight.takeoff_altitude = d(v),
        "qnh_av" => val(&mut c.settings.pressure_available, v),
        "qnh" => c.settings.pressure = AtmosphericPressure::pascal(d(v)),
        _ => return false,
    }
    true
}

fn exec(c: &mut Ctx, f: &str, data: &mut InfoBoxData) -> bool {
    match f {
        "gps" => alt::update_altitude_gps(data, &c.basic),
        "agl" => alt::update_altitude_agl(data, &c.calc, &c.settings),
        "baro" => alt::update_altitude_baro(data, &c.basic),
        "qfe" => alt::update_altitude_qfe(data, &c.basic, &c.calc),
        "fl" => alt::update_altitude_flight_level(data, &c.basic, &c.settings),
        _ => return false,
    }
    true
}

fn main() {
    common::run(apply, exec);
}
