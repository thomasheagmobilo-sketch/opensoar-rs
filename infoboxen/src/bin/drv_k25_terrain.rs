// SPDX-License-Identifier: GPL-2.0-or-later
// Übersetzt aus OpenSoar/XCSoar (Copyright The XCSoar Project)
// Rust-Treiber zu vergleich/drv_k25_terrain.cpp (InfoBoxes/Content/Terrain.cpp).
#[path = "../../treiber/k23_common.rs"]
mod common;
use common::{Ctx, d, val};
use infoboxen::content::terrain as terr;
use infoboxen::data::InfoBoxData;
use math_core::Angle;

fn apply(c: &mut Ctx, k: &str, v: u64) -> bool {
    match k {
        "terr_valid" => c.calc.terrain.terrain_valid = v != 0,
        "terr_alt" => c.calc.terrain.terrain_altitude = d(v),
        "loc_av" => val(&mut c.basic.location_available, v),
        "lat" => c.basic.location.latitude = Angle::degrees(d(v)),
        "lon" => c.basic.location.longitude = Angle::degrees(d(v)),
        "wlat" => c.calc.terrain.terrain_warning_location.latitude = Angle::degrees(d(v)),
        "wlon" => c.calc.terrain.terrain_warning_location.longitude = Angle::degrees(d(v)),
        "winv" => {
            if v != 0 {
                c.calc.terrain.terrain_warning_location.set_invalid();
            }
        }
        _ => return false,
    }
    true
}

fn exec(c: &mut Ctx, f: &str, data: &mut InfoBoxData) -> bool {
    match f {
        "height" => terr::update_terrain_height(data, &c.calc),
        "collision" => terr::update_terrain_collision(data, &c.basic, &c.calc),
        _ => return false,
    }
    true
}

fn main() {
    common::run(apply, exec);
}
