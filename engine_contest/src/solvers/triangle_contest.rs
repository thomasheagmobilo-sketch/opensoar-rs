// SPDX-License-Identifier: GPL-2.0-or-later
// Übersetzt aus OpenSoar/XCSoar (Copyright The XCSoar Project)

//! Solvers/TriangleContest.{hpp,cpp} samt den abgeleiteten OLCFAI, WeglideFAI und
//! XContestTriangle (Überschreibung von CalculateResult/Solve über `TriangleKind`).
//!
//! `std::multimap<unsigned, CandidateSet>` ist als `BTreeMap<u32, VecDeque<_>>` nachgebildet:
//! `emplace` hängt ans Ende der Gleichstandsgruppe, `--end()` ist die Rückseite des letzten
//! Schlüssels, `upper_bound` liefert die Vorderseite des ersten größeren Schlüssels.

use super::abstract_contest::AbstractContest;
use super::olc_triangle_rules::{OLCTriangleRules, OLCTriangleValidator};
use super::trace_manager::{PredictedStep, TraceManager};
use crate::contest_result::ContestResult;
use crate::contest_trace::{ContestTracePoint, ContestTraceVector};
use engine_glide::SolverResult;
use engine_trace_wp::trace::{Trace, TracePoint};
use engine_trace_wp::util::quad_tree::{Point, PositionType, QuadAccessor, QuadTree};
use geo_core::flat::FlatBoundingBox;
use std::collections::{BTreeMap, VecDeque};
use std::ops::Bound::{Excluded, Unbounded};

const MAX_DISTANCE: f64 = 1000.0;

/// Welche abgeleitete C++-Klasse nachgebildet wird
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TriangleKind {
    /// TriangleContest selbst
    Base,
    OlcFai,
    WeglideFai,
    XContest { is_dhv: bool },
}

pub type ClosingPair = (u32, u32);

/// TriangleContest::ClosingPairs
#[derive(Clone, Debug, Default)]
pub struct ClosingPairs {
    pub closing_pairs: BTreeMap<u32, u32>,
}

impl ClosingPairs {
    pub fn insert(&mut self, p: ClosingPair) -> bool {
        let found = self.find_range(p);
        if found.0 == 0 && found.1 == 0 {
            // std::map::insert ersetzt nichts, danach wird `second` gesetzt: Ergebnis gleich
            self.closing_pairs.insert(p.0, p.1);
            self.remove_range_after(p.0, p.1);
            true
        } else {
            false
        }
    }

    pub fn find_range(&self, p: ClosingPair) -> ClosingPair {
        for (&first, &second) in self.closing_pairs.iter() {
            if first > p.0 {
                break;
            }
            if second >= p.1 {
                return (first, second);
            }
        }
        (0, 0)
    }

    /// RemoveRange(std::next(it), last)
    fn remove_range_after(&mut self, key: u32, last: u32) {
        let remove: Vec<u32> = self
            .closing_pairs
            .range((Excluded(key), Unbounded))
            .filter(|entry| *entry.1 < last)
            .map(|(&k, _)| k)
            .collect();
        for k in remove {
            self.closing_pairs.remove(&k);
        }
    }

    pub fn clear(&mut self) {
        self.closing_pairs.clear();
    }
}

#[derive(Clone, Copy, Debug, Default)]
struct Candidate {
    tp1: u32,
    tp2: u32,
    tp3: u32,
    distance: u32,
}

impl Candidate {
    fn sort(&mut self) {
        if self.tp1 > self.tp2 {
            std::mem::swap(&mut self.tp1, &mut self.tp2);
        }
        if self.tp2 > self.tp3 {
            std::mem::swap(&mut self.tp2, &mut self.tp3);
        }
        if self.tp1 > self.tp2 {
            std::mem::swap(&mut self.tp1, &mut self.tp2);
        }
    }
}

#[derive(Clone, Copy, Debug)]
struct TurnPointRange {
    index_min: u32,
    index_max: u32,
    bounding_box: FlatBoundingBox,
}

impl TurnPointRange {
    fn new(tm: &TraceManager, min: u32, max: u32) -> Self {
        let mut bounding_box = FlatBoundingBox::from_center(tm.get_point(min).flat_location, 0);
        for i in (min + 1)..max {
            bounding_box.expand(tm.get_point(i).flat_location);
        }
        Self { index_min: min, index_max: max, bounding_box }
    }

    fn get_diagnoal(&self) -> u32 {
        self.bounding_box.get_width().wrapping_add(self.bounding_box.get_height())
    }

    fn get_size(&self) -> u32 {
        self.index_max.wrapping_sub(self.index_min)
    }

    fn get_min_distance(&self, tp: &TurnPointRange) -> u32 {
        self.bounding_box.distance(&tp.bounding_box)
    }

    fn get_max_distance(&self, tp: &TurnPointRange) -> u32 {
        let a = &self.bounding_box;
        let b = &tp.bounding_box;
        let d_lon = std::cmp::max(
            a.get_right().wrapping_sub(b.get_left()),
            b.get_right().wrapping_sub(a.get_left()),
        ) as u32;
        let d_lat = std::cmp::max(
            a.get_top().wrapping_sub(b.get_bottom()),
            b.get_top().wrapping_sub(a.get_bottom()),
        ) as u32;
        (d_lon as f64).hypot(d_lat as f64) as u32
    }
}

#[derive(Clone, Copy, Debug)]
struct CandidateSet {
    tp1: TurnPointRange,
    tp2: TurnPointRange,
    tp3: TurnPointRange,
    df_min: u32,
    df_max: u32,
    shortest_max: u32,
    longest_min: u32,
    longest_max: u32,
}

impl CandidateSet {
    fn new(tp1: TurnPointRange, tp2: TurnPointRange, tp3: TurnPointRange) -> Self {
        let df_12_min = tp1.get_min_distance(&tp2);
        let df_23_min = tp2.get_min_distance(&tp3);
        let df_31_min = tp3.get_min_distance(&tp1);
        let df_12_max = tp1.get_max_distance(&tp2);
        let df_23_max = tp2.get_max_distance(&tp3);
        let df_31_max = tp3.get_max_distance(&tp1);

        let shortest_max = df_12_max.min(df_23_max).min(df_31_max);
        let longest_max = df_12_max.max(df_23_max).max(df_31_max);
        let longest_min = df_12_min.max(df_23_min).max(df_31_min);
        let df_min = df_12_min
            .wrapping_add(df_23_min)
            .wrapping_add(df_31_min)
            .max(longest_min.wrapping_mul(2));
        let df_max = df_12_max
            .wrapping_add(df_23_max)
            .wrapping_add(df_31_max)
            .min(shortest_max.wrapping_mul(4));
        Self { tp1, tp2, tp3, df_min, df_max, shortest_max, longest_min, longest_max }
    }

    fn from_range(tm: &TraceManager, first: u32, last: u32) -> Self {
        let tp = TurnPointRange::new(tm, first, last);
        Self::new(tp, tp, tp)
    }

    fn is_feasible(&self, validator: &OLCTriangleValidator) -> bool {
        validator.is_feasible(self.df_min, self.df_max, self.shortest_max, self.longest_min)
    }

    fn is_integral(&self, tm: &TraceManager, validator: &OLCTriangleValidator) -> bool {
        if !(self.tp1.get_size() == 1 && self.tp2.get_size() == 1 && self.tp3.get_size() == 1) {
            return false;
        }
        validator.is_integral(
            &self.tp1,
            &self.tp2,
            &self.tp3,
            self.shortest_max,
            self.longest_max,
            |a: &TurnPointRange, b: &TurnPointRange| a.get_max_distance(b),
            |tp: &TurnPointRange| tm.get_point(tp.index_min).get_location(),
        )
    }
}

/// std::multimap<unsigned, CandidateSet>
#[derive(Clone, Debug, Default)]
struct CandidateMap {
    map: BTreeMap<u32, VecDeque<CandidateSet>>,
    len: usize,
}

impl CandidateMap {
    fn clear(&mut self) {
        self.map.clear();
        self.len = 0;
    }

    fn size(&self) -> usize {
        self.len
    }

    fn is_empty(&self) -> bool {
        self.len == 0
    }

    fn emplace(&mut self, key: u32, value: CandidateSet) {
        self.map.entry(key).or_default().push_back(value);
        self.len += 1;
    }

    /// erase(begin(), lower_bound(key))
    fn erase_below(&mut self, key: u32) {
        let keep = self.map.split_off(&key);
        let removed: usize = self.map.values().map(|d| d.len()).sum();
        self.len -= removed;
        self.map = keep;
    }

    fn last_key(&self) -> u32 {
        *self.map.keys().next_back().expect("nicht leer")
    }

    /// --end(): (Schlüssel, Index) des letzten Elements
    fn last_element(&self) -> (u32, usize) {
        let (&k, d) = self.map.iter().next_back().expect("nicht leer");
        (k, d.len() - 1)
    }

    /// upper_bound(key) als (Schlüssel, 0); None entspricht end()
    fn upper_bound(&self, key: u32) -> Option<(u32, usize)> {
        self.map.range((Excluded(key), Unbounded)).next().map(|(&k, _)| (k, 0))
    }

    fn get(&self, key: u32, idx: usize) -> CandidateSet {
        self.map[&key][idx]
    }

    fn erase_at(&mut self, key: u32, idx: usize) {
        let d = self.map.get_mut(&key).expect("Schlüssel vorhanden");
        d.remove(idx);
        self.len -= 1;
        if d.is_empty() {
            self.map.remove(&key);
        }
    }
}

#[derive(Clone, Copy, Debug)]
struct TracePointNode {
    point: TracePoint,
    index: u32,
}

struct TracePointNodeAccessor;

impl QuadAccessor<TracePointNode> for TracePointNodeAccessor {
    fn get_x(node: &TracePointNode) -> PositionType {
        node.point.flat_location.x
    }

    fn get_y(node: &TracePointNode) -> PositionType {
        node.point.flat_location.y
    }
}

#[derive(Clone, Debug)]
pub struct TriangleContest {
    pub abstract_contest: AbstractContest,
    pub tm: TraceManager,
    pub kind: TriangleKind,
    solution: ContestTraceVector,
    pub best_d: u32,
    predict: bool,
    incremental: bool,
    is_closed: bool,
    is_complete: bool,
    running: bool,
    tick_iterations: u32,
    max_iterations: u32,
    max_tree_size: u32,
    closing_pairs: ClosingPairs,
    branch_and_bound: CandidateMap,
}

fn calc_leg_distance(solution: &ContestTraceVector, index: usize) -> f64 {
    let p_start = &solution[index + 1].location;
    let p_dest = &solution[if index < 2 { index + 2 } else { 1 }].location;
    p_start.distance(p_dest)
}

fn is_in_range(
    a: &TracePoint,
    b: &TracePoint,
    half_max_range_sq: u32,
    max_distance: f64,
) -> bool {
    a.flat_location.distance_squared(&b.flat_location) <= half_max_range_sq
        || a.location.distance_s(&b.location) <= max_distance
}

impl TriangleContest {
    /// TriangleContest(trace, predict, finish_alt_diff) samt anschließendem Reset()
    /// (die App ruft Reset im Konstruktor des ContestManager; der Treiber ebenso).
    pub fn new(kind: TriangleKind, predict: bool) -> Self {
        let mut s = Self {
            abstract_contest: AbstractContest::new(1000),
            tm: TraceManager::new(),
            kind,
            solution: Vec::new(),
            best_d: 0,
            predict,
            incremental: false,
            is_closed: false,
            is_complete: false,
            running: false,
            tick_iterations: 1000,
            max_iterations: 1_000_000,
            max_tree_size: 500_000,
            closing_pairs: ClosingPairs::default(),
            branch_and_bound: CandidateMap::default(),
        };
        s.reset();
        s
    }

    pub fn olc_fai(predict: bool) -> Self {
        Self::new(TriangleKind::OlcFai, predict)
    }

    pub fn weglide_fai(predict: bool) -> Self {
        Self::new(TriangleKind::WeglideFai, predict)
    }

    pub fn xcontest_triangle(predict: bool, is_dhv: bool) -> Self {
        Self::new(TriangleKind::XContest { is_dhv }, predict)
    }

    pub fn set_incremental(&mut self, incremental: bool) {
        self.incremental = incremental;
    }

    /// Nur für den Prüftreiber: läuft der Branch-and-Bound über mehrere Ticks
    pub fn is_running(&self) -> bool {
        self.running
    }

    pub fn set_max_iterations(&mut self, max_iterations: u32) {
        self.max_iterations = max_iterations;
    }

    pub fn set_max_tree_size(&mut self, max_tree_size: u32) {
        self.max_tree_size = max_tree_size;
    }

    pub fn set_handicap(&mut self, handicap: u32) {
        self.abstract_contest.set_handicap(handicap);
    }

    pub fn get_best_result(&self) -> &ContestResult {
        self.abstract_contest.get_best_result()
    }

    pub fn get_best_solution(&self) -> &ContestTraceVector {
        self.abstract_contest.get_best_solution()
    }

    pub fn get_trace_manager(&self) -> &TraceManager {
        &self.tm
    }

    /// Treiberhilfe (cova): Länge der Lösung, GetCurrentPath() verlangt genau 5
    pub fn solution_size(&self) -> usize {
        self.solution.len()
    }

    pub fn get_current_path(&self) -> &ContestTraceVector {
        assert!(self.solution.len() == 5);
        &self.solution
    }

    /// TraceManager::SetPredicted mit dem virtuellen Reset()
    pub fn set_predicted(&mut self, master: &Trace, predicted: &TracePoint) -> bool {
        match self.tm.set_predicted_begin(master, predicted) {
            PredictedStep::Done => false,
            PredictedStep::NeedReset(n) => {
                self.reset();
                self.tm.finish_predicted(n);
                true
            }
            PredictedStep::Plain(n) => {
                self.tm.finish_predicted(n);
                false
            }
        }
    }

    pub fn reset(&mut self) {
        self.is_complete = false;
        self.is_closed = false;
        self.best_d = 0;
        self.tick_iterations = 1000;
        self.closing_pairs.clear();
        self.tm.clear_trace();
        self.reset_branch_and_bound();
        self.abstract_contest.reset();
    }

    fn reset_branch_and_bound(&mut self) {
        self.running = false;
        self.branch_and_bound.clear();
    }

    fn update_trace(&mut self, master: &Trace, force: bool) {
        if self.tm.is_master_appended(master) {
            return; // unmodified
        }
        if force || self.tm.is_master_updated(master, false) {
            self.tm.update_trace_full(master);
            self.is_complete = false;
            self.best_d = 0;
            self.closing_pairs.clear();
            self.is_closed = self.find_closing_pairs(master, 0);
        } else if self.is_complete && self.incremental {
            let old_size = self.tm.n_points;
            if self.tm.update_trace_tail(master) {
                self.is_complete = false;
                self.is_closed = self.find_closing_pairs(master, old_size);
            }
        }
        self.tick_iterations = self.tm.n_points.wrapping_mul(self.tm.n_points) / 8;
    }

    pub fn solve(&mut self, master: &Trace, exhaustive: bool) -> SolverResult {
        let result = self.solve_base(master, exhaustive);
        if let TriangleKind::XContest { .. } = self.kind
            && result != SolverResult::FAILED {
                self.best_d = 0; // reset heuristic
            }
        result
    }

    fn solve_base(&mut self, master: &Trace, exhaustive: bool) -> SolverResult {
        if master.size() < 3 {
            self.tm.clear_trace();
            self.is_complete = false;
            return SolverResult::FAILED;
        }

        if !self.running {
            self.update_trace(master, exhaustive);
        }

        if !self.is_complete || self.running {
            if self.tm.n_points < 3 {
                self.reset_branch_and_bound();
                return SolverResult::FAILED;
            }

            if self.is_closed {
                self.solve_triangle(master, exhaustive);
            }

            if !self.save_solution() {
                return SolverResult::FAILED;
            }
            SolverResult::VALID
        } else {
            SolverResult::FAILED
        }
    }

    /// AbstractContest::SaveSolution mit den virtuellen CalculateResult()/GetCurrentPath()
    #[allow(clippy::neg_cmp_op_on_partial_ord)] // bitgleich zu C++: NaN-Verhalten
    fn save_solution(&mut self) -> bool {
        let result = self.calculate_result();
        if !(result.score > self.abstract_contest.get_best_result().score) {
            return false;
        }
        let path = self.get_current_path().clone();
        self.abstract_contest.save_solution(result, &path)
    }

    pub fn calculate_result(&self) -> ContestResult {
        let mut result = self.calculate_result_base();
        match self.kind {
            TriangleKind::Base => {}
            TriangleKind::OlcFai => {
                // 0.3 points per km
                result.score = self.abstract_contest.apply_handicap(result.distance * 0.0003);
            }
            TriangleKind::WeglideFai => {
                // 1 point per km
                result.score = self.abstract_contest.apply_handicap(result.distance * 0.001);
            }
            TriangleKind::XContest { is_dhv } => {
                if result.distance > 0.0 {
                    // approximation for now: gap is distance from start to finish
                    let d_gap = self
                        .tm
                        .get_point(0)
                        .get_location()
                        .distance(&self.tm.get_point(self.tm.n_points.wrapping_sub(1)).get_location());
                    // award no points if gap is >20% of triangle
                    if d_gap > 0.2 * result.distance {
                        result.distance = 0.0;
                    } else {
                        result.distance -= d_gap;
                    }
                } else {
                    result.distance = 0.0;
                }
                let is_fai = true;
                let score_factor = if is_dhv {
                    if is_fai { 0.002 } else { 0.00175 }
                } else if is_fai {
                    0.0014
                } else {
                    0.0012
                };
                result.score = self.abstract_contest.apply_handicap(result.distance * score_factor);
            }
        }
        result
    }

    fn calculate_result_base(&self) -> ContestResult {
        let mut result = ContestResult::default();
        let done = self.is_complete && self.is_closed;
        result.time = if done {
            self.solution[4].delta_time(&self.solution[0]) as f64
        } else {
            0.0
        };
        result.distance = if done {
            calc_leg_distance(&self.solution, 0)
                + calc_leg_distance(&self.solution, 1)
                + calc_leg_distance(&self.solution, 2)
        } else {
            0.0
        };
        result.score = self.abstract_contest.apply_handicap(result.distance * 0.001);
        result
    }

    fn solve_triangle(&mut self, master: &Trace, exhaustive: bool) {
        let mut best_triangle = Candidate { distance: self.best_d, ..Candidate::default() };
        let mut best_closing_pair: ClosingPair = (0, 0);

        if exhaustive || !self.predict {
            let mut relaxed_pairs = ClosingPairs::default();
            let relax = (self.tm.n_points as f64 * 0.03) as u32;
            let pairs: Vec<ClosingPair> = self.closing_pairs.closing_pairs.iter().map(|(&a, &b)| (a, b)).collect();
            for (idx, closing_pair) in pairs.iter().enumerate() {
                let already_relaxed = relaxed_pairs.find_range(*closing_pair);
                if already_relaxed.0 != 0 || already_relaxed.1 != 0 {
                    continue;
                }
                let relax_first = closing_pair.0;
                let mut relax_last = closing_pair.1;
                let max_first = closing_pair.0.wrapping_add(relax);
                let max_last = closing_pair.1.wrapping_add(relax);
                for relaxed in pairs.iter().skip(idx + 1) {
                    if !(relaxed.0 <= max_first && relaxed.1 <= max_last) {
                        break;
                    }
                    relax_last = relax_last.max(relaxed.1);
                }
                relaxed_pairs.insert((relax_first, relax_last));
            }

            let mut close_look = ClosingPairs::default();
            let relaxed_list: Vec<ClosingPair> =
                relaxed_pairs.closing_pairs.iter().map(|(&a, &b)| (a, b)).collect();
            for relaxed_pair in relaxed_list {
                let triangle = self.run_branch_and_bound(
                    master,
                    relaxed_pair.0,
                    relaxed_pair.1,
                    best_triangle.distance,
                    exhaustive,
                );
                if triangle.distance > best_triangle.distance {
                    let unrelaxed = self.closing_pairs.find_range((triangle.tp1, triangle.tp2));
                    if unrelaxed.0 != 0 || unrelaxed.1 != 0 {
                        best_closing_pair = unrelaxed;
                        best_triangle = triangle;
                    } else {
                        let all: Vec<ClosingPair> =
                            self.closing_pairs.closing_pairs.iter().map(|(&a, &b)| (a, b)).collect();
                        for closing_pair in all {
                            if closing_pair.0 >= relaxed_pair.0 && closing_pair.1 <= relaxed_pair.1 {
                                close_look.insert(closing_pair);
                            }
                        }
                    }
                }
            }

            let look: Vec<ClosingPair> = close_look.closing_pairs.iter().map(|(&a, &b)| (a, b)).collect();
            for close_look_pair in look {
                let triangle = self.run_branch_and_bound(
                    master,
                    close_look_pair.0,
                    close_look_pair.1,
                    best_triangle.distance,
                    exhaustive,
                );
                if triangle.distance > best_triangle.distance {
                    best_closing_pair = close_look_pair;
                    best_triangle = triangle;
                }
            }
        } else {
            let last = self.tm.n_points.wrapping_sub(1);
            let triangle = self.run_branch_and_bound(master, 0, last, best_triangle.distance, false);
            if triangle.distance > best_triangle.distance {
                best_closing_pair = (0, last);
                best_triangle = triangle;
            }
        }

        if best_triangle.distance > 0 {
            self.solution.resize(5, ContestTracePoint::new());
            self.solution[0] = ContestTracePoint::from(self.tm.get_point(best_closing_pair.0));
            self.solution[1] = ContestTracePoint::from(self.tm.get_point(best_triangle.tp1));
            self.solution[2] = ContestTracePoint::from(self.tm.get_point(best_triangle.tp2));
            self.solution[3] = ContestTracePoint::from(self.tm.get_point(best_triangle.tp3));
            self.solution[4] = ContestTracePoint::from(self.tm.get_point(best_closing_pair.1));
            self.best_d = best_triangle.distance;
            self.is_complete = true;
        }
    }

    fn check_add_candidate(&mut self, worst_d: u32, validator: &OLCTriangleValidator, c: CandidateSet) {
        if c.df_max >= worst_d && c.is_feasible(validator) {
            self.branch_and_bound.emplace(c.df_max, c);
        }
    }

    #[allow(clippy::manual_is_multiple_of)] // bitgleich zu C++: Ganzzahlausdruck wie Original
    fn run_branch_and_bound(
        &mut self,
        master: &Trace,
        from: u32,
        to: u32,
        worst_d_in: u32,
        exhaustive: bool,
    ) -> Candidate {
        let mut worst_d = worst_d_in;
        let fastskiprange = self
            .tm
            .get_point(to)
            .delta_time(self.tm.get_point(from))
            .wrapping_mul(100);
        let fastskiprange_flat =
            master.project_range(&self.tm.get_point(from).get_location(), fastskiprange as f64);
        if fastskiprange_flat < worst_d {
            return Candidate::default();
        }

        let mut integral_feasible = false;
        let mut result = Candidate::default();
        let mut iterations: u32 = 0;

        let validator = OLCTriangleRules::make_validator(
            &master.get_projection().projection,
            &self.tm.get_point(from).get_location(),
        );

        if !self.running {
            self.running = true;
            let root = CandidateSet::from_range(&self.tm, from, to.wrapping_add(1));
            self.check_add_candidate(worst_d, &validator, root);
        }

        if !exhaustive && self.predict {
            self.max_iterations = self.tick_iterations;
        }

        while !self.branch_and_bound.is_empty() {
            iterations = iterations.wrapping_add(1);
            if iterations > self.max_iterations
                || self.branch_and_bound.size() > self.max_tree_size as usize
            {
                break;
            }

            self.branch_and_bound.erase_below(worst_d);
            if self.branch_and_bound.is_empty() {
                break;
            }

            let (nkey, nidx) = if self.branch_and_bound.size() as u64
                > self.tm.n_points.wrapping_mul(4) as u64
                && iterations % 16 != 0
            {
                let half = self.branch_and_bound.last_key() / 2;
                match self.branch_and_bound.upper_bound(half) {
                    Some(n) => n,
                    None => self.branch_and_bound.last_element(),
                }
            } else {
                self.branch_and_bound.last_element()
            };
            let node = self.branch_and_bound.get(nkey, nidx);

            if node.df_min >= worst_d && node.is_integral(&self.tm, &validator) {
                worst_d = node.df_min;
                result.tp1 = node.tp1.index_min;
                result.tp2 = node.tp2.index_min;
                result.tp3 = node.tp3.index_min;
                result.distance = nkey;
                integral_feasible = true;
            } else {
                let tp1_diag = node.tp1.get_diagnoal();
                let tp2_diag = node.tp2.get_diagnoal();
                let tp3_diag = node.tp3.get_diagnoal();
                let max_diag = tp1_diag.max(tp2_diag).max(tp3_diag);

                if tp1_diag == max_diag && node.tp1.get_size() != 1 {
                    let split = node.tp1.index_min.wrapping_add(node.tp1.index_max) / 2;
                    if split <= node.tp2.index_max {
                        let a = CandidateSet::new(
                            TurnPointRange::new(&self.tm, node.tp1.index_min, split),
                            node.tp2,
                            node.tp3,
                        );
                        self.check_add_candidate(worst_d, &validator, a);
                        let b = CandidateSet::new(
                            TurnPointRange::new(&self.tm, split, node.tp1.index_max),
                            node.tp2,
                            node.tp3,
                        );
                        self.check_add_candidate(worst_d, &validator, b);
                    }
                } else if tp2_diag == max_diag && node.tp2.get_size() != 1 {
                    let split = node.tp2.index_min.wrapping_add(node.tp2.index_max) / 2;
                    if split <= node.tp3.index_max && split >= node.tp1.index_min {
                        let a = CandidateSet::new(
                            node.tp1,
                            TurnPointRange::new(&self.tm, node.tp2.index_min, split),
                            node.tp3,
                        );
                        self.check_add_candidate(worst_d, &validator, a);
                        let b = CandidateSet::new(
                            node.tp1,
                            TurnPointRange::new(&self.tm, split, node.tp2.index_max),
                            node.tp3,
                        );
                        self.check_add_candidate(worst_d, &validator, b);
                    }
                } else if node.tp3.get_size() != 1 {
                    let split = node.tp3.index_min.wrapping_add(node.tp3.index_max) / 2;
                    if split >= node.tp2.index_min {
                        let a = CandidateSet::new(
                            node.tp1,
                            node.tp2,
                            TurnPointRange::new(&self.tm, node.tp3.index_min, split),
                        );
                        self.check_add_candidate(worst_d, &validator, a);
                        let b = CandidateSet::new(
                            node.tp1,
                            node.tp2,
                            TurnPointRange::new(&self.tm, split, node.tp3.index_max),
                        );
                        self.check_add_candidate(worst_d, &validator, b);
                    }
                }
            }

            self.branch_and_bound.erase_at(nkey, nidx);
        }

        if self.branch_and_bound.is_empty() {
            self.running = false;
        }

        if !integral_feasible {
            return Candidate::default();
        }

        result.sort();
        result
    }

    fn find_closing_pairs(&mut self, master: &Trace, old_size: u32) -> bool {
        let n_points = self.tm.n_points;
        if self.predict {
            return self.closing_pairs.insert((0, n_points.wrapping_sub(1)));
        }

        let mut search_point_tree: QuadTree<TracePointNode, TracePointNodeAccessor> = QuadTree::new();
        for i in old_size..n_points {
            search_point_tree.insert(TracePointNode { point: *self.tm.get_point(i), index: i });
        }
        search_point_tree.optimise();

        let mut new_pair = false;
        for i in old_size..n_points {
            let point = *self.tm.get_point(i);
            let start = point;

            let max_range = master.project_range(&start.get_location(), MAX_DISTANCE);
            let half_max_range_sq = max_range.wrapping_mul(max_range) / 2;
            let min_altitude = self.abstract_contest.get_minimum_finish_altitude(&point);
            let max_altitude = self.abstract_contest.get_maximum_start_altitude(&point);

            let mut last: u32 = 0;
            let mut first: u32 = i;

            let visitor = |node: &TracePointNode| {
                let dest = &node.point;
                if node.index.wrapping_add(2) < i
                    && dest.get_integer_altitude() <= max_altitude
                    && is_in_range(&start, dest, half_max_range_sq, MAX_DISTANCE)
                {
                    first = first.min(node.index);
                    last = i;
                } else if node.index > i.wrapping_add(2)
                    && dest.get_integer_altitude() >= min_altitude
                    && is_in_range(&start, dest, half_max_range_sq, MAX_DISTANCE)
                {
                    first = i;
                    last = last.max(node.index);
                }
            };
            let pos = Point::new(point.flat_location.x, point.flat_location.y);
            search_point_tree.visit_within_range(&pos, max_range, visitor);

            if last != 0 && self.closing_pairs.insert((first, last)) {
                new_pair = true;
            }
        }
        new_pair
    }
}
