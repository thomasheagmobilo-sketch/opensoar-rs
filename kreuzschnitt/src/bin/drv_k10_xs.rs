// SPDX-License-Identifier: GPL-2.0-or-later
// Übersetzt aus OpenSoar/XCSoar (Copyright The XCSoar Project)
// Treiber zu vergleich/drv_k10_xs.cpp: gleiches Zeilenprotokoll ("xs ..."), Gleitkommazahlen als Hex der Bits.

use basis_core::time::stamp::TimeStamp;
use basis_core::units::units as un;
use basis_core::{AtmosphericPressure, Unit, UnitSetting};
use canvas_core::{RecordingCanvas, RecordingGl, new_log};
use computer::state::{DerivedInfo, MoreData};
use engine_airspace::abstract_airspace::AbstractAirspace;
use engine_airspace::airspace::AirspacePtr;
use engine_airspace::altitude::AirspaceAltitude;
use engine_airspace::class::AirspaceClass;
use engine_airspace::{AirspaceActivity, Airspaces};
use engine_glide::glide_solvers::glide_polar::GlidePolar;
use engine_glide::glide_solvers::glide_settings::GlideSettings;
use geo_core::{AltitudeReference, GeoPoint, GeoVector, SpeedVector};
use kreuzschnitt::cross_section::{CrossSectionRenderer, HeightSource};
use kreuzschnitt::look::{AirspaceLook, ChartLook, CrossSectionLook};
use kreuzschnitt::settings::{AirspaceRendererSettings, ClassFillMode, Rgb8};
use math_core::Angle;
use projection_core::dim::{PixelRect, PixelSize};
use projection_core::layout::Layout;
use std::cell::RefCell;
use std::io::{self, BufRead, Write};
use std::rc::Rc;
use terrain_core::types::TerrainHeight;

struct TestMap {
    seed: u64,
    res: f64,
}

fn smix(mut z: u64) -> u64 {
    z = z.wrapping_add(0x9E3779B97F4A7C15);
    z = (z ^ (z >> 30)).wrapping_mul(0xBF58476D1CE4E5B9);
    z = (z ^ (z >> 27)).wrapping_mul(0x94D049BB133111EB);
    z ^ (z >> 31)
}

impl HeightSource for TestMap {
    fn get_height(&self, p: &GeoPoint) -> TerrainHeight {
        let ix = (p.longitude.native_value() * self.res).floor() as i64;
        let iy = (p.latitude.native_value() * self.res).floor() as i64;
        let h = smix(self.seed ^ (ix as u64).wrapping_mul(0x9E3779B1) ^ ((iy as u64) << 32) ^ (iy as u64).wrapping_mul(0x85EBCA6B));
        let r = h % 100;
        if r < 10 {
            return TerrainHeight::INVALID;
        }
        if r < 15 {
            return TerrainHeight::new(-30001);
        }
        TerrainHeight::new(((h >> 20) % 3500) as i16)
    }
}

struct Args<'a> {
    it: std::str::SplitWhitespace<'a>,
}

impl Args<'_> {
    fn n(&mut self) -> f64 {
        f64::from_bits(u64::from_str_radix(self.it.next().unwrap(), 16).unwrap())
    }
    fn i(&mut self) -> i64 {
        self.it.next().unwrap().parse().unwrap()
    }
    fn s(&mut self) -> String {
        let h = self.it.next().unwrap();
        if h == "-" {
            return String::new();
        }
        let b: Vec<u8> = (0..h.len() / 2).map(|k| u8::from_str_radix(&h[2 * k..2 * k + 2], 16).unwrap()).collect();
        String::from_utf8_lossy(&b).into_owned()
    }
    fn gp(&mut self) -> GeoPoint {
        let lon = self.n();
        let lat = self.n();
        GeoPoint::new(Angle::native(lon), Angle::native(lat))
    }
    fn alt(&mut self) -> AirspaceAltitude {
        let reference = match self.i() {
            0 => AltitudeReference::AGL,
            1 => AltitudeReference::MSL,
            _ => AltitudeReference::STD,
        };
        AirspaceAltitude { reference, altitude: self.n(), flight_level: self.n(), altitude_above_terrain: self.n() }
    }
}

fn act(code: i64) -> AirspaceActivity {
    let mut a = AirspaceActivity::new();
    if code == 100 {
        a.set_weekdays();
    } else if code == 101 {
        a.set_weekend();
    } else {
        a = AirspaceActivity::from_day_of_week(code as i8);
    }
    a
}

fn rgb(v: u32) -> Rgb8 {
    Rgb8::new((v >> 16) as u8, (v >> 8) as u8, v as u8)
}

fn main() {
    let stdin = io::stdin();
    let stdout = io::stdout();
    let mut out = io::BufWriter::new(stdout.lock());
    for line in stdin.lock().lines() {
        let line = line.unwrap();
        let mut a = Args { it: line.split_whitespace() };
        let cmd = a.it.next();
        if cmd == Some("as") {
            // ToAircraftState: alle Felder als 64-Bit-Muster
            let mut info = MoreData::zeroed();
            let mut calc = DerivedInfo::zeroed();
            let one = TimeStamp::new(1.0);
            info.time_available.clear();
            info.location_available.clear();
            info.baro_altitude_available.clear();
            info.gps_altitude_available.clear();
            calc.wind_available.clear();
            if a.i() != 0 {
                info.time_available.update(one);
            }
            info.time = TimeStamp::new(a.n());
            if a.i() != 0 {
                info.location_available.update(one);
            }
            info.location = a.gp();
            info.acceleration.available = a.i() != 0;
            info.acceleration.g_load = a.n();
            let nm = a.i();
            if nm & 1 != 0 {
                info.baro_altitude_available.update(one);
            }
            if nm & 2 != 0 {
                info.gps_altitude_available.update(one);
            }
            info.nav_altitude = a.n();
            calc.terrain.terrain_valid = a.i() != 0;
            calc.terrain.altitude_agl = a.n();
            calc.common_stats.height_fraction_working = a.n();
            info.ground_speed = a.n();
            info.true_airspeed = a.n();
            info.brutto_vario = a.n();
            info.netto_vario = a.n();
            info.track = Angle::native(a.n());
            calc.flight.flying = a.i() != 0;
            if a.i() != 0 {
                calc.wind_available.update(one);
            }
            let (wb, wn) = (a.n(), a.n());
            calc.wind = SpeedVector::new(Angle::native(wb), wn);
            let s = kreuzschnitt::aircraft_state::to_aircraft_state(&info, &calc);
            let b = |d: f64| format!("{:x} ", d.to_bits());
            let mut o = String::new();
            for d in [s.altitude, s.working_band_fraction, s.altitude_agl, s.ground_speed, s.true_airspeed, s.vario, s.netto_vario] {
                o += &b(d);
            }
            o += &format!("{} ", s.time.is_defined() as i32);
            if s.time.is_defined() {
                o += &b(s.time.to_duration());
            }
            o += &format!("{} ", s.location.is_valid() as i32);
            if s.location.is_valid() {
                o += &b(s.location.longitude.native_value());
                o += &b(s.location.latitude.native_value());
            }
            for d in [s.track.native_value(), s.g_load, s.wind.bearing.native_value(), s.wind.norm] {
                o += &b(d);
            }
            o += &format!("{}", s.flying as i32);
            writeln!(out, "{o}").unwrap();
            continue;
        }
        if cmd != Some("xs") {
            writeln!(out, "?").unwrap();
            continue;
        }
        let (s1024, pens, vpts) = (a.i() as u32, a.i() as u32, a.i() as u32);
        let fscale = a.i() as u32;
        let tpad = a.i() as u32;
        let layout = Layout::with_all(s1024, pens, vpts, tpad);
        let (du, au) = (a.i() as u8, a.i() as u8);
        un::set_config(UnitSetting::new(
            Unit::from_u8(du),
            Unit::from_u8(au),
            Unit::from_u8(13),
            Unit::from_u8(4),
            Unit::from_u8(7),
            Unit::from_u8(4),
            Unit::from_u8(4),
            Unit::from_u8(15),
            Unit::from_u8(19),
            Unit::from_u8(21),
            Unit::from_u8(27),
        ));
        let (gh, gb, nh, nb) = (a.i() as u32, a.i() != 0, a.i() as u32, a.i() != 0);
        let rc = PixelRect::new(a.i() as i32, a.i() as i32, a.i() as i32, a.i() as i32);
        let inverse = a.i() != 0;
        let (dist, bear) = (a.n(), a.n());
        let sv = a.i();
        let start = a.gp();
        let navmode = a.i();
        let navalt = a.n();
        let tvalid = a.i() != 0;
        let (agl, frac, hmaxw, hminw) = (a.n(), a.n(), a.n(), a.n());
        let pinv = a.i();
        let (mc, bugs, ballast) = (a.n(), a.n(), a.n());
        let predict = a.i() != 0;
        let wav = a.i();
        let (wb, wn) = (a.n(), a.n());
        let tmode = a.i();
        let seed = a.i() as u64;
        let res = a.i() as f64;
        let db = a.i();

        let mut set = AirspaceRendererSettings::zeroed();
        set.set_defaults();
        set.black_outline = a.i() != 0;
        let nov = a.i();
        for _ in 0..nov {
            let c = a.i() as usize;
            let cs = &mut set.classes[c];
            cs.display = a.i() != 0;
            cs.border_color = rgb(a.i() as u32);
            cs.fill_color = rgb(a.i() as u32);
            cs.border_width = a.i() as u32;
            cs.fill_mode = ClassFillMode::from_u8(a.i() as u8);
        }

        let mut airspaces = Airspaces::new();
        let mut pend: Vec<(AirspacePtr, i64, f64, i64, f64)> = Vec::new();
        let nair = a.i();
        for _ in 0..nair {
            let kind = a.i();
            let name = a.s();
            let (cls, typ) = (a.i(), a.i());
            let (b, t) = (a.alt(), a.alt());
            let days = a.i();
            let (gl, glv, fl, flv) = (a.i(), a.n(), a.i(), a.n());
            let mut p = if kind == 0 {
                let loc = a.gp();
                let r = a.n();
                AbstractAirspace::new_circle(loc, r)
            } else {
                let convex = a.i();
                let n = a.i();
                let pts: Vec<GeoPoint> = (0..n).map(|_| a.gp()).collect();
                let mut q = AbstractAirspace::new_polygon(&pts);
                if convex != 0 {
                    q.make_convex();
                }
                q
            };
            p.set_properties(name, AirspaceClass::from_u8(cls as u8).unwrap(), AirspaceClass::from_u8(typ as u8).unwrap(), b, t);
            p.set_days(act(days));
            let ptr: AirspacePtr = Rc::new(RefCell::new(p));
            airspaces.add(ptr.clone());
            pend.push((ptr, gl, glv, fl, flv));
        }
        airspaces.optimise();
        for (p, gl, glv, fl, flv) in &pend {
            if *gl != 0 {
                p.borrow_mut().set_ground_level(*glv);
            }
            if *fl != 0 {
                p.borrow_mut().set_flight_level(AtmosphericPressure::hecto_pascal(*flv));
            }
        }

        let chart_look = ChartLook::new(&layout, fscale);
        let look = CrossSectionLook::new(canvas_core::Font::new(gh, gb, false));
        let alook = AirspaceLook::new(&layout, &set, canvas_core::Font::new(nh, nb, false));

        let mut gps = MoreData::zeroed();
        let mut calc = DerivedInfo::zeroed();
        let one = TimeStamp::new(1.0);
        gps.baro_altitude_available.clear();
        gps.gps_altitude_available.clear();
        if navmode & 1 != 0 {
            gps.baro_altitude_available.update(one);
        }
        if navmode & 2 != 0 {
            gps.gps_altitude_available.update(one);
        }
        gps.nav_altitude = navalt;
        calc.terrain.terrain_valid = tvalid;
        calc.terrain.altitude_agl = agl;
        calc.common_stats.height_fraction_working = frac;
        calc.common_stats.height_max_working = hmaxw;
        calc.common_stats.height_min_working = hminw;
        calc.wind_available.clear();
        if wav != 0 {
            calc.wind_available.update(one);
        }
        calc.wind = SpeedVector::new(Angle::native(wb), wn);
        let pol = if pinv != 0 { GlidePolar::invalid() } else { GlidePolar::new(mc, bugs, ballast) };
        let map = TestMap { seed, res };

        let r = CrossSectionRenderer {
            inverse,
            look: &look,
            chart_look: &chart_look,
            airspace_look: &alook,
            layout: &layout,
            gps_info: gps,
            calculated_info: calc,
            glide_settings: GlideSettings { predict_wind_drift: predict },
            glide_polar: pol,
            airspace_settings: set,
            vec: GeoVector::new(dist, Angle::native(bear)),
            start: if sv != 0 { start } else { GeoPoint::invalid() },
            terrain: if tmode != 0 { Some(&map) } else { None },
            airspace_database: if db != 0 { Some(&airspaces) } else { None },
        };

        let log = new_log();
        let mut canvas = RecordingCanvas::with_size(log.clone(), PixelSize::new(rc.get_width(), rc.get_height()));
        let gl = RecordingGl::new(log.clone());
        r.paint(&mut canvas, &gl, rc);
        let l = log.borrow();
        writeln!(out, "{}", if l.is_empty() { "EMPTY" } else { l.as_str() }).unwrap();
    }
}
