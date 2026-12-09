// SPDX-License-Identifier: GPL-2.0-or-later
// Übersetzt aus OpenSoar/XCSoar (Copyright The XCSoar Project)

//! Blackboard/DeviceBlackboard.hpp/.cpp. Mutex und `TriggerMergeThread()` entfallen: `schedule_merge`
//! zählt nur (`merge_triggers`). Die Uhr `now` ersetzt `steady_clock::now()`; der Konstruktor bekommt
//! Uhr und UTC-Zeit statt `NowUTC()`. `is_simulator()` ist das Feld `simulator`.
use crate::simulator::Simulator;
use basis_core::time::wrap_clock::WrapClock;
use basis_core::{BrokenDateTime, TimeStamp};
use computer::settings::ComputerSettings;
use computer::state::{DerivedInfo, MoreData};
use geo_core::GeoPoint;
use math_core::Angle;
use nmea::info::NmeaInfo;

/// `NUMDEV` (Device/Features.hpp)
pub const NUMDEV: usize = 6;

pub struct DeviceBlackboard {
    pub gps_info: MoreData,
    pub calculated_info: DerivedInfo,
    pub computer_settings: ComputerSettings,
    pub simulator_flag: Simulator,
    pub per_device_data: [NmeaInfo; NUMDEV],
    pub real_data: NmeaInfo,
    pub simulator_data: NmeaInfo,
    pub replay_data: NmeaInfo,
    pub real_clock: WrapClock,
    pub replay_clock: WrapClock,
    /// `is_simulator()`
    pub simulator: bool,
    /// Aufzeichnung statt Thread: Zahl der `TriggerMergeThread()`-Aufrufe
    pub merge_triggers: u32,
}

/// `NMEAInfo::Reset()` einschließlich `UpdateClock()`.
fn reset_at(info: &mut NmeaInfo, now: TimeStamp) {
    info.reset();
    info.update_clock(now);
}

/// `WrapClock::Normalise(NMEAInfo &)`
fn normalise_info(clock: &mut WrapClock, basic: &mut NmeaInfo) {
    if basic.time_available.is_valid() {
        // replace "time" with the normalised time stamp
        let time = basic.date_time_utc.time;
        basic.time = clock.normalise(basic.time, &mut basic.date_time_utc.date, &time);
    }
}

impl DeviceBlackboard {
    /// Initializes the DeviceBlackboard. `now`/`utc` ersetzen `UpdateClock()`/`BrokenDateTime::NowUTC()`.
    pub fn new(now: TimeStamp, utc: BrokenDateTime) -> Self {
        let mut gps_info = MoreData::zeroed();
        let mut calculated_info = DerivedInfo::zeroed();
        // Clear the gps_info and calculated_info
        gps_info.reset();
        calculated_info.reset();

        // Set GPS assumed time to system time
        gps_info.update_clock(now);
        gps_info.date_time_utc = utc;
        gps_info.time = TimeStamp::new(utc.time.duration_since_midnight() as f64);

        let per_device_data: [NmeaInfo; NUMDEV] = std::array::from_fn(|_| gps_info.info.clone());
        let real_data = gps_info.info.clone();
        let mut simulator_data = gps_info.info.clone();
        let replay_data = gps_info.info.clone();

        let simulator_flag = Simulator;
        simulator_flag.init(&mut simulator_data);

        Self {
            gps_info,
            calculated_info,
            computer_settings: ComputerSettings::zeroed(),
            simulator_flag,
            per_device_data,
            real_data,
            simulator_data,
            replay_data,
            real_clock: WrapClock::new(),
            replay_clock: WrapClock::new(),
            simulator: false,
            merge_triggers: 0,
        }
    }

    pub fn basic(&self) -> &MoreData {
        &self.gps_info
    }

    pub fn calculated(&self) -> &DerivedInfo {
        &self.calculated_info
    }

    pub fn read_blackboard(&mut self, derived_info: &DerivedInfo) {
        self.calculated_info = derived_info.clone();
    }

    pub fn read_computer_settings(&mut self, settings: &ComputerSettings) {
        self.computer_settings = settings.clone();
    }

    pub fn real_state_device(&self, i: usize) -> &NmeaInfo {
        &self.per_device_data[i]
    }

    pub fn set_real_state(&mut self, i: usize) -> &mut NmeaInfo {
        &mut self.per_device_data[i]
    }

    pub fn lock_get_device_data_update_clock(&mut self, i: usize, now: TimeStamp) -> NmeaInfo {
        self.per_device_data[i].update_clock(now);
        self.per_device_data[i].clone()
    }

    pub fn lock_set_device_data_schedule_merge(&mut self, i: usize, src: &NmeaInfo) {
        self.per_device_data[i] = src.clone();
        self.schedule_merge();
    }

    pub fn set_simulator_state(&mut self) -> &mut NmeaInfo {
        &mut self.simulator_data
    }

    pub fn set_replay_state(&mut self) -> &mut NmeaInfo {
        &mut self.replay_data
    }

    pub fn real_state(&self) -> &NmeaInfo {
        &self.real_data
    }

    pub fn is_flarm(&self, i: usize) -> bool {
        self.per_device_data[i].flarm.is_detected()
    }

    /// Sets the location and altitude to loc and alt. Called at startup when no gps data available yet.
    pub fn set_startup_location(&mut self, loc: GeoPoint, alt: f64, now: TimeStamp) {
        if self.calculated_info.flight.flying {
            return;
        }

        for i in self.per_device_data.iter_mut() {
            if !i.location_available.is_valid() {
                i.set_fake_location(loc, alt);
            }
        }

        if !self.real_data.location_available.is_valid() {
            self.real_data.set_fake_location(loc, alt);
        }

        if self.simulator {
            self.simulator_data.set_fake_location(loc, alt);
            self.simulator_flag.touch(&mut self.simulator_data, now);
        }

        self.schedule_merge();
    }

    /// Stops the replay
    pub fn stop_replay(&mut self, now: TimeStamp) {
        reset_at(&mut self.replay_data, now);
        self.schedule_merge();
    }

    pub fn process_simulation(&mut self, now: TimeStamp) {
        if !self.simulator {
            return;
        }
        self.simulator_flag.process(&mut self.simulator_data, now);
        self.schedule_merge();
    }

    pub fn set_simulator_location(&mut self, location: GeoPoint, now: TimeStamp) {
        let basic = &mut self.simulator_data;
        self.simulator_flag.touch(basic, now);
        basic.track = location.bearing(&basic.location).reciprocal();
        basic.location = location;
        self.schedule_merge();
    }

    /// Sets the GPS speed and indicated airspeed to val
    pub fn set_speed(&mut self, val: f64, now: TimeStamp) {
        let basic = &mut self.simulator_data;
        self.simulator_flag.touch(basic, now);
        basic.ground_speed = val;
        self.schedule_merge();
    }

    /// Sets the TrackBearing to val
    pub fn set_track(&mut self, val: Angle, now: TimeStamp) {
        self.simulator_flag.touch(&mut self.simulator_data, now);
        self.simulator_data.track = val.as_bearing();
        self.schedule_merge();
    }

    /// Sets the altitude and barometric altitude to val
    pub fn set_altitude(&mut self, val: f64, now: TimeStamp) {
        let basic = &mut self.simulator_data;
        self.simulator_flag.touch(basic, now);
        basic.gps_altitude = val;
        self.schedule_merge();
    }

    pub fn expire_wall_clock(&mut self, now: TimeStamp) {
        if !self.gps_info.alive.is_valid() {
            return;
        }

        let mut modified = false;
        for basic in self.per_device_data.iter_mut() {
            if !basic.alive.is_valid() {
                continue;
            }

            basic.expire_wall_clock(now);
            if !basic.alive.is_valid() {
                modified = true;
            }
        }

        if modified {
            self.schedule_merge();
        }
    }

    pub fn schedule_merge(&mut self) {
        // TriggerMergeThread()
        self.merge_triggers += 1;
    }

    pub fn merge(&mut self, now: TimeStamp) {
        reset_at(&mut self.real_data, now);
        for basic in self.per_device_data.iter_mut() {
            if !basic.alive.is_valid() {
                continue;
            }

            basic.update_clock(now);
            basic.expire();
            self.real_data.complement(basic);
        }

        normalise_info(&mut self.real_clock, &mut self.real_data);

        if self.replay_data.alive.is_valid() {
            self.replay_data.expire();
            self.gps_info.info = self.replay_data.clone();

            // WrapClock operates on the replay_data copy to avoid feeding back BrokenDate modifications to
            // the NMEA parser, as this would trigger its time warp checks
            normalise_info(&mut self.replay_clock, &mut self.gps_info.info);
        } else if self.simulator_data.alive.is_valid() {
            self.simulator_data.update_clock(now);
            self.simulator_data.expire();
            self.gps_info.info = self.simulator_data.clone();
        } else {
            self.gps_info.info = self.real_data.clone();
        }
    }
}
