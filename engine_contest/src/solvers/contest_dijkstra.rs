// SPDX-License-Identifier: GPL-2.0-or-later
// Übersetzt aus OpenSoar/XCSoar (Copyright The XCSoar Project)

//! Solvers/ContestDijkstra.{hpp,cpp} samt den von ihm abgeleiteten Wettbewerben, die nur
//! Konstruktorparameter oder CalculateResult/Solve/UpdateTrace/AddEdges überschreiben
//! (OLCSprint, OLCClassic, OLCSISAT, DMStQuad, NetCoupe, Charron, XContestFree,
//! WeglideDistance, WeglideOR). Die virtuellen Überschreibungen laufen über `DijkstraKind`.

use super::abstract_contest::AbstractContest;
use super::trace_manager::{PredictedStep, TraceManager, PREDICTED_INDEX};
use crate::contest_result::ContestResult;
use crate::contest_trace::{ContestTracePoint, ContestTraceVector};
use engine_glide::path_solvers::nav_dijkstra::{NavDijkstraHooks, MAX_STAGES};
use engine_glide::{Dijkstra, NavDijkstra, ScanTaskPoint, SolverResult, DIJKSTRA_MINMAX_OFFSET};
use engine_trace_wp::trace::{Trace, TracePoint};
use geo_core::{GeoPoint, SearchPoint, SearchPointVector};

const CONTEST_QUEUE_SIZE: usize = 5000;

/// Welche abgeleitete C++-Klasse nachgebildet wird
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DijkstraKind {
    /// ContestDijkstra selbst sowie OLCClassic, DMStQuad, WeglideDistance, WeglideOR
    Plain,
    OlcSprint,
    OlcSisat,
    NetCoupe,
    Charron { plus_200km: bool },
    XContestFree { is_dhv: bool },
}

/// Zustand und Rechenlogik (im Original Member von ContestDijkstra/TraceManager/AbstractContest)
pub struct DijkstraCore {
    pub abstract_contest: AbstractContest,
    pub tm: TraceManager,
    pub kind: DijkstraKind,
    pub num_stages: u32,
    continuous: bool,
    incremental: bool,
    finished: bool,
    solution: ContestTraceVector,
    min_distance: f64,
    first_finish_candidate: u32,
    stage_weights: [u32; MAX_STAGES as usize],
}

impl DijkstraCore {
    fn is_final(&self, node: ScanTaskPoint) -> bool {
        node.get_stage_number() + 1 == self.num_stages
    }

    fn find_start(&self, dijkstra: &Dijkstra<ScanTaskPoint, u32>, point: ScanTaskPoint) -> ScanTaskPoint {
        let mut p = point;
        while p.get_stage_number() > 0 {
            p = dijkstra.get_predecessor(p);
        }
        p
    }

    fn get_stage_weight(&self, index: u32) -> u32 {
        assert!(self.num_stages <= MAX_STAGES);
        assert!(index + 1 < self.num_stages);
        self.stage_weights[index as usize]
    }

    fn get_point_sp(&self, sp: ScanTaskPoint) -> &TracePoint {
        self.tm.get_point(sp.get_point_index())
    }

    fn calc_edge_distance(&self, s1: ScanTaskPoint, s2: ScanTaskPoint) -> u32 {
        self.get_point_sp(s1).flat_distance_to(self.get_point_sp(s2))
    }

    /// ContestDijkstra::Link
    fn link(dijkstra: &mut Dijkstra<ScanTaskPoint, u32>, node: ScanTaskPoint, parent: ScanTaskPoint, value: u32) -> bool {
        dijkstra.link(node, parent, DIJKSTRA_MINMAX_OFFSET.wrapping_sub(value))
    }

    fn link_start(dijkstra: &mut Dijkstra<ScanTaskPoint, u32>, node: ScanTaskPoint) -> bool {
        dijkstra.link(node, node, 0)
    }

    fn check_min_distance(&self, origin: &GeoPoint, destination: &GeoPoint) -> bool {
        if self.min_distance <= 0.0 {
            return true;
        }
        origin.distance(destination) >= self.min_distance
    }

    /// OLCSprint::FindStart
    fn sprint_find_start(&self) -> u32 {
        assert!(self.num_stages <= MAX_STAGES);
        assert!(self.tm.n_points >= 2);
        let mut start_index = 0u32;
        let end_time = self.tm.get_point(self.tm.n_points - 1).get_time();
        if end_time > 120 * 60 {
            let start_time = end_time - 120 * 60;
            assert!(start_index < self.tm.n_points);
            while self.tm.get_point(start_index).get_time() < start_time {
                start_index += 1;
                assert!(start_index < self.tm.n_points);
            }
        }
        start_index
    }

    /// virtuelles AddStartEdges
    fn add_start_edges(&mut self, dijkstra: &mut Dijkstra<ScanTaskPoint, u32>) {
        assert!(self.num_stages <= MAX_STAGES);
        assert!(self.tm.n_points > 0);
        if self.kind == DijkstraKind::OlcSprint {
            assert!(self.num_stages > 0);
            let max_altitude = self
                .abstract_contest
                .get_maximum_start_altitude(self.tm.get_point(self.tm.n_points - 1));
            let start = ScanTaskPoint::new(0, self.sprint_find_start());
            if self.get_point_sp(start).get_integer_altitude() <= max_altitude {
                Self::link_start(dijkstra, start);
            }
            return;
        }
        let max_altitude = if self.incremental {
            self.abstract_contest
                .get_maximum_start_altitude(self.tm.get_point(self.tm.n_points - 1))
        } else {
            0
        };
        let mut destination = ScanTaskPoint::new(0, 0);
        let end = ScanTaskPoint::new(0, self.tm.n_points);
        while destination != end {
            if !self.incremental || self.get_point_sp(destination).get_integer_altitude() <= max_altitude {
                Self::link_start(dijkstra, destination);
            }
            destination.increment_point_index();
        }
    }

    /// ContestDijkstra::AddEdges(origin, first_point)
    #[allow(clippy::if_same_then_else)] // bitgleich zu C++: Zweige wie Original
    fn add_edges_from(&mut self, dijkstra: &mut Dijkstra<ScanTaskPoint, u32>, origin: ScanTaskPoint, first_point: u32) {
        let mut destination = ScanTaskPoint::new(
            origin.get_stage_number() + 1,
            origin.get_point_index().max(first_point),
        );
        let min_altitude = if self.is_final(destination) {
            let start = self.find_start(dijkstra, origin);
            self.abstract_contest.get_minimum_finish_altitude(self.get_point_sp(start))
        } else {
            0
        };
        if self.is_final(destination) && self.first_finish_candidate > destination.get_point_index() {
            destination.set_point_index(self.first_finish_candidate);
        }

        let origin_tp = *self.get_point_sp(origin);
        let weight = self.get_stage_weight(origin.get_stage_number());
        let mut previous_above = false;
        let end = ScanTaskPoint::new(destination.get_stage_number(), self.tm.n_points);
        while destination != end {
            let destination_tp = *self.get_point_sp(destination);
            let above = destination_tp.get_integer_altitude() >= min_altitude;
            if origin_tp.flat_location == destination_tp.flat_location
                || self.check_min_distance(&origin_tp.get_location(), &destination_tp.get_location())
            {
                if above {
                    let d = weight.wrapping_mul(self.calc_edge_distance(origin, destination));
                    Self::link(dijkstra, destination, origin, d);
                } else if previous_above {
                    let d = weight.wrapping_mul(self.calc_edge_distance(origin, destination));
                    Self::link(dijkstra, destination, origin, d);
                }
            }
            previous_above = above;
            destination.increment_point_index();
        }

        if self.is_final(destination) && self.tm.predicted.is_defined() {
            let d = weight.wrapping_mul(origin_tp.flat_distance_to(&self.tm.predicted));
            destination.set_point_index(PREDICTED_INDEX);
            Self::link(dijkstra, destination, origin, d);
        }
    }

    /// virtuelles AddEdges(origin)
    fn add_edges_virtual(&mut self, dijkstra: &mut Dijkstra<ScanTaskPoint, u32>, origin: ScanTaskPoint) {
        if self.kind == DijkstraKind::OlcSprint {
            let destination = ScanTaskPoint::new(origin.get_stage_number() + 1, self.tm.n_points.wrapping_sub(1));
            if self.is_final(destination) {
                let d = self
                    .get_stage_weight(origin.get_stage_number())
                    .wrapping_mul(self.calc_edge_distance(origin, destination));
                Self::link(dijkstra, destination, origin, d);
            } else {
                self.add_edges_from(dijkstra, origin, 0);
            }
            return;
        }
        self.add_edges_from(dijkstra, origin, 0);
    }

    /// ContestDijkstra::AddIncrementalEdges
    fn add_incremental_edges(&mut self, dijkstra: &mut Dijkstra<ScanTaskPoint, u32>, first_point: u32) {
        assert!(first_point < self.tm.n_points);
        assert!(self.continuous);
        assert!(self.incremental);
        assert!(self.finished);

        self.finished = false;
        self.first_finish_candidate = first_point;

        // const-Kopie der Kantentabelle: Reihenfolge wie libc++ (Wert-Snapshot vor der Schleife)
        let edges = edges_cpp_order(dijkstra);
        for (key, value) in edges {
            if self.is_final(key) {
                continue;
            }
            dijkstra.set_current_value(value);
            self.add_edges_from(dijkstra, key, first_point);
        }
        self.add_start_edges(dijkstra);
    }

    /// virtuelles UpdateTrace (OLCSprint prüft zuerst, dann ContestDijkstra::UpdateTrace)
    fn update_trace(&mut self, master: &Trace, dijkstra: &mut Dijkstra<ScanTaskPoint, u32>, force: bool) {
        if self.kind == DijkstraKind::OlcSprint {
            if master.size() < 2 {
                self.tm.clear_trace();
                return;
            }
            let first = master.front();
            let last = master.back();
            if !self.abstract_contest.is_finish_altitude_valid(first, last) {
                self.tm.clear_trace();
                return;
            }
        }
        self.update_trace_base(master, dijkstra, force);
    }

    fn update_trace_base(&mut self, master: &Trace, dijkstra: &mut Dijkstra<ScanTaskPoint, u32>, force: bool) {
        if self.tm.is_master_appended(master) {
            return;
        }
        if self.tm.is_master_updated(master, self.continuous) {
            self.tm.update_trace_full(master);
            self.tm.trace_dirty = true;
            self.finished = false;
            self.first_finish_candidate = if self.incremental { self.tm.n_points.wrapping_sub(1) } else { 0 };
        } else if self.finished {
            let old_size = self.tm.n_points;
            if self.tm.update_trace_tail(master) {
                self.add_incremental_edges(dijkstra, old_size);
            }
        } else if force {
            if self.incremental && self.continuous {
                if self.tm.update_trace_tail(master) {
                    self.tm.trace_dirty = true;
                    self.first_finish_candidate = if self.incremental { self.tm.n_points.wrapping_sub(1) } else { 0 };
                }
            } else {
                self.tm.update_trace_full(master);
                self.tm.trace_dirty = true;
                self.finished = false;
                self.first_finish_candidate = if self.incremental { self.tm.n_points.wrapping_sub(1) } else { 0 };
            }
        }
    }

    /// ContestDijkstra::CalculateResult(const ContestTraceVector &)
    fn calculate_result_for(&self, solution: &ContestTraceVector) -> ContestResult {
        assert!(self.num_stages <= MAX_STAGES);
        if self.kind == DijkstraKind::OlcSisat {
            return self.sisat_result(solution);
        }
        self.calculate_result_base(solution)
    }

    #[allow(clippy::field_reassign_with_default)] // Ablauf wie C++
    #[allow(clippy::needless_range_loop)] // bitgleich zu C++: Indexschleife wie Original
    fn calculate_result_base(&self, solution: &ContestTraceVector) -> ContestResult {
        let ns = self.num_stages as usize;
        let mut result = ContestResult::default();
        result.time = solution[ns - 1].delta_time(&solution[0]) as f64;
        result.distance = 0.0;
        result.score = 0.0;
        let mut previous = solution[0].location;
        for i in 1..ns {
            let current = solution[i].location;
            result.distance += current.distance(&previous);
            result.score += (self.get_stage_weight((i - 1) as u32) as f64) * current.distance(&previous);
            previous = current;
        }
        const FIFTH: f64 = 0.0002;
        result.score *= FIFTH;
        result.score = self.abstract_contest.apply_handicap(result.score);
        result
    }

    /// OLCSISAT::CalculateResult
    #[allow(clippy::needless_range_loop)] // bitgleich zu C++: Indexschleife wie Original
    fn sisat_result(&self, solution: &ContestTraceVector) -> ContestResult {
        let ns = self.num_stages as usize;
        let mut spv = SearchPointVector::new();
        for i in 0..ns {
            spv.points.push(SearchPoint::new(solution[i].location));
        }
        spv.prune_interior();

        let mut g = 0.0;
        if spv.points.len() > 1 {
            let n = spv.points.len();
            for i in 0..n - 1 {
                g += spv.points[i].location.distance(&spv.points[i + 1].location);
            }
            g += spv.points[n - 1].location.distance(&spv.points[0].location);
        }
        let r = solution[0].distance_to(&solution[ns - 1].location);
        let v = g - r;
        let mut result = self.calculate_result_base(solution);
        result.score = self.abstract_contest.apply_handicap((v + result.distance) / 2000.0);
        result
    }

    /// virtuelles CalculateResult()
    fn calculate_result(&self) -> ContestResult {
        let mut result = self.calculate_result_for(&self.solution);
        match self.kind {
            DijkstraKind::OlcSprint => {
                result.score = self.abstract_contest.apply_shifted_handicap(result.distance / 2500.0);
            }
            DijkstraKind::NetCoupe => {
                result.score = self.abstract_contest.apply_handicap(result.distance * 0.0008);
            }
            DijkstraKind::Charron { .. } => {
                let score_factor = 4.0 / 1000.0;
                result.score = self.abstract_contest.apply_handicap(result.distance * score_factor);
            }
            DijkstraKind::XContestFree { is_dhv } => {
                let score_factor = if is_dhv { 0.0015 } else { 0.0010 };
                result.score = self.abstract_contest.apply_handicap(result.distance * score_factor);
            }
            _ => {}
        }
        result
    }

    /// ContestDijkstra::SaveSolution (NavDijkstra::solution wird übergeben)
    #[allow(clippy::needless_range_loop)] // bitgleich zu C++: Indexschleife wie Original
    fn save_solution(&mut self, nav_solution: &[u32; MAX_STAGES as usize]) -> bool {
        let ns = self.num_stages as usize;
        self.solution.clear();
        self.solution.resize(ns, ContestTracePoint::new());
        for i in 0..ns {
            self.solution[i] = if nav_solution[i] == PREDICTED_INDEX {
                if self.tm.predicted.is_defined() {
                    ContestTracePoint::from(&self.tm.predicted)
                } else {
                    ContestTracePoint::from(self.tm.get_point(self.tm.n_points - 1))
                }
            } else {
                ContestTracePoint::from(self.tm.get_point(nav_solution[i]))
            };
        }
        let result = self.calculate_result();
        let path = self.solution.clone();
        self.abstract_contest.save_solution(result, &path)
    }
}

impl NavDijkstraHooks for DijkstraCore {
    fn add_edges(&mut self, node: ScanTaskPoint, dijkstra: &mut Dijkstra<ScanTaskPoint, u32>) {
        self.add_edges_virtual(dijkstra, node);
    }
}

pub struct ContestDijkstra {
    pub nav: NavDijkstra<DijkstraCore>,
}

impl ContestDijkstra {
    pub fn new(kind: DijkstraKind, continuous: bool, n_legs: u32, finish_alt_diff: u32, min_distance: f64) -> Self {
        let num_stages = n_legs + 1;
        assert!(num_stages <= MAX_STAGES);
        assert!(min_distance >= 0.0);
        let mut stage_weights = [0u32; MAX_STAGES as usize];
        for w in stage_weights.iter_mut().take((num_stages - 1) as usize) {
            *w = 5;
        }
        let core = DijkstraCore {
            abstract_contest: AbstractContest::new(finish_alt_diff),
            tm: TraceManager::new(),
            kind,
            num_stages,
            continuous,
            incremental: false,
            finished: false,
            solution: Vec::new(),
            min_distance,
            first_finish_candidate: 0,
            stage_weights,
        };
        Self { nav: NavDijkstra::new(num_stages, core) }
    }

    /// OLCSprint(trace)
    pub fn olc_sprint() -> Self {
        Self::new(DijkstraKind::OlcSprint, false, 4, 0, 0.0)
    }
    /// OLCClassic
    pub fn olc_classic() -> Self {
        Self::new(DijkstraKind::Plain, true, 6, 1000, 0.0)
    }
    /// OLCSISAT
    pub fn olc_sisat() -> Self {
        Self::new(DijkstraKind::OlcSisat, true, 6, 1000, 0.0)
    }
    /// DMStQuad
    pub fn dmst_quad() -> Self {
        Self::new(DijkstraKind::Plain, true, 4, 1000, 0.0)
    }
    /// NetCoupe
    pub fn net_coupe() -> Self {
        Self::new(DijkstraKind::NetCoupe, true, 4, 1000, 0.0)
    }
    /// Charron(trace, plus_200km)
    pub fn charron(plus_200km: bool) -> Self {
        Self::new(DijkstraKind::Charron { plus_200km }, true, if plus_200km { 6 } else { 5 }, 1000, 20_000.0)
    }
    /// XContestFree(trace, is_dhv)
    pub fn xcontest_free(is_dhv: bool) -> Self {
        Self::new(DijkstraKind::XContestFree { is_dhv }, true, 4, 1000, 0.0)
    }
    /// WeglideDistance
    pub fn weglide_distance() -> Self {
        Self::new(DijkstraKind::Plain, true, 6, 1000, 0.0)
    }
    /// WeglideOR
    pub fn weglide_or() -> Self {
        Self::new(DijkstraKind::Plain, true, 2, 1000, 0.0)
    }

    pub fn set_incremental(&mut self, incremental: bool) {
        self.nav.hooks.incremental = incremental;
    }

    pub fn set_handicap(&mut self, handicap: u32) {
        self.nav.hooks.abstract_contest.set_handicap(handicap);
    }

    pub fn get_best_result(&self) -> &ContestResult {
        self.nav.hooks.abstract_contest.get_best_result()
    }

    pub fn get_best_solution(&self) -> &ContestTraceVector {
        self.nav.hooks.abstract_contest.get_best_solution()
    }

    /// ContestDijkstra::GetCurrentPath
    pub fn get_current_path(&self) -> &ContestTraceVector {
        &self.nav.hooks.solution
    }

    /// ContestDijkstra::CalculateResult (virtuell, mit Überschreibung der Unterklasse)
    pub fn calculate_result(&self) -> ContestResult {
        self.nav.hooks.calculate_result()
    }

    pub fn num_stages(&self) -> u32 {
        self.nav.num_stages
    }

    pub fn get_trace_manager(&self) -> &TraceManager {
        &self.nav.hooks.tm
    }

    /// TraceManager::SetPredicted mit dem virtuellen Reset()
    pub fn set_predicted(&mut self, master: &Trace, predicted: &TracePoint) -> bool {
        match self.nav.hooks.tm.set_predicted_begin(master, predicted) {
            PredictedStep::Done => false,
            PredictedStep::NeedReset(n) => {
                self.reset();
                self.nav.hooks.tm.finish_predicted(n);
                true
            }
            PredictedStep::Plain(n) => {
                self.nav.hooks.tm.finish_predicted(n);
                false
            }
        }
    }

    /// ContestDijkstra::Reset
    pub fn reset(&mut self) {
        self.nav.dijkstra.clear();
        self.nav.hooks.tm.clear_trace();
        self.nav.hooks.finished = false;
        self.nav.hooks.abstract_contest.reset();
    }

    /// ContestDijkstra::Solve (mit Charron::Solve als Überschreibung)
    #[allow(clippy::needless_range_loop)] // bitgleich zu C++: Indexschleife wie Original
    pub fn solve(&mut self, master: &Trace, exhaustive: bool) -> SolverResult {
        let result = self.solve_base(master, exhaustive);
        if let DijkstraKind::Charron { plus_200km } = self.nav.hooks.kind {
            if result != SolverResult::VALID {
                return result;
            }
            let solution = self.nav.hooks.abstract_contest.get_best_solution();
            let mut distance = 0.0;
            let mut previous = solution[0].location;
            for i in 1..self.nav.num_stages as usize {
                let current = solution[i].location;
                distance += current.distance(&previous);
                previous = current;
            }
            if plus_200km && distance < 200_000.0 {
                self.nav.hooks.abstract_contest.reset();
                return SolverResult::FAILED;
            }
            return result;
        }
        result
    }

    fn solve_base(&mut self, master: &Trace, exhaustive: bool) -> SolverResult {
        let num_stages = self.nav.num_stages;
        assert!(num_stages <= MAX_STAGES);

        if master.size() < num_stages {
            self.nav.hooks.tm.clear_trace();
            self.nav.hooks.finished = false;
            return SolverResult::FAILED;
        }

        if self.nav.hooks.finished || self.nav.dijkstra.is_empty() {
            self.update_trace(master, exhaustive);
            if self.nav.hooks.tm.n_points < num_stages {
                return SolverResult::FAILED;
            }
            if !self.nav.hooks.tm.trace_dirty && !self.nav.hooks.finished {
                return SolverResult::FAILED;
            }
        } else if exhaustive || self.nav.hooks.tm.n_points < num_stages || self.nav.hooks.tm.check_master_serial(master) {
            self.update_trace(master, exhaustive);
            if self.nav.hooks.tm.n_points < num_stages {
                return SolverResult::FAILED;
            }
        }

        assert!(self.nav.hooks.tm.n_points >= num_stages);

        if self.nav.hooks.tm.trace_dirty {
            self.nav.hooks.tm.trace_dirty = false;
            self.nav.hooks.finished = false;
            self.nav.dijkstra.clear();
            self.nav.dijkstra.reserve(CONTEST_QUEUE_SIZE);
            // StartSearch(): bei den hier nachgebildeten Klassen leer
            let nav = &mut self.nav;
            nav.hooks.add_start_edges(&mut nav.dijkstra);
            if nav.dijkstra.is_empty() {
                return SolverResult::FAILED;
            }
        }

        let mut result = self.nav.distance_general(if exhaustive { u32::MAX } else { 25 });
        if result != SolverResult::INCOMPLETE {
            if self.nav.hooks.incremental && self.nav.hooks.continuous {
                self.nav.hooks.finished = true;
            } else {
                self.nav.dijkstra.clear();
            }
            if result == SolverResult::VALID {
                let nav_solution = self.nav.solution;
                if !self.nav.hooks.save_solution(&nav_solution) {
                    result = SolverResult::FAILED;
                }
            }
        }
        result
    }

    /// Anzahl der Spurpunkte des Solvers (Differenztreiber)
    pub fn n_points(&self) -> u32 {
        self.nav.hooks.tm.n_points
    }

    /// UpdateTrace direkt (Differenztreiber: OLCSprint mit weniger als 2 Master-Punkten)
    pub fn update_trace(&mut self, master: &Trace, force: bool) {
        let nav = &mut self.nav;
        nav.hooks.update_trace(master, &mut nav.dijkstra, force);
    }
}

/// Iterationsreihenfolge der von `const EdgeMap edges = dijkstra.GetEdgeMap()` kopierten
/// libc++-`std::unordered_map` (4093 Buckets, Hash = key(), kein Rehash), samt Wert-Snapshot.
/// Quelle: Einfügereihenfolge der Original-Tabelle; die Kopie fügt in deren Iterationsreihenfolge ein.
pub fn edges_cpp_order(dijkstra: &Dijkstra<ScanTaskPoint, u32>) -> Vec<(ScanTaskPoint, u32)> {
    let log = dijkstra.insertion_log();
    let source = libcxx_iteration_order(log);
    let copy = libcxx_iteration_order(&source);
    let map = dijkstra.get_edge_map();
    copy.into_iter().map(|n| (n, map[&n].value)).collect()
}

const BUCKET_COUNT: u32 = 4093;

/// Iterationsreihenfolge einer libc++-`unordered_map` mit 4093 Buckets nach Einfügen der Schlüssel
/// in der gegebenen Reihenfolge (alle Schlüssel verschieden).
pub fn libcxx_iteration_order(insertions: &[ScanTaskPoint]) -> Vec<ScanTaskPoint> {
    // Knoten 0 ist der Listenanker (before_begin); Knoten i+1 gehört zu insertions[i]
    let n = insertions.len();
    let mut next: Vec<Option<usize>> = vec![None; n + 1];
    let mut bucket: Vec<Option<usize>> = vec![None; BUCKET_COUNT as usize];
    let bucket_of = |idx: usize| -> usize { (insertions[idx - 1].key() % BUCKET_COUNT) as usize };
    for i in 1..=n {
        let b = bucket_of(i);
        match bucket[b] {
            None => {
                next[i] = next[0];
                next[0] = Some(i);
                bucket[b] = Some(0);
                if let Some(nx) = next[i] {
                    bucket[bucket_of(nx)] = Some(i);
                }
            }
            Some(pred) => {
                next[i] = next[pred];
                next[pred] = Some(i);
            }
        }
    }
    let mut out = Vec::with_capacity(n);
    let mut cur = next[0];
    while let Some(i) = cur {
        out.push(insertions[i - 1]);
        cur = next[i];
    }
    out
}
