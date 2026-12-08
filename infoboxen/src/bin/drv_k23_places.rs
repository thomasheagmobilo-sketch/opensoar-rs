// SPDX-License-Identifier: GPL-2.0-or-later
// Übersetzt aus OpenSoar/XCSoar (Copyright The XCSoar Project)
// Rust-Treiber zu vergleich/drv_k23_places.cpp (InfoBoxes/Content/Places.cpp).
#[path = "../../treiber/k23_common.rs"]
mod common;
use common::{Ctx, d, val};
use engine_glide::glide_solvers::glide_polar::GlidePolar;
use infoboxen::content::places as pl;
use infoboxen::data::InfoBoxData;
use math_core::Angle;
use std::cell::Cell;

thread_local! { static POLAR: Cell<(u64, f64)> = const { Cell::new((0, 0.0)) }; }

fn apply(c: &mut Ctx, k: &str, v: u64) -> bool {
    let p = &mut c.settings.poi;
    match k {
        "track" => c.basic.track = Angle::degrees(d(v)),
        "track_av" => val(&mut c.basic.track_available, v),
        "lat" => c.basic.location.latitude = Angle::degrees(d(v)),
        "lon" => c.basic.location.longitude = Angle::degrees(d(v)),
        "loc_av" => val(&mut c.basic.location_available, v),
        "baro_av" => val(&mut c.basic.baro_altitude_available, v),
        "gps_av" => val(&mut c.basic.gps_altitude_available, v),
        "nav" => c.basic.nav_altitude = d(v),
        "polar" => POLAR.with(|x| x.set((v, x.get().1))),
        "mc" => POLAR.with(|x| x.set((x.get().0, d(v)))),
        "safety" => c.settings.task.safety_height_arrival = d(v),
        "wind_av" => val(&mut c.calc.wind_available, v),
        "wind_n" => c.calc.wind.norm = d(v),
        "wind_b" => c.calc.wind.bearing = Angle::degrees(d(v)),
        "vh_d" => c.calc.common_stats.vector_home.distance = d(v),
        "vh_b" => c.calc.common_stats.vector_home.bearing = Angle::degrees(d(v)),
        "home_av" => p.home_location_available = v != 0,
        "hlat" => p.home_location.latitude = Angle::degrees(d(v)),
        "hlon" => p.home_location.longitude = Angle::degrees(d(v)),
        "helev_av" => p.home_elevation_available = v != 0,
        "helev" => p.home_elevation = d(v),
        "alat" => p.atc_reference.latitude = Angle::degrees(d(v)),
        "alon" => p.atc_reference.longitude = Angle::degrees(d(v)),
        "decl" => p.magnetic_declination = Angle::degrees(d(v)),
        "flying" => c.calc.flight.flying = v != 0,
        "tlat" => c.calc.flight.takeoff_location.latitude = Angle::degrees(d(v)),
        "tlon" => c.calc.flight.takeoff_location.longitude = Angle::degrees(d(v)),
        _ => return false,
    }
    true
}

fn exec(c: &mut Ctx, f: &str, data: &mut InfoBoxData) -> bool {
    let (on, mc) = POLAR.with(|x| x.replace((0, 0.0)));
    if on != 0 {
        c.settings.polar.glide_polar_task = GlidePolar::new(mc, 1.0, 0.0);
    }
    match f {
        "home" => pl::update_home_distance(data, &c.basic, &c.calc),
        "hdiff" => pl::update_home_altitude_diff(data, &c.basic, &c.settings, &c.calc),
        "takeoff" => pl::update_takeoff_distance(data, &c.basic, &c.calc),
        "atc" => pl::update_atc_radial(data, &c.basic, &c.settings),
        _ => return false,
    }
    true
}

fn main() {
    common::run(apply, exec);
}
