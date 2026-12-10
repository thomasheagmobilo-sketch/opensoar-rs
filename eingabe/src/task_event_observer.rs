// SPDX-License-Identifier: GPL-2.0-or-later
// Übersetzt aus OpenSoar/XCSoar (Copyright The XCSoar Project): src/Input/TaskEventObserver.cpp/.hpp

use crate::input_events::{InputEvents, InputHost};
use crate::input_lookup::find_gce;
use engine_task::task_manager::TaskManager;
use engine_task::unordered::alternate_task::AlternateList;

/// `GetBestAlternateID()`: Kennung des ersten Ausweichziels oder `unsigned(-1)`
pub fn best_alternate_id_of(alternates: &AlternateList) -> u32 {
    match alternates.first() {
        None => u32::MAX,
        Some(a) => a.waypoint.id.get(),
    }
}

/// `TaskEventObserver`
pub struct TaskEventObserver {
    best_alternate_id: u32,
}

impl Default for TaskEventObserver {
    fn default() -> Self {
        Self::new()
    }
}

impl TaskEventObserver {
    pub fn new() -> Self {
        TaskEventObserver { best_alternate_id: u32::MAX }
    }

    pub fn best_alternate_id(&self) -> u32 {
        self.best_alternate_id
    }

    /// `Check()` mit der Ausweichliste (Kern von Check(const TaskManager &))
    pub fn check_alternates<H: InputHost>(&mut self, alternates: &AlternateList, events: &mut InputEvents<H>) {
        let new_id = best_alternate_id_of(alternates);
        if new_id != self.best_alternate_id {
            self.best_alternate_id = new_id;
            events.process_glide_computer(gce_alternate_changed());
        }
    }

    /// `Check(const TaskManager &)`
    pub fn check<H: InputHost>(&mut self, tm: &TaskManager, events: &mut InputEvents<H>) {
        self.check_alternates(tm.get_alternates(), events);
    }
}

/// GCE_ALTERNATE_CHANGED (Index in Text2GCE)
pub fn gce_alternate_changed() -> u32 {
    find_gce(b"ALTERNATE_CHANGED") as u32
}
