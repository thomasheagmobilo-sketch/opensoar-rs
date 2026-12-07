// SPDX-License-Identifier: GPL-2.0-or-later
// Übersetzt aus OpenSoar/XCSoar (Copyright The XCSoar Project)

//! `Replay/Replay.cpp/.hpp` (Steuerung).
//!
//! Abstrahiert (nicht übersetzt): `UI::Timer` (der Zeitplan aus `OnTimer` steht als
//! [`Replay::next_schedule_ns`] zur Verfügung), `DeviceBlackboard` samt Mutex und `ScheduleMerge`
//! (das, was das Original per `SetReplayState() = ...` veröffentlicht, gibt [`Replay::update`] zurück),
//! `Logger::ClearBuffer`, `StopReplay`. Die Wanduhr (`PeriodClock::ElapsedUpdate`) wird als `now`
//! (Nanosekunden einer steigenden Uhr) vom Aufrufer vorgegeben.

use crate::abstract_replay::AbstractReplay;
use crate::catmull_rom::CatmullRomInterpolator;
use crate::line_reader::LineReader;
use basis_core::PeriodClock;
use basis_core::TimeStamp;
use basis_core::time::period_clock::Stamp;
use device_drivers::Device;
use engine_glide::FloatDuration;
use nmea::info::NmeaInfo;

/// Quellen, die `Replay::Start` im Original selbst erzeugt (Datei, Gerät der Einstellungen, Demo).
pub trait ReplayFactory {
    /// `new DemoReplayGlue(device_blackboard, task_manager)`
    fn demo(&mut self) -> Box<dyn AbstractReplay>;
    /// `std::make_unique<FileLineReaderA>(path)`
    fn open(&mut self, path: &str) -> Box<dyn LineReader>;
    /// `CommonInterface::GetSystemSettings().devices[0]` als fertiges Gerät
    fn device(&mut self) -> Option<Box<dyn Device>>;
}

pub struct Replay {
    time_scale: f64,
    replay: Option<Box<dyn AbstractReplay>>,
    path: String,
    /// The time of day according to replay input. This is negative if unknown.
    virtual_time: TimeStamp,
    /// If not negative: fast-forward mode (see Replay.hpp).
    fast_forward: TimeStamp,
    /// Keeps track of the wall-clock time between two Update() calls.
    clock: PeriodClock,
    /// The last NMEAInfo returned by the `AbstractReplay` instance.
    next_data: NmeaInfo,
    cli: Option<CatmullRomInterpolator>,
    /// Zähler der `Logger::ClearBuffer()`-Aufrufe des Originals (in `Stop` und `Start`).
    pub logger_clears: u32,
}

/// `std::clamp` für ganzzahlige Dauern
fn clamp_i64(v: i64, lo: i64, hi: i64) -> i64 {
    if v < lo {
        lo
    } else if hi < v {
        hi
    } else {
        v
    }
}

fn ends_with_ignore_case_igc(path: &str) -> bool {
    let b = path.as_bytes();
    b.len() >= 4 && b[b.len() - 4..].eq_ignore_ascii_case(b".igc")
}

impl Default for Replay {
    fn default() -> Self {
        Self {
            time_scale: 1.0,
            replay: None,
            path: String::new(),
            virtual_time: TimeStamp::new(0.0),
            fast_forward: TimeStamp::new(0.0),
            clock: PeriodClock::new(),
            next_data: NmeaInfo::zeroed(),
            cli: None,
            logger_clears: 0,
        }
    }
}

impl Replay {
    pub fn is_active(&self) -> bool {
        self.replay.is_some()
    }

    pub fn stop(&mut self) {
        if self.replay.is_none() {
            return;
        }
        self.replay = None;
        self.cli = None;
        self.logger_clears += 1;
    }

    pub fn start(&mut self, path: &str, factory: &mut dyn ReplayFactory) {
        // make sure the old AbstractReplay instance has cleaned up before creating a new one
        self.stop();

        self.path = path.to_string();

        if path.is_empty() {
            self.replay = Some(factory.demo());
        } else if ends_with_ignore_case_igc(path) {
            let reader = factory.open(path);
            self.replay = Some(Box::new(crate::igc_replay::IgcReplay::new(reader)));
            let mut cli = CatmullRomInterpolator::new(0.98);
            cli.reset();
            self.cli = Some(cli);
        } else {
            let reader = factory.open(path);
            let device = factory.device();
            self.replay = Some(Box::new(crate::nmea_replay::NmeaReplay::new(reader, device)));
        }

        self.logger_clears += 1;

        self.virtual_time = TimeStamp::undefined();
        self.fast_forward = TimeStamp::undefined();
        self.next_data.reset();
    }

    pub fn get_filename(&self) -> &str {
        &self.path
    }

    pub fn get_time_scale(&self) -> f64 {
        self.time_scale
    }

    pub fn set_time_scale(&mut self, time_scale: f64) {
        self.time_scale = time_scale;
    }

    /// Start fast-forwarding the replay by the specified number of seconds.
    pub fn fast_forward(&mut self, delta_s: FloatDuration) -> bool {
        if !self.is_active() {
            return false;
        }

        if self.virtual_time.is_defined() {
            self.fast_forward = self.virtual_time + delta_s;
            true
        } else {
            self.fast_forward = TimeStamp::new(delta_s);
            false
        }
    }

    pub fn get_virtual_time(&self) -> TimeStamp {
        self.virtual_time
    }

    /// `Replay::Update()`: der Rückgabewert (Original: bool) und die ggf. veröffentlichten Daten.
    pub fn update(&mut self, now: Stamp) -> (bool, Option<NmeaInfo>) {
        if self.replay.is_none() {
            return (false, None);
        }

        if self.time_scale <= 0.0 {
            // replay is paused: keep the clock current, so unpausing does not fast-forward
            self.clock.update(now);
            return (true, None);
        }

        let old_virtual_time = self.virtual_time;

        if self.virtual_time.is_defined() {
            // update the virtual time
            if !self.fast_forward.is_defined() {
                let elapsed = self.clock.elapsed(now);
                self.clock.update(now);
                // duration<int64, nano> * double -> duration<double, nano> -> duration<double>
                self.virtual_time += (elapsed as f64 * self.time_scale) / 1e9;
            } else {
                self.clock.update(now);
                self.virtual_time += 1.0;
                if self.virtual_time >= self.fast_forward {
                    self.fast_forward = TimeStamp::undefined();
                }
            }
        }

        let published;

        if self.cli.is_none() || self.fast_forward.is_defined() {
            if self.next_data.time_available.is_valid() && self.virtual_time < self.next_data.time {
                // still not time to use next_data
                return (true, None);
            }

            let before = self.next_data.clone();

            loop {
                let replay = self.replay.as_mut().unwrap();
                if !replay.update(&mut self.next_data) {
                    self.stop();
                    return (false, Some(before));
                }

                if self.next_data.time_available.is_valid() {
                    if !self.virtual_time.is_defined() {
                        self.virtual_time = self.next_data.time;
                        if self.fast_forward.is_defined() {
                            self.fast_forward = self.virtual_time + self.fast_forward.to_duration();
                        }
                        self.clock.update(now);
                        break;
                    }

                    if self.next_data.time >= self.virtual_time {
                        break;
                    }

                    if self.next_data.time < old_virtual_time {
                        // time warp; that can happen on midnight wraparound during NMEA replay
                        self.virtual_time = self.next_data.time;
                        break;
                    }
                }
            }
            published = Some(before);
        } else {
            while self.cli.as_ref().unwrap().need_data(self.virtual_time) {
                let replay = self.replay.as_mut().unwrap();
                if !replay.update(&mut self.next_data) {
                    self.stop();
                    return (false, None);
                }

                if self.next_data.time_available.is_valid() {
                    let d = &self.next_data;
                    self.cli.as_mut().unwrap().update(d.time, d.location, d.gps_altitude, d.pressure_altitude);
                }
            }

            let cli = self.cli.as_ref().unwrap();
            if !self.virtual_time.is_defined() {
                self.virtual_time = cli.get_max_time();
                // Replay.cpp:164-165 (fast_forward + Dauer) entfaellt: dieser Zweig wird nur mit
                // undefiniertem fast_forward betreten (Bedingung `cli == nullptr || fast_forward.IsDefined()`).
                self.clock.update(now);
            }

            let r = cli.interpolate(self.virtual_time);
            let v = cli.get_vector(self.virtual_time);

            let mut data = self.next_data.clone();
            data.clock = self.virtual_time;
            data.alive.update(data.clock);
            data.provide_time(self.virtual_time);

            data.location = r.location;
            data.location_available.update(data.clock);

            data.ground_speed = v.distance;
            data.ground_speed_available.update(data.clock);

            data.track = v.bearing;
            data.track_available.update(data.clock);

            data.gps_altitude = r.gps_altitude;
            data.gps_altitude_available.update(data.clock);

            data.provide_pressure_altitude(r.baro_altitude);
            data.provide_baro_altitude_true(r.baro_altitude);

            published = Some(data);
        }

        (true, published)
    }

    /// Der Zeitplan aus `Replay::OnTimer()` nach einem erfolgreichen `Update()`, in Nanosekunden.
    pub fn next_schedule_ns(&self) -> Stamp {
        if self.time_scale <= 0.0 {
            1_000_000_000
        } else if self.fast_forward.is_defined() {
            100_000_000
        } else if !self.virtual_time.is_defined() || !self.next_data.time_available.is_valid() {
            500_000_000
        } else if self.cli.is_some() {
            1_000_000_000
        } else {
            let lower: Stamp = 100_000_000;
            let upper: Stamp = 3_000_000_000;
            // FloatDuration delta_s = (next.time - virtual_time) / time_scale;
            let delta_s = (self.next_data.time - self.virtual_time) / self.time_scale;
            // duration_cast<steady_clock::duration>(duration<double>): Sekunden -> Nanosekunden, abgeschnitten
            let delta = (delta_s * 1e9) as Stamp;
            clamp_i64(delta, lower, upper)
        }
    }
}
