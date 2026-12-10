// SPDX-License-Identifier: GPL-2.0-or-later
// Übersetzt aus OpenSoar/XCSoar (Copyright The XCSoar Project)
// Rust-Treiber zu vergleich/drv_k23_other.cpp (InfoBoxes/Content/Other.cpp, Zweig mit HAVE_BATTERY).
#[path = "../../treiber/k23_common.rs"]
mod common;
use common::{Ctx, d, val};
use infoboxen::content::other as ot;
use infoboxen::data::InfoBoxData;
use std::cell::Cell;

#[derive(Clone, Copy)]
struct Extra {
    cpu: u64,
    ext: u64,
    pct: u64,
    pg_n: u32,
    pg_i: u32,
    pg_main: u64,
}

thread_local! { static X: Cell<Extra> = const { Cell::new(Extra { cpu: 255, ext: 0, pct: 255, pg_n: 0, pg_i: 0, pg_main: 0 }) }; }

fn apply(c: &mut Ctx, k: &str, v: u64) -> bool {
    let b = &mut c.basic;
    let mut x = X.get();
    match k {
        "hr_av" => val(&mut b.heart_rate_available, v),
        "hr" => b.heart_rate = v as u32,
        "acc_av" => b.acceleration.available = v != 0,
        "g" => b.acceleration.g_load = d(v),
        "volt_av" => val(&mut b.voltage_available, v),
        "volt" => b.voltage = d(v),
        "bat_av" => val(&mut b.battery_level_available, v),
        "bat" => b.battery_level = d(v),
        "bank_av" => val(&mut b.attitude.bank_angle_available, v),
        "pitch_av" => val(&mut b.attitude.pitch_angle_available, v),
        "alive" => val(&mut b.alive, v),
        "loc_av" => val(&mut b.location_available, v),
        "gps_av" => val(&mut b.gps_altitude_available, v),
        "sat_av" => val(&mut b.gps.satellites_used_available, v),
        "sat" => b.gps.satellites_used = v as u32 as i32,
        "cpu" => x.cpu = v,
        "ext" => x.ext = v,
        "pct" => x.pct = v,
        "pg_n" => x.pg_n = v as u32,
        "pg_i" => x.pg_i = v as u32,
        "pg_main" => x.pg_main = v,
        _ => return false,
    }
    X.set(x);
    true
}

fn exec(c: &mut Ctx, f: &str, data: &mut InfoBoxData) -> bool {
    let x = X.get();
    let b = &c.basic;
    match f {
        "hr" => ot::update_heart_rate(data, b),
        "g" => ot::update_g_load(data, b),
        "battery" => {
            let external = match x.ext {
                1 => ot::ExternalPower::Off,
                2 => ot::ExternalPower::On,
                _ => ot::ExternalPower::Unknown,
            };
            let remaining_percent = if x.pct > 100 { None } else { Some(x.pct as u8) };
            ot::update_battery(data, b, &ot::PowerInfo { external, remaining_percent })
        }
        "exp1" | "exp2" => ot::update_experimental(data),
        "cpu" => ot::update_cpu_load(data, if x.cpu > 100 { None } else { Some(x.cpu as u8) }),
        "ram" => ot::update_free_ram(data),
        "horizon" => ot::update_horizon(data, b),
        "sat" => ot::update_nbr_sat(data, b),
        "page" => {
            let main = match x.pg_main {
                0 => ot::PageMain::Map,
                1 => ot::PageMain::FlarmRadar,
                2 => ot::PageMain::ThermalAssistant,
                3 => ot::PageMain::Horizon,
                _ => ot::PageMain::Max,
            };
            ot::update_page_index(data, main, x.pg_i, x.pg_n)
        }
        _ => return false,
    }
    true
}

fn main() {
    common::run(apply, exec);
}
