// SPDX-License-Identifier: GPL-2.0-or-later
// Übersetzt aus OpenSoar/XCSoar (Copyright The XCSoar Project)

//! Device/Simulator.hpp/.cpp. Die Uhr `now` ersetzt `steady_clock::now()` in `NMEAInfo::UpdateClock()`.
//! Das `assert(is_simulator())` des Originals entfällt wie im Android-Release (NDEBUG).
use basis_core::TimeStamp;
use geo_core::earth_math::find_latitude_longitude;
use geo_core::GeoPoint;
use math_core::Angle;
use nmea::info::NmeaInfo;

#[derive(Default)]
pub struct Simulator;

impl Simulator {
    pub fn init(&self, basic: &mut NmeaInfo) {
        // just in case DeviceBlackboard::SetStartupLocation never gets called, set some dummy values
        // that are better than uninitialised values
        basic.location = GeoPoint::zero();
        basic.track = Angle::zero();
        basic.ground_speed = 0.0;
        basic.gps_altitude = 0.0;
    }

    /// Update the clock and a few important Validity attributes, as if there had been a new GPS fix,
    /// without actually modifying the values.
    pub fn touch(&self, basic: &mut NmeaInfo, now: TimeStamp) {
        basic.update_clock(now);
        basic.alive.update(basic.clock);
        basic.gps.simulator = true;
        basic.gps.real = false;

        basic.location_available.update(basic.clock);
        basic.track_available.update(basic.clock);
        basic.ground_speed_available.update(basic.clock);
        basic.gps_altitude_available.update(basic.clock);

        basic.time_available.update(basic.clock);
        basic.time = TimeStamp::new(basic.time.value + 1.0);
        basic.date_time_utc = basic.date_time_utc.add_seconds(1);
    }

    pub fn process(&self, basic: &mut NmeaInfo, now: TimeStamp) {
        self.touch(basic, now);
        basic.location = find_latitude_longitude(&basic.location, basic.track, basic.ground_speed);
    }
}
