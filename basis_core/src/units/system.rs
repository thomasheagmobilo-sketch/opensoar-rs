// SPDX-License-Identifier: GPL-2.0-or-later
// Übersetzt aus OpenSoar/XCSoar (Copyright The XCSoar Project)

use crate::units::{Unit, descriptor};

pub fn to_user_unit(value: f64, unit: Unit) -> f64 {
    let ud = &descriptor::UNIT_DESCRIPTORS[unit.index()];
    value * ud.factor_to_user + ud.offset_to_user
}

pub fn to_sys_unit(value: f64, unit: Unit) -> f64 {
    let ud = &descriptor::UNIT_DESCRIPTORS[unit.index()];
    (value - ud.offset_to_user) / ud.factor_to_user
}
