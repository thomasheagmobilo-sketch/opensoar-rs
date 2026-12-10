// SPDX-License-Identifier: GPL-2.0-or-later
// Übersetzt aus OpenSoar/XCSoar (Copyright The XCSoar Project)

//! Waypoint/WaypointFilter.{hpp,cpp}

use engine_task::shapes::fai_triangle_point_validator::FAITrianglePointValidator;
use engine_trace_wp::waypoint::{Waypoint, WaypointOrigin};
use geo_core::GeoPoint;
use math_core::Angle;
use profile_core::cstr::string_is_equal_ignore_case_n;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum TypeFilter {
    All = 0,
    Airport,
    Landable,
    Turnpoint,
    Start,
    Finish,
    FaiTriangleLeft,
    FaiTriangleRight,
    User,
    File1,
    File2,
    Map,
    LastUsed,
}

impl TypeFilter {
    pub fn from_index(i: u8) -> Self {
        use TypeFilter::*;
        const ALL: [TypeFilter; 13] =
            [All, Airport, Landable, Turnpoint, Start, Finish, FaiTriangleLeft, FaiTriangleRight, User, File1, File2, Map, LastUsed];
        ALL[i as usize]
    }
}

pub const NAME_LENGTH: usize = 10;

#[derive(Clone, Debug)]
pub struct WaypointFilter {
    /// StaticString<NAME_LENGTH + 1>: höchstens 10 Bytes
    pub name: Vec<u8>,
    pub distance: f64,
    pub direction: Angle,
    pub type_index: TypeFilter,
}

impl Default for WaypointFilter {
    fn default() -> Self {
        let mut f = Self { name: Vec::new(), distance: 0.0, direction: Angle::native(-1.0), type_index: TypeFilter::All };
        f.clear();
        f
    }
}

/// Der Validator liest nur Ort und Kennung des Wegpunkts
fn to_task(w: &Waypoint) -> engine_task::Waypoint {
    let mut t = engine_task::Waypoint::new(w.location);
    t.id = std::cell::Cell::new(w.id);
    t
}

fn compare_type(waypoint: &Waypoint, type_: TypeFilter, v: &FAITrianglePointValidator) -> bool {
    match type_ {
        TypeFilter::All => true,
        TypeFilter::Airport => waypoint.is_airport(),
        TypeFilter::Landable => waypoint.is_landable(),
        TypeFilter::Turnpoint => waypoint.is_turnpoint(),
        TypeFilter::Start => waypoint.is_startpoint(),
        TypeFilter::Finish => waypoint.is_finishpoint(),
        TypeFilter::FaiTriangleLeft => v.is_fai_triangle_point(&to_task(waypoint), false),
        TypeFilter::FaiTriangleRight => v.is_fai_triangle_point(&to_task(waypoint), true),
        TypeFilter::User => waypoint.origin == WaypointOrigin::User,
        TypeFilter::File1 => waypoint.origin == WaypointOrigin::Primary,
        TypeFilter::File2 => waypoint.origin == WaypointOrigin::Additional,
        TypeFilter::Map => waypoint.origin == WaypointOrigin::Map,
        TypeFilter::LastUsed => false,
    }
}

fn compare_direction(waypoint: &Waypoint, angle: Angle, location: GeoPoint) -> bool {
    if angle.is_negative() {
        return true;
    }
    let bearing = location.bearing(&waypoint.location);
    let direction_error = (bearing - angle).as_delta().absolute();
    direction_error < Angle::degrees(18.0)
}

fn compare_name(waypoint: &Waypoint, name: &[u8]) -> bool {
    string_is_equal_ignore_case_n(&waypoint.name, name, name.len())
}

impl WaypointFilter {
    pub fn clear(&mut self) {
        self.name.clear();
        self.distance = 0.0;
        self.direction = Angle::native(-1.0);
        self.type_index = TypeFilter::All;
    }

    /// name = StaticString-Zuweisung (auf 10 Bytes gekürzt)
    pub fn set_name(&mut self, name: &[u8]) {
        let n = name.len().min(NAME_LENGTH);
        self.name = name[..n].to_vec();
    }

    pub fn matches(&self, waypoint: &Waypoint, location: GeoPoint, v: &FAITrianglePointValidator) -> bool {
        compare_type(waypoint, self.type_index, v)
            && (self.distance <= 0.0 || compare_name(waypoint, &self.name))
            && compare_direction(waypoint, self.direction, location)
    }
}
