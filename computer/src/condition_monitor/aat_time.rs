// SPDX-License-Identifier: GPL-2.0-or-later
// Übersetzt aus OpenSoar/XCSoar (Copyright The XCSoar Project)
// Computer/ConditionMonitor/ConditionMonitorAATTime.{hpp,cpp}

use engine_task::task_type::TaskType;
use nmea::info::NmeaInfo;

use super::{ConditionMonitor, MonitorTimes};
use crate::events::{Event, MSG_AAT_TIME};
use crate::settings::ComputerSettings;
use crate::state::DerivedInfo;

pub struct ConditionMonitorAatTime {
    pub times: MonitorTimes,
}

impl ConditionMonitorAatTime {
    pub fn new() -> Self {
        Self { times: MonitorTimes::new(15.0 * 60.0, 10.0) }
    }
}

impl Default for ConditionMonitorAatTime {
    fn default() -> Self {
        Self::new()
    }
}

impl ConditionMonitor for ConditionMonitorAatTime {
    fn times(&mut self) -> &mut MonitorTimes {
        &mut self.times
    }

    fn check_condition(&mut self, _basic: &NmeaInfo, calculated: &DerivedInfo, _settings: &ComputerSettings) -> bool {
        if !calculated.flight.flying
            || calculated.common_stats.task_type != TaskType::ORDERED
            || !calculated.ordered_task_stats.task_valid
            || !calculated.ordered_task_stats.has_targets
            || !calculated.ordered_task_stats.start.has_started()
            || !calculated.common_stats.active_has_next
            || calculated.ordered_task_stats.task_finished
        {
            return false;
        }

        calculated.ordered_task_stats.total.time_remaining_now < calculated.common_stats.aat_time_remaining
    }

    fn notify(&mut self, events: &mut Vec<Event>) {
        events.push(Event::Message(MSG_AAT_TIME));
    }

    fn save_last(&mut self) {}
}
