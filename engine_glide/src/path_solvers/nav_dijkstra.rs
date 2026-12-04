// SPDX-License-Identifier: GPL-2.0-or-later
// Übersetzt aus OpenSoar/XCSoar (Copyright The XCSoar Project)

use super::{Dijkstra, ScanTaskPoint, SolverResult};

pub const MAX_STAGES: u32 = 32;

pub trait NavDijkstraHooks {
    fn add_edges(&mut self, node: ScanTaskPoint, dijkstra: &mut Dijkstra<ScanTaskPoint, u32>);
}

pub struct NavDijkstra<H: NavDijkstraHooks> {
    pub dijkstra: Dijkstra<ScanTaskPoint, u32>,
    pub num_stages: u32,
    pub solution: [u32; MAX_STAGES as usize],
    pub hooks: H,
}

impl<H: NavDijkstraHooks> NavDijkstra<H> {
    pub fn new(num_stages: u32, hooks: H) -> Self {
        let mut nav = Self {
            dijkstra: Dijkstra::new(),
            num_stages: 0,
            solution: [0; MAX_STAGES as usize],
            hooks,
        };
        nav.set_stage_count(num_stages);
        nav
    }

    pub fn set_stage_count(&mut self, num_stages: u32) {
        self.num_stages = num_stages;
    }

    pub fn is_final_stage(&self, stage_number: u32) -> bool {
        stage_number + 1 == self.num_stages
    }

    pub fn is_final(&self, node: ScanTaskPoint) -> bool {
        self.is_final_stage(node.get_stage_number())
    }

    pub fn link(&mut self, node: ScanTaskPoint, parent: ScanTaskPoint, value: u32) -> bool {
        self.dijkstra.link(node, parent, value)
    }

    pub fn link_start(&mut self, node: ScanTaskPoint, value: u32) -> bool {
        self.link(node, node, value)
    }

    pub fn distance_general(&mut self, mut max_steps: u32) -> SolverResult {
        while !self.dijkstra.is_empty() {
            let destination = self.dijkstra.pop();

            if self.is_final(destination) {
                self.find_solution(destination);
                return SolverResult::VALID;
            } else {
                self.hooks.add_edges(destination, &mut self.dijkstra);
                if self.dijkstra.is_empty() {
                    return SolverResult::FAILED;
                }
            }

            if max_steps != 0 {
                max_steps -= 1;
            } else {
                return if self.dijkstra.is_empty() {
                    SolverResult::FAILED
                } else {
                    SolverResult::INCOMPLETE
                };
            }
        }

        SolverResult::FAILED
    }

    pub fn find_stage(&self, point: ScanTaskPoint, stage_number: u32) -> ScanTaskPoint {
        let mut p = point;
        while p.get_stage_number() > stage_number {
            p = self.dijkstra.get_predecessor(p);
        }
        p
    }

    pub fn find_start(&self, point: ScanTaskPoint) -> ScanTaskPoint {
        self.find_stage(point, 0)
    }

    pub fn find_solution(&mut self, destination: ScanTaskPoint) {
        let mut p = destination;
        loop {
            let last_stage_number = p.get_stage_number();
            self.solution[p.get_stage_number() as usize] = p.get_point_index();
            p = self.dijkstra.get_predecessor(p);
            if p.get_stage_number() == last_stage_number {
                break;
            }
        }
    }

    pub fn get_solution(&self) -> &[u32; MAX_STAGES as usize] {
        &self.solution
    }
}
