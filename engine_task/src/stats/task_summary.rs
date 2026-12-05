// SPDX-License-Identifier: GPL-2.0-or-later
// Übersetzt aus OpenSoar/XCSoar (Copyright The XCSoar Project)

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct TaskSummaryPoint {
    pub d_planned: f64,
    pub p: f64,
    pub achieved: bool,
}

impl TaskSummaryPoint {
    const EMPTY: Self = Self {
        d_planned: 0.0,
        p: 0.0,
        achieved: false,
    };
}

impl Default for TaskSummaryPoint {
    fn default() -> Self {
        Self::EMPTY
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct TaskSummaryPointVector {
    data: [TaskSummaryPoint; 32],
    count: usize,
}

impl TaskSummaryPointVector {
    pub const CAPACITY: usize = 32;

    #[allow(clippy::new_without_default)] // API 1:1 zu C++-Konstruktor
    pub const fn new() -> Self {
        Self {
            data: [TaskSummaryPoint::EMPTY; 32],
            count: 0,
        }
    }

    #[allow(clippy::len_without_is_empty)] // API 1:1 zu C++
    pub const fn len(&self) -> usize {
        self.count
    }

    pub const fn is_full(&self) -> bool {
        self.count >= Self::CAPACITY
    }

    pub const fn clear(&mut self) {
        self.count = 0;
    }

    pub fn checked_append(&mut self, value: TaskSummaryPoint) -> bool {
        if self.is_full() {
            return false;
        }
        self.data[self.count] = value;
        self.count += 1;
        true
    }

    pub fn iter(&self) -> impl Iterator<Item = &TaskSummaryPoint> {
        self.data[..self.count].iter()
    }

    pub fn iter_mut(&mut self) -> impl Iterator<Item = &mut TaskSummaryPoint> {
        self.data[..self.count].iter_mut()
    }

}


#[derive(Clone, Copy, Debug, PartialEq)]
pub struct TaskSummary {
    pub p_remaining: f64,
    pub active: u32,
    pub pts: TaskSummaryPointVector,
}

impl TaskSummary {
    pub const fn clear(&mut self) {
        self.active = 0;
        self.p_remaining = 1.0;
        self.pts.clear();
    }

    pub fn append(&mut self, tsp: TaskSummaryPoint) {
        self.pts.checked_append(tsp);
    }

    pub fn update(&mut self, d_remaining: f64, d_planned: f64) {
        if d_planned <= 0.0 {
            return;
        }

        self.p_remaining = d_remaining / d_planned;
        let mut p = 0.0;
        for point in self.pts.iter_mut() {
            p += point.d_planned / d_planned;
            point.p = p;
        }
    }



}

impl Default for TaskSummary {
    fn default() -> Self {
        let mut result = Self {
            p_remaining: 1.0,
            active: 0,
            pts: TaskSummaryPointVector::new(),
        };
        result.clear();
        result
    }
}
