// SPDX-License-Identifier: GPL-2.0-or-later
// Übersetzt aus OpenSoar/XCSoar (Copyright The XCSoar Project)
// Rust-Treiber zu vergleich/drv_k23_trace.cpp (InfoBoxes/Content/Trace.cpp).
#[path = "../../treiber/k23_common.rs"]
mod common;
use common::{Ctx, d, val};
use infoboxen::content::trace as tr;
use infoboxen::data::InfoBoxData;

fn apply(c: &mut Ctx, k: &str, v: u64) -> bool {
    let h = &mut c.calc.trace_history;
    match k {
        "bv" => h.brutto_vario.push(d(v)),
        "nv" => h.netto_vario.push(d(v)),
        "ca" => h.circling_average.push(d(v)),
        "va" => h.vario_available.last = v,
        "cav" => h.circling_available.last = v,
        "nav" => c.basic.nav_altitude = d(v),
        "baro_av" => val(&mut c.basic.baro_altitude_available, v),
        "gps_av" => val(&mut c.basic.gps_altitude_available, v),
        "loc_av" => val(&mut c.basic.location_available, v),
        "pres_av" => val(&mut c.basic.pressure_altitude_available, v),
        "sp_av" => val(&mut c.basic.static_pressure_available, v),
        _ => return false,
    }
    true
}

fn exec(c: &mut Ctx, f: &str, data: &mut InfoBoxData) -> bool {
    let h = &c.calc.trace_history;
    match f {
        "vario" => tr::update_vario_spark(data, h),
        "netto" => tr::update_netto_vario_spark(data, h),
        "circ" => tr::update_circling_average_spark(data, h),
        "baro" => tr::update_barogram(data, &c.basic),
        "tband" => tr::update_thermal_band(data, &c.basic),
        "tprog" => tr::update_task_progress(data, &c.basic),
        _ => return false,
    }
    true
}

fn main() {
    common::run(apply, exec);
}
