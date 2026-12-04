// SPDX-License-Identifier: GPL-2.0-or-later
// Übersetzt aus OpenSoar/XCSoar (Copyright The XCSoar Project)

use engine_glide::path_solvers::nav_dijkstra::MAX_STAGES;
use engine_glide::path_solvers::{
    Dijkstra, NavDijkstra, NavDijkstraHooks, ScanTaskPoint, SolverResult, DIJKSTRA_MINMAX_OFFSET,
};
use geo_core::{SearchPoint, SearchPointVector};

/// Kantenerzeugung von `TaskDijkstra::AddEdges` (die Randpunktlisten
/// werden hier als Kopie gehalten; sie sind waehrend eines Laufs konstant).
pub struct TaskDijkstraHooks {
    pub boundaries: Vec<SearchPointVector>,
    pub is_min: bool,
}

impl TaskDijkstraHooks {
    fn get_point(&self, sp: ScanTaskPoint) -> &SearchPoint {
        &self.boundaries[sp.get_stage_number() as usize][sp.get_point_index() as usize]
    }

    fn calc_distance_point(&self, cur: ScanTaskPoint, loc: &SearchPoint) -> u32 {
        // teure Gleitkommaformel, um Ganzzahl-Rundungsfehler zu vermeiden
        let a = &self.get_point(cur).location;
        let b = &loc.location;
        a.distance(b) as u32
    }
}

impl NavDijkstraHooks for TaskDijkstraHooks {
    fn add_edges(&mut self, cur: ScanTaskPoint, dijkstra: &mut Dijkstra<ScanTaskPoint, u32>) {
        let mut destination = ScanTaskPoint::new(cur.get_stage_number() + 1, 0);
        let dsize = self.boundaries[destination.get_stage_number() as usize].len() as u32;
        let end_index = dsize;
        while destination.get_point_index() != end_index {
            let dest_loc = *self.get_point(destination);
            let mut value = self.calc_distance_point(cur, &dest_loc);
            if !self.is_min {
                value = DIJKSTRA_MINMAX_OFFSET.wrapping_sub(value);
            }
            dijkstra.link(destination, cur, value);
            destination.increment_point_index();
        }
    }
}

pub struct TaskDijkstra {
    pub nav: NavDijkstra<TaskDijkstraHooks>,
}

impl TaskDijkstra {
    pub const MAX_STAGES: u32 = MAX_STAGES;

    pub fn new(is_min: bool) -> Self {
        let hooks = TaskDijkstraHooks {
            boundaries: vec![SearchPointVector::new(); MAX_STAGES as usize],
            is_min,
        };
        Self {
            nav: NavDijkstra::new(0, hooks),
        }
    }

    pub fn set_task_size(&mut self, size: u32) {
        self.nav.set_stage_count(size);
    }

    pub fn set_boundary(&mut self, idx: u32, boundary: &SearchPointVector) {
        self.nav.hooks.boundaries[idx as usize] = boundary.clone();
    }

    pub fn get_solution(&self, stage: u32) -> SearchPoint {
        *self
            .nav
            .hooks
            .get_point(ScanTaskPoint::new(stage, self.nav.solution[stage as usize]))
    }

    pub fn solution_index(&self, stage: u32) -> u32 {
        self.nav.solution[stage as usize]
    }

    pub fn run(&mut self) -> bool {
        let retval = self.nav.distance_general(u32::MAX) == SolverResult::VALID;
        self.nav.dijkstra.clear();
        retval
    }

    pub fn add_zero_start_edges(&mut self) {
        let stage = 0;
        let mut destination = ScanTaskPoint::new(stage, 0);
        let dsize = self.nav.hooks.boundaries[stage as usize].len() as u32;
        // nur die erste Startkante ist wirklich null, alle weiteren
        // werden hochgezaehlt (Bevorzugung des ersten Punktes)
        let mut value: u32 = 0;
        while destination.get_point_index() != dsize {
            self.nav.link_start(destination, value);
            value = value.wrapping_add(1);
            destination.increment_point_index();
        }
    }

    pub fn add_start_edges(&mut self, stage: u32, current_location: &SearchPoint) {
        let mut destination = ScanTaskPoint::new(stage, 0);
        let dsize = self.nav.hooks.boundaries[stage as usize].len() as u32;
        while destination.get_point_index() != dsize {
            let v = self
                .nav
                .hooks
                .calc_distance_point(destination, current_location);
            self.nav.link_start(destination, v);
            destination.increment_point_index();
        }
    }
}
