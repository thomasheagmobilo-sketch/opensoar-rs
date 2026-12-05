// SPDX-License-Identifier: GPL-2.0-or-later
// Übersetzt aus OpenSoar/XCSoar (Copyright The XCSoar Project)

use super::task_dijkstra::TaskDijkstra;
use geo_core::SearchPoint;

pub struct TaskDijkstraMin {
    pub base: TaskDijkstra,
}

impl TaskDijkstraMin {
    #[allow(clippy::new_without_default)] // API 1:1 zu C++-Konstruktor
    pub fn new() -> Self {
        Self {
            base: TaskDijkstra::new(true),
        }
    }

    pub fn distance_min(&mut self, current_location: &SearchPoint) -> bool {
        self.base.nav.dijkstra.clear();
        self.base.nav.dijkstra.reserve(256);
        if current_location.is_valid() {
            self.base.add_start_edges(0, current_location);
        } else {
            self.base.add_zero_start_edges();
        }
        self.base.run()
    }
}

