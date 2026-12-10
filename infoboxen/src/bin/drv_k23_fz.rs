// SPDX-License-Identifier: GPL-2.0-or-later
// Übersetzt aus OpenSoar/XCSoar (Copyright The XCSoar Project)
// Rust-Treiber zu vergleich/drv_k23_fz.cpp (Speed.cpp, Time.cpp, Glide.cpp, Direction.cpp).
#[path = "../../treiber/k23_common.rs"]
mod common;
use basis_core::TimeStamp;
use basis_core::time::rough_time::RoughTimeDelta;
use common::{Ctx, d, val};
use infoboxen::content::{direction, glide, speed, time};
use infoboxen::data::InfoBoxData;
use math_core::Angle;

fn apply(c: &mut Ctx, k: &str, v: u64) -> bool {
    match k {
        "gs_av" => val(&mut c.basic.ground_speed_available, v),
        "gs" => c.basic.ground_speed = d(v),
        "hw_av" => val(&mut c.calc.head_wind_available, v),
        "hw" => c.calc.head_wind = d(v),
        "as_av" => val(&mut c.basic.airspeed_available, v),
        "ias" => c.basic.indicated_airspeed = d(v),
        "tas" => c.basic.true_airspeed = d(v),
        "vblock" => c.calc.common_stats.v_block = d(v),
        "vstf" => c.calc.v_stf = d(v),
        "block_stf" => c.settings.features.block_stf_enabled = v != 0,
        "time_av" => val(&mut c.basic.time_available, v),
        "time" => c.basic.time = TimeStamp::new(d(v)),
        "dt_h" => c.basic.date_time_utc.time.hour = v as u8,
        "dt_m" => c.basic.date_time_utc.time.minute = v as u8,
        "dt_s" => c.basic.date_time_utc.time.second = v as u8,
        "utc_off" => c.settings.utc_offset = RoughTimeDelta::from_minutes(v as i64 as i32),
        "flight_time" => c.calc.flight.flight_time = d(v),
        "gr" => c.calc.vario.gr = d(v),
        "cruise_gr" => c.calc.vario.cruise_gr = d(v),
        "avg_gr" => c.calc.vario.average_gr = d(v),
        "ld_vario" => c.calc.vario.ld_vario = d(v),
        "te_av" => val(&mut c.basic.total_energy_vario_available, v),
        "loc_av" => val(&mut c.basic.location_available, v),
        "lat" => c.basic.location.latitude = Angle::degrees(d(v)),
        "lon" => c.basic.location.longitude = Angle::degrees(d(v)),
        "clat" => c.calc.circling_info.cruise_start_location.latitude = Angle::degrees(d(v)),
        "clon" => c.calc.circling_info.cruise_start_location.longitude = Angle::degrees(d(v)),
        "track_av" => val(&mut c.basic.track_available, v),
        "track" => c.basic.track = Angle::degrees(d(v)),
        "head_av" => val(&mut c.basic.attitude.heading_available, v),
        "head" => c.basic.attitude.heading = Angle::degrees(d(v)),
        _ => return false,
    }
    true
}

fn exec(c: &mut Ctx, f: &str, data: &mut InfoBoxData) -> bool {
    match f {
        "gnd" => speed::update_speed_ground(data, &c.basic, &c.calc),
        "ias" => speed::update_speed_indicated(data, &c.basic),
        "tas" => speed::update_speed(data, &c.basic),
        "mc" => speed::update_speed_mac_cready(data, &c.calc),
        "dolphin" => speed::update_speed_dolphin(data, &c.calc, &c.settings),
        "tlocal" => time::update_time_local(data, &c.basic, &c.settings),
        "tutc" => time::update_time_utc(data, &c.basic),
        "tflight" => time::update_time_flight(data, &c.calc),
        "gri" => glide::update_gr_instant(data, &c.calc),
        "grc" => glide::update_gr_cruise(data, &c.basic, &c.calc),
        "gra" => glide::update_gr_avg(data, &c.calc),
        "ldv" => glide::update_ld_vario(data, &c.basic, &c.calc),
        "track" => direction::update_track(data, &c.basic),
        "drift" => direction::update_drift(data, &c.basic),
        _ => return false,
    }
    true
}

fn main() {
    common::run(apply, exec);
}
