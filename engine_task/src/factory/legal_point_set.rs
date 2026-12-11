// SPDX-License-Identifier: GPL-2.0-or-later
// Übersetzt aus OpenSoar/XCSoar (Copyright The XCSoar Project)

//! `LegalPointSet.hpp` (Bitmenge ueber `TaskPointFactoryType`).
use crate::ordered::task_point_factory_type::TaskPointFactoryType as T;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub struct LegalPointSet(pub u32);

impl LegalPointSet {
    pub const fn of(list: &[T]) -> Self {
        let mut m = 0u32;
        let mut i = 0;
        while i < list.len() {
            m |= 1u32 << (list[i] as u32);
            i += 1;
        }
        Self(m)
    }
    pub fn contains(&self, t: T) -> bool {
        self.0 & (1u32 << (t as u32)) != 0
    }
    pub fn is_empty(&self) -> bool {
        self.0 == 0
    }
    pub fn unchecked_first(&self) -> T {
        from_index(self.0.trailing_zeros())
    }
    pub fn union(self, o: Self) -> Self {
        Self(self.0 | o.0)
    }
}

pub const ALL_TYPES: [T; 19] = [
    T::START_SECTOR,
    T::START_LINE,
    T::START_CYLINDER,
    T::FAI_SECTOR,
    T::CUSTOM_KEYHOLE,
    T::DAEC_KEYHOLE,
    T::BGAFIXEDCOURSE_SECTOR,
    T::BGAENHANCEDOPTION_SECTOR,
    T::AST_CYLINDER,
    T::MAT_CYLINDER,
    T::AAT_CYLINDER,
    T::AAT_SEGMENT,
    T::FINISH_SECTOR,
    T::FINISH_LINE,
    T::FINISH_CYLINDER,
    T::START_BGA,
    T::AAT_ANNULAR_SECTOR,
    T::SYMMETRIC_QUADRANT,
    T::AAT_KEYHOLE,
];

pub fn from_index(i: u32) -> T {
    ALL_TYPES[i as usize]
}
