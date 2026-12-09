// SPDX-License-Identifier: GPL-2.0-or-later
// Übersetzt aus OpenSoar/XCSoar (Copyright The XCSoar Project)
// Rust-Treiber zu vergleich/drv_k23_wx.cpp (InfoBoxes/Content/Weather.cpp).
#[path = "../../treiber/k23_common.rs"]
mod common;
use basis_core::atmosphere::temperature::Temperature;
use common::{Ctx, d, val};
use infoboxen::content::weather as wx;
use infoboxen::data::InfoBoxData;
use math_core::Angle;

fn apply(c: &mut Ctx, k: &str, v: u64) -> bool {
    match k {
        "hum_av" => c.basic.humidity_available = v != 0,
        "hum" => c.basic.humidity = d(v),
        "temp_av" => c.basic.temperature_available = v != 0,
        "temp" => c.basic.temperature = Temperature::from_kelvin(d(v)),
        "fc_temp" => c.settings.forecast_temperature = Temperature::from_kelvin(d(v)),
        "wind_av" => val(&mut c.calc.wind_available, v),
        "wind_n" => c.calc.wind.norm = d(v),
        "wind_b" => c.calc.wind.bearing = Angle::degrees(d(v)),
        "iw_av" => val(&mut c.basic.external_instantaneous_wind_available, v),
        "iw_n" => c.basic.external_instantaneous_wind.norm = d(v),
        "iw_b" => c.basic.external_instantaneous_wind.bearing = Angle::degrees(d(v)),
        "hw_av" => val(&mut c.calc.head_wind_available, v),
        "hw" => c.calc.head_wind = d(v),
        "gs_av" => val(&mut c.basic.ground_speed_available, v),
        "gs" => c.basic.ground_speed = d(v),
        "as_av" => val(&mut c.basic.airspeed_available, v),
        "tas" => c.basic.true_airspeed = d(v),
        "hd_av" => val(&mut c.basic.attitude.heading_available, v),
        _ => return false,
    }
    true
}

fn exec(c: &mut Ctx, f: &str, data: &mut InfoBoxData) -> bool {
    match f {
        "hum" => wx::update_humidity(data, &c.basic),
        "temp" => wx::update_temperature(data, &c.basic),
        "fctemp" => wx::update_temperature_forecast(data, &c.settings),
        "wspd" => wx::update_wind_speed(data, &c.calc),
        "wbrg" => wx::update_wind_bearing(data, &c.calc),
        "iwspd" => wx::update_inst_wind_speed(data, &c.basic),
        "iwbrg" => wx::update_inst_wind_bearing(data, &c.basic),
        "hwind" => wx::update_head_wind(data, &c.calc),
        "hwinds" => wx::update_head_wind_simplified(data, &c.basic),
        "warrow" => wx::update_wind_arrow(data, &c.basic, &c.calc),
        _ => return false,
    }
    true
}

fn main() {
    common::run(apply, exec);
}
