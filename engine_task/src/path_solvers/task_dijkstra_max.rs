// SPDX-License-Identifier: GPL-2.0-or-later
// Übersetzt aus OpenSoar/XCSoar (Copyright The XCSoar Project)

use super::task_dijkstra::TaskDijkstra;

pub struct TaskDijkstraMax {
    pub base: TaskDijkstra,
}

impl TaskDijkstraMax {
    #[allow(clippy::new_without_default)] // API 1:1 zu C++-Konstruktor
    pub fn new() -> Self {
        Self {
            base: TaskDijkstra::new(false),
        }
    }

    pub fn distance_max(&mut self) -> bool {
        self.base.nav.dijkstra.clear();
        self.base.nav.dijkstra.reserve(256);
        self.base.add_zero_start_edges();
        self.base.run()
    }
}

