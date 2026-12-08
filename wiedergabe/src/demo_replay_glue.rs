// SPDX-License-Identifier: GPL-2.0-or-later
// Übersetzt aus OpenSoar/XCSoar (Copyright The XCSoar Project)

//! `Replay/DemoReplayGlue.cpp/.hpp`
//!
//! `DeviceBlackboard` (Position/Höhe/Wind/Gelände) wird abstrahiert: die Werte, die das Original dort
//! liest, stehen in [`BlackboardView`]. Die `ProtectedTaskManager`-Sperre ist ein `RefCell`.

use crate::abstract_replay::AbstractReplay;
use crate::demo_replay::DemoReplay;
use crate::task_accessor::TaskAccessor;
use engine_task::task_manager::TaskManager;
use geo_core::{GeoPoint, SpeedVector};
use nmea::info::NmeaInfo;
use std::cell::RefCell;
use std::rc::Rc;

/// Was `DemoReplayGlue` am `DeviceBlackboard` liest.
#[derive(Clone, Copy, Debug)]
pub struct BlackboardView {
    /// `Basic().nav_altitude`
    pub nav_altitude: f64,
    /// `Basic().location`
    pub location: GeoPoint,
    /// `Calculated().GetWindOrZero()`
    pub wind: SpeedVector,
    /// `Calculated().terrain_valid`
    pub terrain_valid: bool,
    /// `Calculated().terrain_altitude`
    pub terrain_altitude: f64,
}

pub struct DemoReplayGlue {
    demo: DemoReplay,
    task_manager: Rc<RefCell<TaskManager>>,
    /// Das Original liest Gelände jeweils frisch aus dem Blackboard; hier vom Aufrufer nachführbar.
    pub terrain_valid: bool,
    pub terrain_altitude: f64,
}

impl DemoReplayGlue {
    pub fn new(view: &BlackboardView, task_manager: Rc<RefCell<TaskManager>>) -> Self {
        let mut demo = DemoReplay::default();
        {
            let mut tm = task_manager.borrow_mut();
            let ta = TaskAccessor::new(&mut tm, 0.0);
            demo.parms.set_realistic();
            demo.parms.start_alt = view.nav_altitude;
            demo.start(&ta, &view.location);
        }

        // get wind from aircraft
        demo.aircraft.get_state_mut().wind = view.wind;

        Self { demo, task_manager, terrain_valid: view.terrain_valid, terrain_altitude: view.terrain_altitude }
    }

    pub fn demo(&self) -> &DemoReplay {
        &self.demo
    }

    pub fn demo_mut(&mut self) -> &mut DemoReplay {
        &mut self.demo
    }
}

impl AbstractReplay for DemoReplayGlue {
    fn update(&mut self, data: &mut NmeaInfo) -> bool {
        let mut floor_alt = 300.0;
        if self.terrain_valid {
            floor_alt += self.terrain_altitude;
        }

        let retval = {
            let mut tm = self.task_manager.borrow_mut();
            let mut ta = TaskAccessor::new(&mut tm, floor_alt);
            self.demo.update(1.0, &mut ta)
        };

        let s = self.demo.aircraft.get_state();
        data.clock = s.time;
        data.alive.update(data.clock);
        data.provide_time(s.time);

        data.location = s.location;
        data.location_available.update(data.clock);

        data.ground_speed = s.ground_speed;
        data.ground_speed_available.update(data.clock);

        data.track = s.track;
        data.track_available.update(data.clock);

        data.gps_altitude = s.altitude;
        data.gps_altitude_available.update(data.clock);

        data.provide_pressure_altitude(s.altitude);
        data.provide_baro_altitude_true(s.altitude);

        data.gps.real = false;
        data.gps.replay = true;
        data.gps.simulator = false;

        retval
    }
}
