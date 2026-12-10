// SPDX-License-Identifier: GPL-2.0-or-later
// Übersetzt aus OpenSoar/XCSoar (Copyright The XCSoar Project)
// Rust-Treiber zu vergleich/drv_k23_othernb.cpp (InfoBoxes/Content/Other.cpp, Zweig ohne HAVE_BATTERY).
#[path = "../../treiber/k23_common.rs"]
mod common;
use common::{Ctx, d, val};
use infoboxen::content::other as ot;
use infoboxen::data::InfoBoxData;

fn apply(c: &mut Ctx, k: &str, v: u64) -> bool {
    let b = &mut c.basic;
    match k {
        "volt_av" => val(&mut b.voltage_available, v),
        "volt" => b.voltage = d(v),
        "bat_av" => val(&mut b.battery_level_available, v),
        "bat" => b.battery_level = d(v),
        _ => return false,
    }
    true
}

fn exec(c: &mut Ctx, f: &str, data: &mut InfoBoxData) -> bool {
    match f {
        "battery" => ot::update_battery_ohne_geraeteinfo(data, &c.basic),
        _ => return false,
    }
    true
}

fn main() {
    common::run(apply, exec);
}
