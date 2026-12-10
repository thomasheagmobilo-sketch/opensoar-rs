// SPDX-License-Identifier: GPL-2.0-or-later
// Übersetzt aus OpenSoar/XCSoar (Copyright The XCSoar Project)
// Treiber k1_w29: Spiegel von vergleich/drv_k1_w29.cpp.
#[path = "k1_gemein/mod.rs"]
mod g;

use basis_core::TimeStamp;
use computer::average_vario_computer::AverageVarioComputer;
use computer::circling_computer::CirclingComputer;
use computer::climb_average_calculator::ClimbAverageCalculator;
use computer::flying_computer::FlyingComputer;
use computer::ground_speed_computer::GroundSpeedComputer;
use computer::state::{CirclingInfo, DerivedInfo, FlyingState, MoreData, VarioInfo, WaveInfo, WaveResult};
use computer::wave_computer::WaveComputer;
use computer::wind::measurement_list::{WindMeasurement, WindMeasurementList};
use computer::wind::wind_ekf_glue::WindEkfGlue;
use engine_glide::navigation::aircraft::AircraftState;
use geo_core::{GeoPoint, SpeedVector};
use math_core::Angle;
use nmea::validity::Validity;
use std::io::{self, BufRead, Write};

type It<'a> = std::str::SplitWhitespace<'a>;

fn rd(it: &mut It) -> f64 {
    g::h2d(it.next().unwrap())
}
fn ru(it: &mut It) -> u32 {
    it.next().unwrap().parse().unwrap()
}
fn ts(v: f64) -> TimeStamp {
    TimeStamp::new(v)
}
fn rg(it: &mut It) -> GeoPoint {
    let lat = rd(it);
    let lon = rd(it);
    g::geo(lat, lon)
}
fn val(v: &mut Validity, on: bool, clock: TimeStamp) {
    if on {
        v.update(clock);
    } else {
        v.clear();
    }
}

fn mixw(mut h: u64, w: &WaveInfo) -> u64 {
    for x in [
        w.location.longitude.native_value(),
        w.location.latitude.native_value(),
        w.a.longitude.native_value(),
        w.a.latitude.native_value(),
        w.b.longitude.native_value(),
        w.b.latitude.native_value(),
        w.normal.native_value(),
        w.time.to_duration(),
    ] {
        h = g::mix(h, x);
    }
    h
}

fn welle(o: &mut String, it: &mut It, n: u32) {
    let mut wc = WaveComputer::zeroed();
    let mut res = WaveResult { waves: Default::default() };
    let mut b = MoreData::zeroed();
    for _ in 0..n {
        if it.next().unwrap() == "W" {
            let location = rg(it);
            let a = rg(it);
            let bb = rg(it);
            let normal = Angle::degrees(rd(it));
            let time = ts(rd(it));
            wc.waves.insert(0, WaveInfo { location, a, b: bb, normal, time });
            continue;
        }
        let f = ru(it);
        let clock = ts(rd(it));
        b.clock = clock;
        b.time = clock;
        b.location = rg(it);
        b.netto_vario = rd(it);
        val(&mut b.netto_vario_available, f & 1 != 0, clock);
        val(&mut b.total_energy_vario_available, f & 2 != 0, clock);
        val(&mut b.noncomp_vario_available, f & 4 != 0, clock);
        val(&mut b.pressure_altitude_available, f & 8 != 0, clock);
        val(&mut b.baro_altitude_available, f & 16 != 0, clock);
        val(&mut b.gps_altitude_available, f & 32 != 0, clock);
        val(&mut b.location_available, f & 64 != 0, clock);
        val(&mut b.time_available, f & 128 != 0, clock);
        let mut fl = FlyingState::zeroed();
        fl.reset();
        fl.flying = f & 256 == 0;
        fl.release_time = ts(1.0);
        wc.compute(&b, &fl, &mut res, f & 512 == 0);
        let h = res.waves.iter().fold(0, mixw);
        let hl = wc.waves.iter().fold(0, mixw);
        g::i(o, res.waves.len() as i64);
        g::i(o, wc.waves.len() as i64);
        g::i(o, (h >> 1) as i64);
        g::i(o, (hl >> 1) as i64);
    }
}

fn gsp(o: &mut String, it: &mut It, n: u32) {
    let mut gc = GroundSpeedComputer::new();
    let mut b = MoreData::zeroed();
    for _ in 0..n {
        if it.next().unwrap() == "R" {
            gc.reset();
            continue;
        }
        let f = ru(it);
        let clock = ts(rd(it));
        b.clock = clock;
        b.time = clock;
        b.location = rg(it);
        val(&mut b.ground_speed_available, f & 1 != 0, clock);
        val(&mut b.location_available, f & 64 != 0, clock);
        val(&mut b.time_available, f & 128 != 0, clock);
        gc.compute(&mut b);
        g::d(o, b.ground_speed);
        g::val(o, &b.ground_speed_available);
    }
}

fn cac(o: &mut String, it: &mut It, n: u32) {
    let mut c = ClimbAverageCalculator::zeroed();
    for _ in 0..n {
        match it.next().unwrap() {
            "R" => c.reset(),
            "G" => {
                let t = ts(rd(it));
                let alt = rd(it);
                let avg = rd(it);
                g::d(o, c.get_average(t, alt, avg));
            }
            _ => {
                let now = ts(rd(it));
                let age = rd(it);
                g::i(o, c.expired(now, age) as i64);
            }
        }
    }
}

fn avar(o: &mut String, it: &mut It, n: u32) {
    let mut c = AverageVarioComputer::new();
    c.reset();
    let mut b = MoreData::zeroed();
    let mut v = VarioInfo::zeroed();
    for _ in 0..n {
        it.next().unwrap();
        b.time = ts(rd(it));
        b.brutto_vario = rd(it);
        b.netto_vario = rd(it);
        let circ = ru(it) != 0;
        let last = ru(it) != 0;
        c.compute(&b, circ, last, &mut v);
        g::d(o, v.average);
        g::d(o, v.netto_average);
    }
}

fn flug(o: &mut String, it: &mut It, n: u32) {
    let mut fc = FlyingComputer::zeroed();
    fc.reset();
    let mut fl = FlyingState::zeroed();
    fl.reset();
    for _ in 0..n {
        if it.next().unwrap() == "F" {
            let t = ts(rd(it));
            fc.finish(&mut fl, t);
        } else {
            let tko = rd(it);
            let mut st = AircraftState::blank();
            st.time = ts(rd(it));
            st.ground_speed = rd(it);
            st.altitude = rd(it);
            st.location = rg(it);
            let dt = rd(it);
            fc.compute_state(tko, &st, dt, &mut fl);
        }
        g::i(o, fl.flying as i64);
        g::i(o, fl.on_ground as i64);
        g::d(o, fl.flight_time);
        g::ts(o, fl.takeoff_time);
        g::ts(o, fl.release_time);
        g::ts(o, fl.landing_time);
        g::d(o, fl.far_distance);
    }
}

fn pc(o: &mut String, it: &mut It, n: u32) {
    let mut cc = CirclingComputer::zeroed();
    cc.reset();
    let mut b = MoreData::zeroed();
    let mut ci: CirclingInfo = DerivedInfo::zeroed().circling_info;
    for _ in 0..n {
        if it.next().unwrap() == "P" {
            ci.time_cruise = rd(it);
            ci.time_circling = rd(it);
            ci.time_climb_circling = rd(it);
            ci.time_climb_noncircling = rd(it);
            continue;
        }
        let f = ru(it);
        let t = rd(it);
        b.clock = ts(if t < 1e15 && t > 0.0 { t } else { 1.0 });
        b.time = ts(t);
        let clock = b.clock;
        val(&mut b.time_available, f & 128 != 0, clock);
        b.gps_vario = rd(it);
        let mut fl = FlyingState::zeroed();
        fl.reset();
        fl.flying = f & 1 != 0;
        ci.circling = f & 2 != 0;
        ci.turning = f & 4 != 0;
        cc.percent_circling(&b, &fl, &mut ci);
        g::d(o, ci.time_cruise);
        g::d(o, ci.time_circling);
        g::d(o, ci.total_height_gain);
        g::d(o, ci.circling_percentage);
        g::d(o, ci.circling_climb_percentage);
        g::d(o, ci.noncircling_climb_percentage);
    }
}

fn ekf(o: &mut String, it: &mut It, n: u32) {
    let mut gl = WindEkfGlue::zeroed();
    gl.reset();
    let mut b = MoreData::zeroed();
    let mut d = DerivedInfo::zeroed();
    for _ in 0..n {
        it.next().unwrap();
        let f = ru(it);
        let clock = ts(rd(it));
        b.clock = clock;
        b.ground_speed = rd(it);
        b.track = Angle::degrees(rd(it));
        b.true_airspeed = rd(it);
        val(&mut b.track_available, true, clock);
        val(&mut b.ground_speed_available, true, clock);
        val(&mut b.airspeed_available, true, clock);
        b.airspeed_real = true;
        d.flight.flying = f & 1 != 0;
        let r = gl.update(&b, &d);
        g::i(o, r.quality as i64);
        if r.quality > 0 {
            g::ang(o, r.wind.bearing);
            g::d(o, r.wind.norm);
        }
        g::i(o, gl.i as i64);
        g::i(o, gl.reset_pending as i64);
        g::ts(o, gl.time_blackout);
    }
}

fn ml(o: &mut String, it: &mut It, n: u32) {
    let mut wl = WindMeasurementList::new();
    for _ in 0..n {
        match it.next().unwrap() {
            "A" => {
                let t = ts(rd(it));
                let bearing = rd(it);
                let norm = rd(it);
                let alt = rd(it);
                let q = ru(it);
                wl.add_measurement(t, SpeedVector { bearing: Angle::degrees(bearing), norm }, alt, q);
            }
            "S" => {
                let time = ts(rd(it));
                let quality = ru(it);
                let now = ts(rd(it));
                let m = WindMeasurement { vector: math_core::Vector::new(0.0, 0.0), quality, time, altitude: 0.0 };
                g::i(o, m.score(now) as i64);
            }
            _ => {
                let mut h = 0u64;
                for m in wl.measurements.iter() {
                    h = g::mix(h, m.vector.x);
                    h = g::mix(h, m.quality as f64);
                    h = g::mix(h, m.time.to_duration());
                }
                g::i(o, wl.measurements.len() as i64);
                g::i(o, (h >> 1) as i64);
            }
        }
    }
}

// NMEAInfo::ExpireWallClock: das Original nimmt die echte Uhr (hier ein grosser fester Wert),
// ausgegeben werden nur Gueltigkeiten (die Uhr nur ohne alive).
fn ewc(o: &mut String, it: &mut It, n: u32) {
    for _ in 0..n {
        it.next();
        let f = ru(it);
        let clock = rd(it);
        let t = rd(it);
        let mut b = nmea::info::NmeaInfo::zeroed();
        b.reset();
        b.clock = ts(clock);
        if f & 1 != 0 {
            b.alive.update(ts(t));
        }
        if f & 2 != 0 {
            b.time_available.update(ts(t));
        }
        b.gps.nonexpiring_internal_gps = f & 4 != 0;
        b.expire_wall_clock(ts(1.0e9));
        g::i(o, b.alive.is_valid() as i64);
        g::i(o, b.time_available.is_valid() as i64);
        g::i(o, b.gps.nonexpiring_internal_gps as i64);
        if f & 1 == 0 {
            g::d(o, b.clock.to_duration());
        }
    }
}

fn main() {
    let out = io::stdout();
    let mut out = out.lock();
    for line in io::stdin().lock().lines() {
        let line = line.unwrap();
        let mut it = line.split_whitespace();
        let typ = it.next().unwrap_or("");
        let n: u32 = it.next().map_or(0, |s| s.parse().unwrap());
        let mut o = typ.to_string();
        match typ {
            "welle" => welle(&mut o, &mut it, n),
            "gs" => gsp(&mut o, &mut it, n),
            "cac" => cac(&mut o, &mut it, n),
            "av" => avar(&mut o, &mut it, n),
            "flug" => flug(&mut o, &mut it, n),
            "pc" => pc(&mut o, &mut it, n),
            "ekf" => ekf(&mut o, &mut it, n),
            "ml" => ml(&mut o, &mut it, n),
            "ewc" => ewc(&mut o, &mut it, n),
            _ => {}
        }
        writeln!(out, "{o}").unwrap();
    }
}
