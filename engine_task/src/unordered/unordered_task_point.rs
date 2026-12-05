// SPDX-License-Identifier: GPL-2.0-or-later
// Übersetzt aus OpenSoar/XCSoar (Copyright The XCSoar Project)

//! `UnorderedTaskPoint`: ein `OrderedTaskPoint` vom Typ UNORDERED
//! (ohne Zone/Nachbarn; Vektor aus der Bezugsposition, Hoehe = Wegpunkt +
//! Sicherheitshoehe), siehe `OrderedTaskPoint::new_unordered`.

use crate::ordered::OrderedTaskPoint;
use crate::task_behaviour::TaskBehaviour;
use crate::waypoint::WaypointPtr;
use std::rc::Rc;

pub struct UnorderedTaskPoint;

impl UnorderedTaskPoint {
    /// `UnorderedTaskPoint::UnorderedTaskPoint(wp, tb)`.
    #[allow(clippy::new_ret_no_self)] // API 1:1 zu C++
    pub fn new(wp: WaypointPtr, tb: &TaskBehaviour) -> Rc<OrderedTaskPoint> {
        OrderedTaskPoint::new_unordered(wp, tb)
    }
}
