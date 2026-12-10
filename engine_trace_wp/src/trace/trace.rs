// SPDX-License-Identifier: GPL-2.0-or-later
// Übersetzt aus OpenSoar/XCSoar (Copyright The XCSoar Project)

//! Übersetzung von Engine/Trace/Trace.{hpp,cpp}
//!
//! Das Original hält jede TraceDelta gleichzeitig in einem boost::intrusive::multiset
//! (Ordnung DeltaRank: elim_distance, elim_time, Zeit) und in einer chronologischen Liste.
//! Die Zeiten der Punkte sind streng aufsteigend (push_back verlangt >= 2 s Abstand,
//! Rückwärtsschritte löschen vorher die späteren Punkte), daher ist DeltaRank eine totale
//! Ordnung ohne Gleichstände und der Multiset wird durch ein BTreeSet über
//! (elim_distance, elim_time, Zeit) exakt abgebildet. Die chronologische Liste ist ein Vec.

use super::point::{Time, TracePoint, INVALID_TIME};
use super::vector::{TracePointVector, TracePointerVector};
use crate::util::serial::Serial;
use basis_core::TimeStamp;
use geo_core::flat::TaskProjection;
use geo_core::GeoPoint;
use std::collections::BTreeSet;
use std::ops::Bound::{Excluded, Unbounded};

const NULL_DELTA: u32 = u32::MAX;
pub const NULL_TIME: Time = INVALID_TIME;

#[derive(Clone, Copy, Debug)]
pub struct TraceDelta {
    pub point: TracePoint,
    pub elim_time: Time,
    pub elim_distance: u32,
    pub delta_distance: u32,
}

type Key = (u32, u32, u32);

impl TraceDelta {
    fn new_edge(p: &TracePoint) -> Self {
        Self { point: *p, elim_time: NULL_TIME, elim_distance: NULL_DELTA, delta_distance: 0 }
    }

    pub fn is_edge(&self) -> bool {
        self.elim_time == NULL_TIME
    }

    fn update(&mut self, p_last: &TracePoint, p_next: &TracePoint) {
        self.elim_time = Self::time_metric(p_last, &self.point, p_next);
        self.elim_distance = Self::distance_metric(p_last, &self.point, p_next);
        self.delta_distance = self.point.flat_distance_to(p_last);
    }

    fn distance_metric(last: &TracePoint, node: &TracePoint, next: &TracePoint) -> u32 {
        let d_this = last.flat_distance_to(node).wrapping_add(node.flat_distance_to(next)) as i32;
        let d_rem = last.flat_distance_to(next) as i32;
        d_this.wrapping_sub(d_rem).unsigned_abs()
    }

    fn time_metric(last: &TracePoint, node: &TracePoint, next: &TracePoint) -> Time {
        next.delta_time(last).wrapping_sub(next.delta_time(node).min(node.delta_time(last)))
    }

    fn key(&self) -> Key {
        (self.elim_distance, self.elim_time, self.point.time)
    }
}

pub struct Trace {
    delta_list: BTreeSet<Key>,
    chronological_list: Vec<TraceDelta>,
    cached_size: u32,
    task_projection: TaskProjection,
    max_time: Time,
    no_thin_time: Time,
    max_size: u32,
    opt_size: u32,
    average_delta_time: Time,
    average_delta_distance: u32,
    append_serial: Serial,
    modify_serial: Serial,
}

/// Position in der chronologischen Liste (const_iterator); end() == Länge
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct TraceIter {
    pub index: usize,
}

impl Trace {
    pub fn new(no_thin_time: Time, max_time: Time, max_size: u32) -> Self {
        debug_assert!(max_size >= 4);
        Self {
            delta_list: BTreeSet::new(),
            chronological_list: Vec::new(),
            cached_size: 0,
            task_projection: TaskProjection::default(),
            max_time,
            no_thin_time,
            max_size,
            opt_size: (3 * max_size) / 4,
            average_delta_time: 0,
            average_delta_distance: 0,
            append_serial: Serial::new(),
            modify_serial: Serial::new(),
        }
    }

    /// Standardargumente des Originals: no_thin_time = {}, max_time = null_time, max_size = 1000
    pub fn with_defaults() -> Self {
        Self::new(0, NULL_TIME, 1000)
    }

    pub fn clear(&mut self) {
        debug_assert_eq!(self.cached_size as usize, self.delta_list.len());
        debug_assert_eq!(self.cached_size as usize, self.chronological_list.len());
        self.average_delta_distance = 0;
        self.average_delta_time = 0;
        self.delta_list.clear();
        self.chronological_list.clear();
        self.cached_size = 0;
        self.modify_serial.increment();
        self.append_serial.increment();
    }

    pub fn get_recent_time(&self, t: Time) -> Time {
        if self.empty() {
            return 0;
        }
        let last = self.back();
        if last.get_time() > t {
            return last.get_time() - t;
        }
        0
    }

    fn index_of_time(&self, time: Time) -> usize {
        self.chronological_list
            .binary_search_by_key(&time, |d| d.point.time)
            .expect("Punkt nicht in der chronologischen Liste")
    }

    fn update_delta(&mut self, idx: usize) {
        debug_assert_eq!(self.cached_size as usize, self.delta_list.len());
        debug_assert_eq!(self.cached_size as usize, self.chronological_list.len());
        if idx == 0 || idx + 1 == self.chronological_list.len() {
            return;
        }
        let previous = self.chronological_list[idx - 1].point;
        let next = self.chronological_list[idx + 1].point;
        let removed = self.delta_list.remove(&self.chronological_list[idx].key());
        debug_assert!(removed);
        self.chronological_list[idx].update(&previous, &next);
        self.delta_list.insert(self.chronological_list[idx].key());
    }

    fn erase_inside(&mut self, key: Key) {
        debug_assert!(self.cached_size > 0);
        debug_assert_eq!(self.cached_size as usize, self.delta_list.len());
        debug_assert_eq!(self.cached_size as usize, self.chronological_list.len());
        let idx = self.index_of_time(key.2);
        debug_assert!(!self.chronological_list[idx].is_edge());
        let td = self.chronological_list.remove(idx);
        let removed = self.delta_list.remove(&td.key());
        debug_assert!(removed);
        self.cached_size -= 1;
        // previous steht jetzt bei idx-1, next bei idx
        self.update_delta(idx - 1);
        self.update_delta(idx);
    }

    pub fn erase_delta(&mut self, target_size: u32, recent: Time) -> bool {
        debug_assert_eq!(self.cached_size as usize, self.delta_list.len());
        debug_assert_eq!(self.cached_size as usize, self.chronological_list.len());
        if self.size() <= 2 {
            return false;
        }
        let mut modified = false;
        let recent_time = self.get_recent_time(recent);
        let mut candidate: Option<Key> = self.delta_list.iter().next().copied();
        while self.size() > target_size {
            // Das Original läuft hier bei erschöpften Kandidaten über end() hinaus (UB);
            // der Treiber stellt vorher sicher, dass das nie eintritt.
            let key = candidate.expect("EraseDelta: keine Kandidaten mehr");
            let idx = self.index_of_time(key.2);
            let td = &self.chronological_list[idx];
            if !td.is_edge() && td.point.get_time() < recent_time {
                self.erase_inside(key);
                candidate = self.delta_list.iter().next().copied();
                modified = true;
            } else {
                candidate = self.delta_list.range((Excluded(key), Unbounded)).next().copied();
            }
        }
        modified
    }

    #[allow(clippy::nonminimal_bool)] // bitgleich zu C++: NaN-Verhalten
    fn erase_earlier_than_time(&mut self, p_time: Time) -> bool {
        if p_time == 0 || self.empty() || self.get_front().point.get_time() >= p_time {
            return false;
        }
        loop {
            let td = self.chronological_list.remove(0);
            let removed = self.delta_list.remove(&td.key());
            debug_assert!(removed);
            self.cached_size -= 1;
            if !(!self.empty() && self.get_front().point.get_time() < p_time) {
                break;
            }
        }
        if !self.empty() {
            self.erase_start(0);
        }
        self.modify_serial.increment();
        self.append_serial.increment();
        true
    }

    fn erase_later_than_time(&mut self, min_time: Time) {
        debug_assert!(min_time > 0);
        debug_assert!(!self.empty());
        while !self.empty() && self.get_back().point.get_time() > min_time {
            let td = self.chronological_list.pop().unwrap();
            let removed = self.delta_list.remove(&td.key());
            debug_assert!(removed);
            self.cached_size -= 1;
        }
        if !self.empty() {
            let last = self.chronological_list.len() - 1;
            self.erase_start(last);
        }
    }

    fn erase_start(&mut self, idx: usize) {
        let removed = self.delta_list.remove(&self.chronological_list[idx].key());
        debug_assert!(removed);
        self.chronological_list[idx].elim_distance = NULL_DELTA;
        self.chronological_list[idx].elim_time = NULL_TIME;
        self.delta_list.insert(self.chronological_list[idx].key());
    }

    pub fn erase_earlier_than(&mut self, time: TimeStamp) -> bool {
        self.erase_earlier_than_time(time.to_duration() as u32)
    }

    pub fn erase_later_than(&mut self, time: TimeStamp) {
        self.erase_later_than_time(time.to_duration() as u32)
    }

    /// protected EraseEarlierThan(Time) des Originals, für Treiber/abgeleitete Nutzung
    pub fn erase_earlier_than_secs(&mut self, p_time: Time) -> bool {
        self.erase_earlier_than_time(p_time)
    }

    /// protected EraseLaterThan(Time) des Originals
    pub fn erase_later_than_secs(&mut self, min_time: Time) {
        self.erase_later_than_time(min_time)
    }

    pub fn push_back(&mut self, point: &TracePoint) {
        debug_assert_eq!(self.cached_size as usize, self.delta_list.len());
        debug_assert_eq!(self.cached_size as usize, self.chronological_list.len());

        let min_delta: Time = 2;
        if self.empty() {
            self.task_projection.reset(point.get_location());
            self.task_projection.update();
        } else if point.get_time() < self.back().get_time() {
            let clear_threshold: Time = 3 * 60;
            let fix_threshold: Time = 10;
            if point.get_time().wrapping_add(clear_threshold) < self.back().get_time() {
                self.clear();
                return;
            }
            self.erase_later_than_time(point.get_time().wrapping_sub(fix_threshold));
            self.modify_serial.increment();
        } else if point.get_time() - self.back().get_time() < min_delta {
            return;
        }

        self.enforce_time_window(point.get_time());

        if self.size() >= self.max_size {
            self.thin();
        }
        debug_assert!(self.size() < self.max_size);

        let mut td = TraceDelta::new_edge(point);
        td.point.project(&self.task_projection.projection);
        self.delta_list.insert(td.key());
        self.chronological_list.push(td);
        self.cached_size += 1;

        let n = self.chronological_list.len();
        if n > 1 {
            self.update_delta(n - 2);
        }
        self.append_serial.increment();
    }

    #[allow(clippy::manual_checked_ops)] // Ablauf wie C++
    pub fn calc_average_delta_distance(&self, no_thin: Time) -> u32 {
        let r = self.get_recent_time(no_thin);
        let mut acc: u32 = 0;
        let mut counter: u32 = 0;
        for it in &self.chronological_list {
            if it.point.get_time() >= r {
                break;
            }
            acc = acc.wrapping_add(it.delta_distance);
            counter += 1;
        }
        if counter != 0 {
            return acc / counter;
        }
        0
    }

    pub fn calc_average_delta_time(&self, no_thin: Time) -> Time {
        let r = self.get_recent_time(no_thin);
        let mut counter: u32 = 0;
        let mut it = 0usize;
        while it < self.chronological_list.len() && self.chronological_list[it].point.get_time() < r {
            it += 1;
            counter += 1;
        }
        if counter < 2 {
            return 0;
        }
        it -= 1;
        counter -= 1;
        let start_time = self.front().get_time();
        let end_time = self.chronological_list[it].point.get_time();
        end_time.wrapping_sub(start_time) / counter
    }

    fn enforce_time_window(&mut self, latest_time: Time) {
        if self.max_time == NULL_TIME {
            return;
        }
        if latest_time <= self.max_time {
            return;
        }
        self.erase_earlier_than_time(latest_time - self.max_time);
    }

    fn thin2(&mut self) {
        let target_size = self.opt_size;
        debug_assert!(self.size() > target_size);
        self.erase_delta(target_size, self.no_thin_time);
        if self.size() <= target_size {
            return;
        }
        if self.no_thin_time > 0 {
            self.erase_delta(target_size, 0);
        }
        debug_assert!(self.size() <= target_size);
    }

    fn thin(&mut self) {
        debug_assert_eq!(self.cached_size as usize, self.delta_list.len());
        debug_assert_eq!(self.cached_size as usize, self.chronological_list.len());
        debug_assert_eq!(self.size(), self.max_size);
        self.thin2();
        debug_assert!(self.size() < self.max_size);
        self.average_delta_distance = self.calc_average_delta_distance(self.no_thin_time);
        self.average_delta_time = self.calc_average_delta_time(self.no_thin_time);
        self.modify_serial.increment();
        self.append_serial.increment();
    }

    pub fn get_points(&self, iov: &mut TracePointVector) {
        iov.0.clear();
        iov.0.reserve(self.size() as usize);
        iov.0.extend(self.chronological_list.iter().map(|d| d.point));
    }

    pub fn get_points_pointer(&self, v: &mut TracePointerVector) {
        v.0.clear();
        v.0.reserve(self.size() as usize);
        v.0.extend(self.chronological_list.iter().map(|d| d.point));
    }

    pub fn sync_points(&self, v: &mut TracePointerVector) -> bool {
        debug_assert!(v.0.len() <= self.size() as usize);
        if v.0.len() == self.size() as usize {
            return false;
        }
        v.0.reserve(self.size() as usize);
        let from = self.chronological_list.len() - (self.size() as usize - v.0.len());
        v.0.extend(self.chronological_list[from..].iter().map(|d| d.point));
        debug_assert_eq!(v.0.len(), self.size() as usize);
        true
    }

    pub fn get_points_resolution(&self, v: &mut TracePointVector, min_time: Time, location: &GeoPoint, min_distance: f64) {
        let end = self.end();
        let mut i = self.begin();
        let mut skipped: u32 = 0;
        loop {
            if i == end {
                return;
            }
            if self.get(&i).get_time() >= min_time {
                break;
            }
            self.next(&mut i);
            skipped += 1;
        }
        debug_assert!(skipped < self.size());
        v.0.reserve((self.size() - skipped) as usize);
        let range = self.project_range(location, min_distance);
        let sq_range = range.wrapping_mul(range);
        loop {
            v.0.push(*self.get(&i));
            self.next_square_range(&mut i, sq_range, &end);
            if i == end {
                break;
            }
        }
    }

    pub fn front(&self) -> &TracePoint {
        debug_assert!(!self.empty());
        &self.chronological_list[0].point
    }

    pub fn back(&self) -> &TracePoint {
        debug_assert!(!self.empty());
        &self.chronological_list[self.chronological_list.len() - 1].point
    }

    fn get_front(&self) -> &TraceDelta {
        debug_assert!(!self.empty());
        &self.chronological_list[0]
    }

    fn get_back(&self) -> &TraceDelta {
        debug_assert!(!self.empty());
        &self.chronological_list[self.chronological_list.len() - 1]
    }

    pub fn get_max_size(&self) -> u32 {
        self.max_size
    }

    pub fn size(&self) -> u32 {
        self.cached_size
    }

    pub fn empty(&self) -> bool {
        self.cached_size == 0
    }

    pub fn get_append_serial(&self) -> &Serial {
        &self.append_serial
    }

    pub fn get_modify_serial(&self) -> &Serial {
        &self.modify_serial
    }

    pub fn get_average_delta_distance(&self) -> u32 {
        self.average_delta_distance
    }

    pub fn get_average_delta_time(&self) -> Time {
        self.average_delta_time
    }

    pub fn get_no_thin_time(&self) -> Time {
        self.no_thin_time
    }

    pub fn get_projection(&self) -> &TaskProjection {
        &self.task_projection
    }

    pub fn project_range(&self, _location: &GeoPoint, distance: f64) -> u32 {
        self.task_projection.projection.project_range_integer(distance) as u32
    }

    /// Lesezugriff auf die internen Deltas (im Original private TraceDelta), für den Treiber
    pub fn deltas(&self) -> &[TraceDelta] {
        &self.chronological_list
    }

    /// Schlüssel des Multisets in Ordnung (für den Treiber)
    pub fn delta_order(&self) -> Vec<(u32, u32, u32)> {
        self.delta_list.iter().copied().collect()
    }

    pub fn begin(&self) -> TraceIter {
        TraceIter { index: 0 }
    }

    pub fn end(&self) -> TraceIter {
        TraceIter { index: self.chronological_list.len() }
    }

    pub fn get(&self, it: &TraceIter) -> &TracePoint {
        &self.chronological_list[it.index].point
    }

    pub fn next(&self, it: &mut TraceIter) {
        it.index += 1;
    }

    /// const_iterator::NextSquareRange
    pub fn next_square_range(&self, it: &mut TraceIter, sq_resolution: u32, end: &TraceIter) {
        let previous = self.chronological_list[it.index].point;
        loop {
            it.index += 1;
            if it == end {
                return;
            }
            if self.chronological_list[it.index].point.flat_square_distance_to(&previous) >= sq_resolution {
                return;
            }
        }
    }
}
