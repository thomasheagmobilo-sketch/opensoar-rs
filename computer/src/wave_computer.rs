// SPDX-License-Identifier: GPL-2.0-or-later
// Übersetzt aus OpenSoar/XCSoar (Copyright The XCSoar Project)

//! Computer/WaveComputer.{hpp,cpp}

use crate::least_squares::LeastSquares;
use crate::state::{FlyingState, WaveInfo, WaveResult};
use crate::state_clock::StateClock;
use basis_core::time::delta_time::DeltaTime;
use basis_core::TimeStamp;
use geo_core::flat::flat_line::FlatLine;
use geo_core::flat::flat_point::FlatPoint;
use geo_core::flat::flat_projection::FlatProjection;
use math_core::Angle;
use nmea::info::NmeaInfo;
use nmea::validity::Validity;

pub struct WaveComputer {
    pub last_enabled: bool,
    pub delta_time: DeltaTime,
    pub last_location_available: Validity,
    pub last_netto_vario_available: Validity,
    pub sinking_clock: StateClock<20, 5>,
    pub projection: FlatProjection,
    pub ls: LeastSquares,
    pub waves: Vec<WaveInfo>,
}

/// Validity, die für `netto_vario_available` gilt (Kludge aus dem Original).
fn get_netto_vario_available(basic: &NmeaInfo) -> Validity {
    if basic.netto_vario_available.is_valid() {
        return basic.netto_vario_available;
    }
    if basic.total_energy_vario_available.is_valid() {
        return basic.total_energy_vario_available;
    }
    if basic.noncomp_vario_available.is_valid() {
        return basic.noncomp_vario_available;
    }
    if basic.pressure_altitude_available.is_valid() {
        return basic.pressure_altitude_available;
    }
    if basic.baro_altitude_available.is_valid() {
        return basic.baro_altitude_available;
    }
    basic.gps_altitude_available
}

fn get_wave_info(ls: &LeastSquares, projection: &FlatProjection, time: TimeStamp) -> WaveInfo {
    if !ls.has_result() {
        return WaveInfo::undefined();
    }

    let flat_location = FlatPoint::new(ls.get_middle_x(), ls.get_average_y());
    let location = projection.unproject_float(flat_location);

    let a = projection.unproject_float(FlatPoint::new(ls.get_min_x(), ls.get_y_at_min_x()));
    let b = projection.unproject_float(FlatPoint::new(ls.get_max_x(), ls.get_y_at_max_x()));

    let bearing = a.bearing(&b);
    let normal = (bearing + Angle::quarter_circle()).as_bearing();

    WaveInfo { location, a, b, normal, time }
}

fn is_ratio_in_range(ratio: f64) -> bool {
    ratio > -0.1 && ratio < 1.1
}

/// Line2D::Interpolate
fn interpolate(line: &FlatLine, ratio: f64) -> FlatPoint {
    FlatPoint::new(
        line.a.x * (1.0 - ratio) + line.b.x * ratio,
        line.a.y * (1.0 - ratio) + line.b.y * ratio,
    )
}

/// Line2D::ProjectedRatio
fn projected_ratio(line: &FlatLine, p: FlatPoint) -> f64 {
    let v = line.get_vector();
    let dp = FlatPoint::new(p.x - line.a.x, p.y - line.a.y);
    (v.x * dp.x + v.y * dp.y) / line.get_squared_distance()
}

fn interpolate_clip(line: &FlatLine, ratio: f64) -> FlatPoint {
    if ratio <= 0.0 {
        line.a
    } else if ratio >= 1.0 {
        line.b
    } else {
        interpolate(line, ratio)
    }
}

struct RatioAndDistance {
    ratio: f64,
    squared_distance: f64,
}

fn calc_ratio_and_distance(line: &FlatLine, point: FlatPoint) -> RatioAndDistance {
    let ratio = projected_ratio(line, point);
    let projected = interpolate_clip(line, ratio);
    let d = point - projected;
    RatioAndDistance { ratio, squared_distance: d.x * d.x + d.y * d.y }
}

/// Prüft, ob die beiden Wellenlinien passen, und führt sie zusammen (nach `a`).
fn merge_lines_flat(a: &mut FlatLine, b: FlatLine) -> bool {
    let a_sq = a.get_squared_distance();
    let b_sq = b.get_squared_distance();
    // std::max(a, b) = (a < b) ? b : a; std::min(a, b) = (b < a) ? b : a
    let mx = if a_sq < b_sq { b_sq } else { a_sq };
    let mn = if b_sq < a_sq { b_sq } else { a_sq };
    let max_sq_distance = (mx + 2.0 * mn) / 250.0;

    let results = [
        calc_ratio_and_distance(a, b.a),
        calc_ratio_and_distance(a, b.b),
        calc_ratio_and_distance(&b, a.a),
        calc_ratio_and_distance(&b, a.b),
    ];

    /* if two out of 4 line endpoints must be near the other line */
    let mut n_distance_ok = 0u32;
    for i in results.iter() {
        if i.squared_distance <= max_sq_distance {
            n_distance_ok += 1;
        }
    }
    if n_distance_ok < 2 {
        return false;
    }

    /* the ratio of at least one point must be in range */
    let mut n_ratio_ok = 0u32;
    for i in results.iter() {
        if is_ratio_in_range(i.ratio) {
            n_ratio_ok += 1;
        }
    }
    if n_ratio_ok == 0 {
        return false;
    }

    /* we can merge!  now check if we should extend the original (old)
       line because the new one exceeds it */
    if results[0].ratio < 0.0 {
        a.a = b.a;
    }
    if results[1].ratio > 1.0 {
        a.b = b.b;
    }
    true
}

fn merge_lines(
    i: &mut WaveInfo,
    new_wave: &WaveInfo,
    new_length: f64,
    new_line: FlatLine,
    projection: &FlatProjection,
) -> bool {
    let mut delta_angle = (new_wave.normal - i.normal).as_delta();
    if delta_angle > Angle::quarter_circle() {
        delta_angle -= Angle::half_circle();
    } else if delta_angle < -Angle::quarter_circle() {
        delta_angle += Angle::half_circle();
    }

    /* basic direction check */
    let max_delta_angle = Angle::degrees(20.0);
    if delta_angle > max_delta_angle || delta_angle < -max_delta_angle {
        return false;
    }

    /* basic range check */
    let il = i.get_length();
    let max_distance = if new_length < il { il } else { new_length };
    // Das Original prüft im vierten Term erneut i.a gegen new_wave.b (nicht i.b); so nachgebildet.
    if i.a.distance_s(&new_wave.a) > max_distance
        && i.b.distance_s(&new_wave.a) > max_distance
        && i.a.distance_s(&new_wave.b) > max_distance
        && i.a.distance_s(&new_wave.b) > max_distance
    {
        return false;
    }

    let mut other_line = FlatLine::new(projection.project_float(&i.a), projection.project_float(&i.b));
    if other_line.a.x > other_line.b.x {
        /* rearrange a and b to get well-defined order */
        std::mem::swap(&mut other_line.a, &mut other_line.b);
    }

    if !merge_lines_flat(&mut other_line, new_line) {
        return false;
    }

    i.a = projection.unproject_float(other_line.a);
    i.b = projection.unproject_float(other_line.b);

    let bearing = i.a.bearing(&i.b);
    i.normal = (bearing + Angle::quarter_circle()).as_bearing();
    i.time = new_wave.time;
    true
}

impl WaveComputer {
    /// Wertinitialisierung wie `memset(0)` mit anschliessend leerer Liste.
    pub fn zeroed() -> Self {
        Self {
            last_enabled: false,
            delta_time: DeltaTime::new(),
            last_location_available: Validity::default(),
            last_netto_vario_available: Validity::default(),
            sinking_clock: StateClock::zeroed(),
            projection: FlatProjection::default(),
            ls: LeastSquares::zeroed(),
            waves: Vec::new(),
        }
    }

    /// WaveComputer::Reset() setzt nur last_enabled zurück.
    pub fn reset(&mut self) {
        self.last_enabled = false;
    }

    fn initialise(&mut self) {
        self.delta_time.reset();
        self.reset_current();
        self.waves.clear();
    }

    fn reset_current(&mut self) {
        self.last_location_available.clear();
        self.last_netto_vario_available.clear();
        self.sinking_clock.clear();
        self.ls.reset();
    }

    // C++: !(i.time < min_time) behaelt auch unvergleichbare Zeiten (NaN) - bewusst nicht zu >= umgeschrieben
    #[allow(clippy::neg_cmp_op_on_partial_ord)]
    fn decay(&mut self, min_time: TimeStamp) {
        self.waves.retain(|i| !(i.time < min_time));
    }

    fn found_wave(&mut self, new_wave: &WaveInfo) {
        /* check if we can merge the new wave with an existing one to
           unclutter the screen */
        let projection = FlatProjection::new(new_wave.location);
        let new_length = new_wave.get_length();
        let mut new_line =
            FlatLine::new(projection.project_float(&new_wave.a), projection.project_float(&new_wave.b));
        if new_line.a.x > new_line.b.x {
            /* rearrange a and b to get well-defined order */
            std::mem::swap(&mut new_line.a, &mut new_line.b);
        }

        for i in self.waves.iter_mut() {
            if merge_lines(i, new_wave, new_length, new_line, &projection) {
                return;
            }
        }

        // std::list::push_front
        self.waves.insert(0, *new_wave);
    }

    pub fn compute(&mut self, basic: &NmeaInfo, flight: &FlyingState, result: &mut WaveResult, enabled: bool) {
        let new_enabled = enabled;
        if new_enabled != self.last_enabled {
            self.last_enabled = new_enabled;

            if new_enabled {
                /* the WaveComputer has just been enabled - initialise internal state */
                self.initialise();
            } else {
                /* the WaveComputer has just been disabled - clear the result */
                result.clear();
            }
        }

        if !new_enabled {
            /* we're disabled: bail out */
            return;
        }

        if !flight.is_gliding() {
            /* no wave calculations while not in gliding free-flight */
            self.reset_current();
            return;
        }

        let netto_vario_available = get_netto_vario_available(basic);

        if !basic.location_available.modified(&self.last_location_available)
            || !netto_vario_available.modified(&self.last_netto_vario_available)
        {
            /* no new data since the last call; need both a new GPS location
               and a vario value */
            return;
        }

        let dt = self.delta_time.update(basic.time, 0.5, 20.0);
        if dt < 0.0 {
            /* time warp */
            self.reset();
        }

        if dt <= 0.0 {
            /* throttle */
            return;
        }

        let vario = basic.netto_vario;
        let threshold = 0.5_f64;

        if vario > threshold {
            /* positive vario value - feed it to the LeastSquares instance */
            if self.ls.is_empty() {
                /* initialise the projection each time we inspect a new wave
                   "candidate" */
                self.projection.set_center(basic.location);
            }

            let flat = self.projection.project_float(&basic.location);
            self.ls.update(flat.x, flat.y, vario - threshold / 2.0);
        }

        if vario < 0.0 {
            self.sinking_clock.add(dt);
        } else {
            self.sinking_clock.subtract(dt);
        }

        let sinking = self.sinking_clock.ge(dt + 1.0);
        if sinking {
            /* we've been sinking; stop calculating the current wave; prepare
               to flush the LeastSquares instance */
            if self.ls.get_count() > 30 {
                /* we've been lifting in the wave for some time; see if we
                   really spotted a wave */
                let t = if basic.time_available.is_valid() { basic.time } else { TimeStamp::undefined() };
                let wave = get_wave_info(&self.ls, &self.projection, t);
                if wave.is_defined() {
                    /* yes, spotted a wave: copy it from the LeastSquares
                       instance to the list of waves */
                    self.found_wave(&wave);
                }
            }

            self.ls.reset();
        }

        if basic.time_available.is_valid() {
            /* forget all waves which are older than 8 hours */
            self.decay(basic.time - 28800.0);
        }

        /* fill the WaveResult */
        result.clear();

        /* first copy the wave that is currently being calculated (partial data) */
        let t = if basic.time_available.is_valid() { basic.time } else { TimeStamp::undefined() };
        let wave = get_wave_info(&self.ls, &self.projection, t);
        if wave.is_defined() {
            result.waves.push(wave);
        }

        /* now copy the rest */
        for i in self.waves.iter() {
            if result.waves.len() >= WaveResult::MAX_WAVES {
                break;
            }
            result.waves.push(*i);
        }

        /* remember some data for the next iteration */
        self.last_location_available = basic.location_available;
        self.last_netto_vario_available = netto_vario_available;
    }
}
