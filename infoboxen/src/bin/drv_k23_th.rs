// SPDX-License-Identifier: GPL-2.0-or-later
// Übersetzt aus OpenSoar/XCSoar (Copyright The XCSoar Project)
// Rust-Treiber zu vergleich/drv_k23_th.cpp (Thermal.cpp, MacCready.cpp, Engine.cpp).
#[path = "../../treiber/k23_common.rs"]
mod common;
use basis_core::atmosphere::temperature::Temperature;
use common::{Ctx, d, val};
use computer::settings::TriState;
use infoboxen::content::{engine, maccready, thermal as th};
use infoboxen::data::InfoBoxData;
use math_core::Angle;

fn apply(c: &mut Ctx, k: &str, v: u64) -> bool {
    match k {
        "brutto" => c.basic.brutto_vario = d(v),
        "netto" => c.basic.netto_vario = d(v),
        "avg" => c.calc.vario.average = d(v),
        "risk" => c.calc.common_stats.current_risk_mc = d(v),
        "cur_rate" => c.calc.climb.current_thermal.lift_rate = d(v),
        "cur_gain" => c.calc.climb.current_thermal.gain = d(v),
        "cur_dur" => c.calc.climb.current_thermal.duration = d(v),
        "last_rate" => c.calc.climb.last_thermal.lift_rate = d(v),
        "last_gain" => c.calc.climb.last_thermal.gain = d(v),
        "last_dur" => c.calc.climb.last_thermal.duration = d(v),
        "t_circ" => c.calc.circling_info.time_circling = d(v),
        "gain_total" => c.calc.circling_info.total_height_gain = d(v),
        "circ_pct" => c.calc.circling_info.circling_percentage = d(v),
        "circ_climb_pct" => c.calc.circling_info.circling_climb_percentage = d(v),
        "nc_climb_pct" => c.calc.circling_info.noncircling_climb_percentage = d(v),
        "task_valid" => c.calc.task_stats.task_valid = v != 0,
        "task_vario" => c.calc.task_stats.total.vario.value = d(v),
        "next_leg" => c.calc.next_leg_eq_thermal = d(v),
        "stf_mode" => {
            c.settings.stf_switch.stf_mode = match v {
                0 => TriState::False,
                1 => TriState::True,
                _ => TriState::Unknown,
            }
        }
        "as_av" => val(&mut c.basic.airspeed_available, v),
        "tas" => c.basic.true_airspeed = d(v),
        "turn" => c.calc.circling_info.turn_rate_heading_smoothed = Angle::degrees(d(v)),
        "auto_mc" => c.settings.task.auto_mc = v != 0,
        "mc" => c.settings.polar.glide_polar_task.set_mc(d(v)),
        "vblock" => c.calc.common_stats.v_block = d(v),
        "cht_av" => val(&mut c.basic.engine.cht_temperature_available, v),
        "cht" => c.basic.engine.cht_temperature = Temperature::from_kelvin(d(v)),
        "egt_av" => val(&mut c.basic.engine.egt_temperature_available, v),
        "egt" => c.basic.engine.egt_temperature = Temperature::from_kelvin(d(v)),
        "rps_av" => val(&mut c.basic.engine.revolutions_per_second_available, v),
        "rps" => c.basic.engine.revolutions_per_second = d(v) as f32,
        _ => return false,
    }
    true
}

fn exec(c: &mut Ctx, f: &str, data: &mut InfoBoxData) -> bool {
    match f {
        "vario" => th::update_vario(data, &c.basic),
        "netto" => th::update_vario_netto(data, &c.basic),
        "t30" => th::update_thermal_30s(data, &c.calc),
        "tlavg" => th::update_thermal_last_avg(data, &c.calc),
        "tlgain" => th::update_thermal_last_gain(data, &c.calc),
        "tltime" => th::update_thermal_last_time(data, &c.calc),
        "taall" => th::update_thermal_all_avg(data, &c.calc),
        "tavg" => th::update_thermal_avg(data, &c.calc),
        "tgain" => th::update_thermal_gain(data, &c.calc),
        "ttime" => th::update_thermal_time(data, &c.calc),
        "tratio" => th::update_thermal_ratio(data, &c.calc),
        "ncratio" => th::update_non_circling_climb_ratio(data, &c.calc),
        "vdist" => th::update_vario_distance(data, &c.calc),
        "nextleg" => th::update_next_leg_eq_thermal(data, &c.calc),
        "stf" => th::update_stf_switch(data, &c.settings),
        "circd" => th::update_circle_diameter(data, &c.basic, &c.calc),
        "mcr" => maccready::update_mac_cready(data, &c.calc, &c.settings),
        "cht" => engine::update_cht(data, &c.basic),
        "egt" => engine::update_egt(data, &c.basic),
        "rpm" => engine::update_rpm(data, &c.basic),
        _ => return false,
    }
    true
}

fn main() {
    common::run(apply, exec);
}
