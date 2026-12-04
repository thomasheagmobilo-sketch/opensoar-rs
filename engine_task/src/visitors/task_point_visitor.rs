// SPDX-License-Identifier: GPL-2.0-or-later
// Übersetzt aus OpenSoar/XCSoar (Copyright The XCSoar Project)

use crate::points::TaskPoint;

pub trait TaskPointConstVisitor {
    fn visit(&mut self, tp: &TaskPoint);
}
