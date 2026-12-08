// SPDX-License-Identifier: GPL-2.0-or-later
// Übersetzt aus OpenSoar/XCSoar (Copyright The XCSoar Project)

//! `Engine/Task/Factory/AbstractTaskFactory` samt den konkreten Fabriken
//! (RT, AAT, FAI, FAI-Dreieck, FAI-OR, FAI-Ziel, MAT, Mixed, Touring).
//!
//! In C++ ist jede Fabrik eine Unterklasse mit Verweis auf die Aufgabe; hier ist
//! `TaskFactory` die Huelle um `&mut OrderedTask`, und die typabhaengigen Teile
//! (Punkttyp-Mengen, `GetMutatedPointType`, `GetPointDefaultSizes`) folgen dem
//! `TaskFactoryType` der Aufgabe (`OrderedTask::get_factory_type`).

use super::ordered_task::OrderedTask;
use super::ordered_task_point::OrderedTaskPoint;
use super::task_factory::{self, get_type, TaskFactoryConstraints};
use super::task_factory_type::TaskFactoryType;
use super::task_point_factory_type::TaskPointFactoryType as T;
use super::validation_error::{TaskValidationErrorSet, TaskValidationErrorType};
use crate::observation_zones::{
    AnnularSectorZone, CylinderZone, KeyholeZone, LineSectorZone, ObservationZonePoint,
    SectorZone, Shape, SymmetricSectorZone,
};
use crate::points::TaskPointType;
use crate::waypoint::WaypointPtr;
use math_core::Angle;
use std::rc::Rc;

/// `LegalPointSet` (Bitmenge ueber `TaskPointFactoryType`).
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

const ALL_TYPES: [T; 19] = [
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

fn from_index(i: u32) -> T {
    ALL_TYPES[i as usize]
}

const RT_START: LegalPointSet =
    LegalPointSet::of(&[T::START_LINE, T::START_CYLINDER, T::START_SECTOR, T::START_BGA]);
const RT_FINISH: LegalPointSet =
    LegalPointSet::of(&[T::FINISH_LINE, T::FINISH_CYLINDER, T::FINISH_SECTOR]);

/// `start_types` der jeweiligen Fabrik.
pub fn start_types(k: TaskFactoryType) -> LegalPointSet {
    match k {
        TaskFactoryType::RACING | TaskFactoryType::AAT => RT_START,
        TaskFactoryType::FAI_GENERAL
        | TaskFactoryType::FAI_TRIANGLE
        | TaskFactoryType::FAI_OR
        | TaskFactoryType::FAI_GOAL => LegalPointSet::of(&[T::START_SECTOR, T::START_LINE]),
        TaskFactoryType::MAT | TaskFactoryType::TOURING => LegalPointSet::of(&[T::START_CYLINDER]),
        TaskFactoryType::MIXED | TaskFactoryType::COUNT => {
            LegalPointSet::of(&[T::START_LINE, T::START_CYLINDER, T::START_BGA, T::START_SECTOR])
        }
    }
}

/// `intermediate_types` der jeweiligen Fabrik.
pub fn intermediate_types(k: TaskFactoryType) -> LegalPointSet {
    match k {
        TaskFactoryType::RACING => LegalPointSet::of(&[
            T::AST_CYLINDER,
            T::CUSTOM_KEYHOLE,
            T::DAEC_KEYHOLE,
            T::BGAFIXEDCOURSE_SECTOR,
            T::BGAENHANCEDOPTION_SECTOR,
            T::FAI_SECTOR,
            T::SYMMETRIC_QUADRANT,
        ]),
        TaskFactoryType::AAT => LegalPointSet::of(&[
            T::AAT_CYLINDER,
            T::AAT_SEGMENT,
            T::AAT_ANNULAR_SECTOR,
            T::AAT_KEYHOLE,
        ]),
        TaskFactoryType::FAI_GENERAL
        | TaskFactoryType::FAI_TRIANGLE
        | TaskFactoryType::FAI_OR
        | TaskFactoryType::FAI_GOAL => LegalPointSet::of(&[T::FAI_SECTOR, T::AST_CYLINDER]),
        TaskFactoryType::MAT => LegalPointSet::of(&[T::MAT_CYLINDER]),
        TaskFactoryType::MIXED => LegalPointSet::of(&[
            T::FAI_SECTOR,
            T::AST_CYLINDER,
            T::AAT_CYLINDER,
            T::AAT_SEGMENT,
            T::AAT_ANNULAR_SECTOR,
            T::CUSTOM_KEYHOLE,
            T::DAEC_KEYHOLE,
            T::BGAFIXEDCOURSE_SECTOR,
            T::BGAENHANCEDOPTION_SECTOR,
        ]),
        TaskFactoryType::TOURING | TaskFactoryType::COUNT => LegalPointSet::of(&[T::FAI_SECTOR]),
    }
}

/// `finish_types` der jeweiligen Fabrik.
pub fn finish_types(k: TaskFactoryType) -> LegalPointSet {
    match k {
        TaskFactoryType::RACING | TaskFactoryType::AAT => RT_FINISH,
        TaskFactoryType::FAI_GENERAL
        | TaskFactoryType::FAI_TRIANGLE
        | TaskFactoryType::FAI_OR
        | TaskFactoryType::FAI_GOAL => LegalPointSet::of(&[T::FINISH_SECTOR, T::FINISH_LINE]),
        TaskFactoryType::MAT => LegalPointSet::of(&[T::FINISH_LINE, T::FINISH_CYLINDER]),
        TaskFactoryType::MIXED => {
            LegalPointSet::of(&[T::FINISH_SECTOR, T::FINISH_LINE, T::FINISH_CYLINDER])
        }
        TaskFactoryType::TOURING | TaskFactoryType::COUNT => LegalPointSet::of(&[T::FINISH_CYLINDER]),
    }
}

/// `LegalAbstractPointType`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[allow(non_camel_case_types)] // Namen 1:1 zu C++-Enum
pub enum LegalAbstractPointType {
    POINT_START,
    POINT_AST,
    POINT_AAT,
    POINT_FINISH,
}

fn is_fai_kind(k: TaskFactoryType) -> bool {
    matches!(
        k,
        TaskFactoryType::FAI_GENERAL
            | TaskFactoryType::FAI_OR
            | TaskFactoryType::FAI_GOAL
            | TaskFactoryType::FAI_TRIANGLE
    )
}

/// `GetOZSize` (Datei-lokal in AbstractTaskFactory.cpp).
pub fn get_oz_size(oz: &dyn ObservationZonePoint) -> f64 {
    let any = oz.as_any();
    match oz.shape() {
        Shape::SECTOR => any
            .downcast_ref::<SectorZone>()
            .map(|z| z.get_radius())
            .unwrap_or(-1.0),
        Shape::SYMMETRIC_QUADRANT => any
            .downcast_ref::<SymmetricSectorZone>()
            .map(|z| z.get_radius())
            .unwrap_or(-1.0),
        Shape::LINE => any
            .downcast_ref::<LineSectorZone>()
            .map(|z| z.get_length())
            .unwrap_or(-1.0),
        Shape::CYLINDER | Shape::MAT_CYLINDER => any
            .downcast_ref::<CylinderZone>()
            .map(|z| z.get_radius())
            .unwrap_or(-1.0),
        Shape::ANNULAR_SECTOR => any
            .downcast_ref::<AnnularSectorZone>()
            .map(|z| z.get_radius())
            .unwrap_or(-1.0),
        _ => -1.0,
    }
}

/// `AbstractTaskFactory` (mit den Ueberschreibungen der konkreten Fabriken).
pub struct TaskFactory<'a> {
    pub task: &'a mut OrderedTask,
}

impl<'a> TaskFactory<'a> {
    pub fn new(task: &'a mut OrderedTask) -> Self {
        Self { task }
    }

    fn kind(&self) -> TaskFactoryType {
        self.task.get_factory_type()
    }

    pub fn constraints(&self) -> TaskFactoryConstraints {
        task_factory::constraints_for(self.kind())
    }

    pub fn is_valid_start_type(&self, t: T) -> bool {
        start_types(self.kind()).contains(t)
    }
    pub fn is_valid_intermediate_type(&self, t: T) -> bool {
        intermediate_types(self.kind()).contains(t)
    }
    pub fn is_valid_finish_type(&self, t: T) -> bool {
        finish_types(self.kind()).contains(t)
    }

    pub fn get_default_start_type(&self) -> T {
        let mut t = self.task.get_task_behaviour().sector_defaults.start_type;
        let set = start_types(self.kind());
        if !set.contains(t) && !set.is_empty() {
            t = set.unchecked_first();
        }
        t
    }
    pub fn get_default_intermediate_type(&self) -> T {
        let mut t = self.task.get_task_behaviour().sector_defaults.turnpoint_type;
        let set = intermediate_types(self.kind());
        if !set.contains(t) && !set.is_empty() {
            t = set.unchecked_first();
        }
        t
    }
    pub fn get_default_finish_type(&self) -> T {
        let mut t = self.task.get_task_behaviour().sector_defaults.finish_type;
        let set = finish_types(self.kind());
        if !set.contains(t) && !set.is_empty() {
            t = set.unchecked_first();
        }
        t
    }

    // ---- Punkterzeugung ----

    /// `GetPointDefaultSizes` (FAI-Fabriken ueberschreiben).
    fn point_default_sizes(&self, sr: &mut f64, tr: &mut f64, fr: &mut f64) {
        if is_fai_kind(self.kind()) {
            *tr = 500.0;
            *sr = 1000.0;
            *fr = 1000.0;
            return;
        }
        let d = self.task.get_task_behaviour().sector_defaults;
        if *sr < 0.0 {
            *sr = d.start_radius;
        }
        if *tr < 0.0 {
            *tr = d.turnpoint_radius;
        }
        if *fr < 0.0 {
            *fr = d.finish_radius;
        }
    }

    pub fn create_start_oz(&self, oz: Box<dyn ObservationZonePoint>, wp: WaypointPtr) -> Rc<OrderedTaskPoint> {
        let p = OrderedTaskPoint::new(
            TaskPointType::START,
            oz,
            wp,
            self.task.get_task_behaviour(),
            false,
        );
        p.set_start_constraints(&self.task.get_ordered_task_settings().start_constraints);
        p
    }

    /// k2d: oeffentlich, weil die Task-Dateileser (XCTrack, tsk, cup) `CreateFinish/AATPoint/ASTPoint(oz, wp)` des Originals brauchen
    pub fn create_finish_oz(&self, oz: Box<dyn ObservationZonePoint>, wp: WaypointPtr) -> Rc<OrderedTaskPoint> {
        let p = OrderedTaskPoint::new(
            TaskPointType::FINISH,
            oz,
            wp,
            self.task.get_task_behaviour(),
            false,
        );
        p.set_finish_constraints(&self.task.get_ordered_task_settings().finish_constraints);
        p
    }

    /// k2d: oeffentlich, weil die Task-Dateileser (XCTrack, tsk, cup) `CreateFinish/AATPoint/ASTPoint(oz, wp)` des Originals brauchen
    pub fn create_aat_oz(&self, oz: Box<dyn ObservationZonePoint>, wp: WaypointPtr) -> Rc<OrderedTaskPoint> {
        OrderedTaskPoint::new_aat(oz, wp, self.task.get_task_behaviour())
    }

    /// k2d: oeffentlich, weil die Task-Dateileser (XCTrack, tsk, cup) `CreateFinish/AATPoint/ASTPoint(oz, wp)` des Originals brauchen
    pub fn create_ast_oz(&self, oz: Box<dyn ObservationZonePoint>, wp: WaypointPtr) -> Rc<OrderedTaskPoint> {
        OrderedTaskPoint::new_ast(oz, wp, self.task.get_task_behaviour(), false)
    }

    /// `CreatePoint(type, wp, start_radius, turnpoint_radius, finish_radius)`.
    pub fn create_point_sized(
        &self,
        t: T,
        wp: WaypointPtr,
        mut sr: f64,
        mut tr: f64,
        mut fr: f64,
    ) -> Rc<OrderedTaskPoint> {
        self.point_default_sizes(&mut sr, &mut tr, &mut fr);
        let loc = wp.location;
        match t {
            T::START_SECTOR => self.create_start_oz(
                SymmetricSectorZone::create_fai_sector_zone(loc, false),
                wp,
            ),
            T::START_LINE => self.create_start_oz(Box::new(LineSectorZone::new(loc, sr)), wp),
            T::START_CYLINDER => self.create_start_oz(Box::new(CylinderZone::new(loc, sr)), wp),
            T::START_BGA => {
                self.create_start_oz(SymmetricSectorZone::create_bga_start_sector_zone(loc), wp)
            }
            T::FAI_SECTOR => {
                self.create_ast_oz(SymmetricSectorZone::create_fai_sector_zone(loc, true), wp)
            }
            T::SYMMETRIC_QUADRANT => {
                self.create_ast_oz(Box::new(SymmetricSectorZone::new(loc, tr)), wp)
            }
            T::CUSTOM_KEYHOLE => self.create_ast_oz(
                KeyholeZone::create_custom_keyhole_zone(loc, tr, Angle::quarter_circle()),
                wp,
            ),
            T::DAEC_KEYHOLE => self.create_ast_oz(KeyholeZone::create_daec_keyhole_zone(loc), wp),
            T::BGAFIXEDCOURSE_SECTOR => {
                self.create_ast_oz(KeyholeZone::create_bga_fixed_course_zone(loc), wp)
            }
            T::BGAENHANCEDOPTION_SECTOR => {
                self.create_ast_oz(KeyholeZone::create_bga_enhanced_option_zone(loc), wp)
            }
            T::AST_CYLINDER => self.create_ast_oz(Box::new(CylinderZone::new(loc, tr)), wp),
            T::MAT_CYLINDER => {
                self.create_aat_oz(CylinderZone::create_mat_cylinder_zone(loc), wp)
            }
            T::AAT_CYLINDER => self.create_aat_oz(Box::new(CylinderZone::new(loc, tr)), wp),
            T::AAT_SEGMENT => self.create_aat_oz(
                Box::new(SectorZone::new(loc, tr, Angle::zero(), Angle::full_circle())),
                wp,
            ),
            T::AAT_ANNULAR_SECTOR => self.create_aat_oz(
                Box::new(AnnularSectorZone::new(
                    loc,
                    tr,
                    Angle::zero(),
                    Angle::full_circle(),
                    0.0,
                )),
                wp,
            ),
            T::AAT_KEYHOLE => self.create_aat_oz(
                KeyholeZone::create_custom_keyhole_zone(loc, tr, Angle::quarter_circle()),
                wp,
            ),
            T::FINISH_SECTOR => self.create_finish_oz(
                SymmetricSectorZone::create_fai_sector_zone(loc, false),
                wp,
            ),
            T::FINISH_LINE => self.create_finish_oz(Box::new(LineSectorZone::new(loc, fr)), wp),
            T::FINISH_CYLINDER | T::COUNT => {
                self.create_finish_oz(Box::new(CylinderZone::new(loc, fr)), wp)
            }
        }
    }

    /// `CreatePoint(type, wp)`.
    pub fn create_point(&self, t: T, wp: WaypointPtr) -> Rc<OrderedTaskPoint> {
        self.create_point_sized(t, wp, -1.0, -1.0, -1.0)
    }

    /// `CreateStart(type, wp)`; `None` bei ungueltigem Typ.
    pub fn create_start_typed(&self, t: T, wp: WaypointPtr) -> Option<Rc<OrderedTaskPoint>> {
        if !self.is_valid_start_type(t) {
            return None;
        }
        Some(self.create_point(t, wp))
    }

    /// `CreateIntermediate(type, wp)`.
    pub fn create_intermediate_typed(&self, t: T, wp: WaypointPtr) -> Option<Rc<OrderedTaskPoint>> {
        if !self.is_valid_intermediate_type(t) {
            return None;
        }
        Some(self.create_point(t, wp))
    }

    /// `CreateFinish(type, wp)`.
    pub fn create_finish_typed(&self, t: T, wp: WaypointPtr) -> Option<Rc<OrderedTaskPoint>> {
        if !self.is_valid_finish_type(t) {
            return None;
        }
        Some(self.create_point(t, wp))
    }

    /// `CreateStart(wp)`.
    pub fn create_start(&self, wp: WaypointPtr) -> Option<Rc<OrderedTaskPoint>> {
        self.create_start_typed(self.get_default_start_type(), wp)
    }

    /// `CreateIntermediate(wp)`.
    pub fn create_intermediate(&self, wp: WaypointPtr) -> Option<Rc<OrderedTaskPoint>> {
        if self.constraints().homogeneous_tps && self.task.task_size() > 1 {
            let t = get_type(self.task.get_point(1));
            if self.is_valid_intermediate_type(t) {
                return self.create_intermediate_typed(t, wp);
            }
        }
        self.create_intermediate_typed(self.get_default_intermediate_type(), wp)
    }

    /// `CreateFinish(wp)`.
    pub fn create_finish(&self, wp: WaypointPtr) -> Option<Rc<OrderedTaskPoint>> {
        self.create_finish_typed(self.get_default_finish_type(), wp)
    }

    /// `CreateMutatedPoint`.
    pub fn create_mutated_point(&self, tp: &OrderedTaskPoint, newtype: T) -> Rc<OrderedTaskPoint> {
        let size = get_oz_size(&**tp.oz.borrow());
        self.create_point_sized(newtype, tp.get_waypoint_ptr(), size, size, size)
    }

    /// `GetMutatedPointType` (Basisversion).
    fn base_mutated_point_type(&self, tp: &OrderedTaskPoint) -> T {
        let mut newtype = get_type(tp);
        match tp.get_type() {
            TaskPointType::START => {
                if !self.is_valid_start_type(newtype) {
                    newtype = self.get_default_start_type();
                }
            }
            TaskPointType::AST | TaskPointType::AAT => {
                if !self.is_valid_intermediate_type(newtype) {
                    newtype = self.get_default_intermediate_type();
                }
            }
            TaskPointType::FINISH => {
                if !self.is_valid_finish_type(newtype) {
                    newtype = self.get_default_finish_type();
                }
            }
            TaskPointType::UNORDERED => {}
        }
        newtype
    }

    /// `GetMutatedPointType` mit den Ueberschreibungen von RT, AAT, FAI und MAT.
    pub fn get_mutated_point_type(&self, tp: &OrderedTaskPoint) -> T {
        let oldtype = get_type(tp);
        let mut newtype = oldtype;
        match self.kind() {
            TaskFactoryType::RACING => match oldtype {
                T::AAT_KEYHOLE => newtype = T::CUSTOM_KEYHOLE,
                T::AAT_SEGMENT | T::AAT_ANNULAR_SECTOR | T::MAT_CYLINDER | T::AAT_CYLINDER => {
                    newtype = T::AST_CYLINDER
                }
                _ => {}
            },
            TaskFactoryType::AAT => match oldtype {
                T::CUSTOM_KEYHOLE
                | T::DAEC_KEYHOLE
                | T::BGAFIXEDCOURSE_SECTOR
                | T::BGAENHANCEDOPTION_SECTOR => newtype = self.base_mutated_point_type(tp),
                T::FAI_SECTOR | T::SYMMETRIC_QUADRANT | T::AST_CYLINDER | T::MAT_CYLINDER => {
                    newtype = T::AAT_CYLINDER
                }
                _ => {}
            },
            TaskFactoryType::FAI_GENERAL
            | TaskFactoryType::FAI_TRIANGLE
            | TaskFactoryType::FAI_OR
            | TaskFactoryType::FAI_GOAL => match oldtype {
                T::START_CYLINDER | T::START_BGA => newtype = T::START_SECTOR,
                T::AAT_KEYHOLE
                | T::CUSTOM_KEYHOLE
                | T::DAEC_KEYHOLE
                | T::BGAFIXEDCOURSE_SECTOR
                | T::BGAENHANCEDOPTION_SECTOR
                | T::AAT_ANNULAR_SECTOR
                | T::AAT_SEGMENT
                | T::SYMMETRIC_QUADRANT => newtype = T::FAI_SECTOR,
                T::FINISH_CYLINDER => newtype = T::FINISH_SECTOR,
                T::AAT_CYLINDER | T::MAT_CYLINDER => newtype = T::AST_CYLINDER,
                _ => {}
            },
            TaskFactoryType::MAT => match oldtype {
                T::START_LINE | T::START_BGA | T::START_SECTOR => newtype = T::START_CYLINDER,
                T::FINISH_SECTOR => newtype = T::FINISH_CYLINDER,
                T::CUSTOM_KEYHOLE
                | T::DAEC_KEYHOLE
                | T::BGAFIXEDCOURSE_SECTOR
                | T::BGAENHANCEDOPTION_SECTOR
                | T::FAI_SECTOR
                | T::AST_CYLINDER
                | T::AAT_SEGMENT
                | T::AAT_CYLINDER
                | T::AAT_ANNULAR_SECTOR
                | T::AAT_KEYHOLE
                | T::SYMMETRIC_QUADRANT => newtype = T::MAT_CYLINDER,
                _ => {}
            },
            TaskFactoryType::MIXED | TaskFactoryType::TOURING | TaskFactoryType::COUNT => {
                newtype = self.base_mutated_point_type(tp)
            }
        }
        newtype
    }

    // ---- Positionslogik ----

    pub fn is_position_start(&self, position: u32) -> bool {
        position == 0
    }

    pub fn is_position_intermediate(&self, position: u32) -> bool {
        let c = self.constraints();
        if self.is_position_start(position) {
            return false;
        }
        if position >= c.max_points {
            return false;
        }
        if position + 1 < c.min_points {
            return true;
        }
        if c.is_fixed_size() {
            position + 1 < c.max_points
        } else if self.task.task_size() < c.min_points {
            true
        } else {
            position <= self.task.task_size()
        }
    }

    pub fn is_position_finish(&self, position: u32) -> bool {
        let c = self.constraints();
        if self.is_position_start(position) {
            return false;
        }
        if position + 1 < c.min_points {
            return false;
        }
        if position + 1 > c.max_points {
            return false;
        }
        if c.is_fixed_size() {
            position + 1 == c.max_points
        } else {
            position + 1 >= self.task.task_size()
        }
    }

    pub fn valid_abstract_type(&self, t: LegalAbstractPointType, position: u32) -> bool {
        let is_start = self.is_position_start(position);
        let is_finish = self.is_position_finish(position);
        let is_intermediate = self.is_position_intermediate(position);
        match t {
            LegalAbstractPointType::POINT_START => is_start,
            LegalAbstractPointType::POINT_FINISH => is_finish,
            LegalAbstractPointType::POINT_AST => {
                is_intermediate
                    && (self.is_valid_intermediate_type(T::FAI_SECTOR)
                        || self.is_valid_intermediate_type(T::AST_CYLINDER)
                        || self.is_valid_intermediate_type(T::CUSTOM_KEYHOLE)
                        || self.is_valid_intermediate_type(T::DAEC_KEYHOLE)
                        || self.is_valid_intermediate_type(T::BGAFIXEDCOURSE_SECTOR)
                        || self.is_valid_intermediate_type(T::BGAENHANCEDOPTION_SECTOR))
            }
            LegalAbstractPointType::POINT_AAT => {
                is_intermediate
                    && (self.is_valid_intermediate_type(T::AAT_CYLINDER)
                        || self.is_valid_intermediate_type(T::MAT_CYLINDER)
                        || self.is_valid_intermediate_type(T::AAT_SEGMENT)
                        || self.is_valid_intermediate_type(T::AAT_ANNULAR_SECTOR))
            }
        }
    }

    pub fn is_valid_type(&self, new_tp: &OrderedTaskPoint, position: u32) -> bool {
        match new_tp.get_type() {
            TaskPointType::START => {
                self.valid_abstract_type(LegalAbstractPointType::POINT_START, position)
                    && self.is_valid_start_type(get_type(new_tp))
            }
            TaskPointType::AST => {
                self.valid_abstract_type(LegalAbstractPointType::POINT_AST, position)
                    && self.is_valid_intermediate_type(get_type(new_tp))
            }
            TaskPointType::AAT => {
                self.valid_abstract_type(LegalAbstractPointType::POINT_AAT, position)
                    && self.is_valid_intermediate_type(get_type(new_tp))
            }
            TaskPointType::FINISH => {
                self.valid_abstract_type(LegalAbstractPointType::POINT_FINISH, position)
                    && self.is_valid_finish_type(get_type(new_tp))
            }
            TaskPointType::UNORDERED => unreachable!("unordered Punkt in OrderedTask"),
        }
    }

    pub fn get_valid_intermediate_types(&self, position: u32) -> LegalPointSet {
        if !self.is_position_intermediate(position) {
            return LegalPointSet::default();
        }
        if self.constraints().homogeneous_tps && position > 1 && self.task.task_size() > 1 {
            let t = get_type(self.task.get_point(1));
            if self.is_valid_intermediate_type(t) {
                return LegalPointSet::of(&[t]);
            }
        }
        if self.valid_abstract_type(LegalAbstractPointType::POINT_AAT, position)
            || self.valid_abstract_type(LegalAbstractPointType::POINT_AST, position)
        {
            return intermediate_types(self.kind());
        }
        LegalPointSet::default()
    }

    pub fn get_valid_types(&self, position: u32) -> LegalPointSet {
        let mut v = LegalPointSet::default();
        if self.valid_abstract_type(LegalAbstractPointType::POINT_START, position) {
            v = v.union(start_types(self.kind()));
        }
        v = v.union(self.get_valid_intermediate_types(position));
        if self.valid_abstract_type(LegalAbstractPointType::POINT_FINISH, position) {
            v = v.union(finish_types(self.kind()));
        }
        v
    }

    // ---- Aufgabe aendern ----

    pub fn append(&mut self, new_tp: &OrderedTaskPoint, auto_mutate: bool) -> bool {
        if auto_mutate {
            if self.task.task_size() == 0 {
                if self.is_valid_type(new_tp, self.task.task_size()) {
                    return self.task.append(new_tp);
                }
                let sp = self.create_start(new_tp.get_waypoint_ptr()).unwrap();
                return self.task.append(&sp);
            }

            if self.task.has_finish() {
                let n = self.task.task_size();
                let sp = self
                    .create_intermediate(self.task.get_task_point((n - 1) as usize).get_waypoint_ptr())
                    .unwrap();
                self.task.replace(&sp, n - 1);
            }

            if self.is_valid_type(new_tp, self.task.task_size()) {
                return self.task.append(new_tp);
            }
            let fp = self.create_finish(new_tp.get_waypoint_ptr()).unwrap();
            return self.task.append(&fp);
        }
        self.task.append(new_tp)
    }

    pub fn replace(&mut self, new_tp: &OrderedTaskPoint, position: u32, auto_mutate: bool) -> bool {
        if auto_mutate {
            if self.is_valid_type(new_tp, position) {
                return self.task.replace(new_tp, position);
            }
            let tp = if position == 0 {
                self.create_start(new_tp.get_waypoint_ptr())
            } else if self.is_position_finish(position) && position + 1 == self.task.task_size() {
                self.create_finish(new_tp.get_waypoint_ptr())
            } else {
                self.create_intermediate(new_tp.get_waypoint_ptr())
            };
            return self.task.replace(&tp.unwrap(), position);
        }
        self.task.replace(new_tp, position)
    }

    pub fn insert(&mut self, new_tp: &OrderedTaskPoint, position: u32, auto_mutate: bool) -> bool {
        if position >= self.task.task_size() {
            return self.append(new_tp, auto_mutate);
        }
        if auto_mutate {
            if position == 0 {
                if self.task.has_start() {
                    let sp = self
                        .create_intermediate(self.task.get_task_point(0).get_waypoint_ptr())
                        .unwrap();
                    self.task.replace(&sp, 0);
                }
                if self.is_valid_type(new_tp, 0) {
                    return self.task.insert(new_tp, 0);
                }
                let sp = self.create_start(new_tp.get_waypoint_ptr()).unwrap();
                return self.task.insert(&sp, 0);
            }
            if new_tp.waypoint.is_intermediate_point() {
                return self.task.insert(new_tp, position);
            }
            let ip = self.create_intermediate(new_tp.get_waypoint_ptr()).unwrap();
            return self.task.insert(&ip, position);
        }
        self.task.insert(new_tp, position)
    }

    pub fn remove(&mut self, position: u32, auto_mutate: bool) -> bool {
        if position >= self.task.task_size() {
            return false;
        }
        if auto_mutate {
            if position == 0 {
                if self.task.task_size() == 1 {
                    return self.task.remove(0);
                }
                let sp = self
                    .create_start(self.task.get_task_point(1).get_waypoint_ptr())
                    .unwrap();
                return self.task.remove(0) && self.task.replace(&sp, 0);
            } else if self.is_position_finish(position - 1)
                && position + 1 == self.task.task_size()
            {
                let sp = self
                    .create_finish(
                        self.task
                            .get_task_point((position - 1) as usize)
                            .get_waypoint_ptr(),
                    )
                    .unwrap();
                return self.task.remove(position) && self.task.replace(&sp, position - 1);
            }
            return self.task.remove(position);
        }
        self.task.remove(position)
    }

    pub fn swap(&mut self, position: u32, auto_mutate: bool) -> bool {
        if self.task.task_size() <= 1 {
            return false;
        }
        if position >= self.task.task_size() - 1 {
            return false;
        }
        let orig = self.task.get_task_point((position + 1) as usize).clone();
        if !self.insert(&orig, position, auto_mutate) {
            return false;
        }
        self.remove(position + 2, auto_mutate)
    }

    pub fn relocate(&mut self, position: u32, waypoint: WaypointPtr) -> Rc<OrderedTaskPoint> {
        self.task.relocate(position, waypoint);
        self.task.get_task_point(position as usize).clone()
    }

    pub fn check_add_finish(&mut self) -> bool {
        let n = self.task.task_size();
        if n < 2 {
            return false;
        }
        if self.task.has_finish() {
            return false;
        }
        let fp = self
            .create_finish(self.task.get_point((n - 1) as usize).get_waypoint_ptr())
            .unwrap();
        self.remove(n - 1, false);
        self.append(&fp, false);
        true
    }

    pub fn remove_excess_tps_per_task_type(&mut self) -> bool {
        let mut changed = false;
        let maxtp = self.constraints().max_points;
        while maxtp < self.task.task_size() {
            self.remove(maxtp, false);
            changed = true;
        }
        changed
    }

    pub fn mutate_tps_to_task_type(&mut self) -> bool {
        let mut changed = self.remove_excess_tps_per_task_type();
        let mut i = 0u32;
        while i < self.task.task_size() {
            let tp = self.task.get_point(i as usize).clone();
            let kind = self.task.get_factory_type();
            if !self.is_valid_type(&tp, i)
                || kind == TaskFactoryType::MAT
                || kind == TaskFactoryType::FAI_GENERAL
            {
                let mut newtype = self.get_mutated_point_type(&tp);
                if self.is_position_finish(i) {
                    if !self.is_valid_finish_type(newtype) {
                        newtype = self.get_default_finish_type();
                    }
                    let fp = self.create_mutated_point(&tp, newtype);
                    if self.replace(&fp, i, true) {
                        changed = true;
                    }
                } else if i == 0 {
                    if !self.is_valid_start_type(newtype) {
                        newtype = self.get_default_start_type();
                    }
                    let sp = self.create_mutated_point(&tp, newtype);
                    if self.replace(&sp, i, true) {
                        changed = true;
                    }
                } else {
                    if !self.is_valid_intermediate_type(newtype) {
                        newtype = self.get_default_intermediate_type();
                    }
                    let tpnew = self.create_mutated_point(&tp, newtype);
                    if self.replace(&tpnew, i, true) {
                        changed = true;
                    }
                }
            }
            i += 1;
        }
        changed |= self.mutate_closed_finish_per_task_type();
        changed
    }

    pub fn mutate_closed_finish_per_task_type(&mut self) -> bool {
        let n = self.task.task_size();
        if n < 2 {
            return false;
        }
        if !self.is_position_finish(n - 1) {
            return false;
        }
        let mut changed = false;
        if self.constraints().is_closed && !self.is_closed() {
            let is_finish = self.task.get_point((n - 1) as usize).get_type() == TaskPointType::FINISH;
            if is_finish {
                let fp = self
                    .create_finish(self.task.get_point(0).get_waypoint_ptr())
                    .unwrap();
                self.remove(n - 1, false);
                self.append(&fp, false);
                changed = true;
            }
        }
        changed
    }

    /// `AppendOptionalStart(WaypointPtr)`.
    pub fn append_optional_start_wp(&mut self, wp: WaypointPtr) -> bool {
        let tp = if self.task.task_size() > 0 {
            Some(self.task.get_point(0).clone_point(
                self.task.get_task_behaviour(),
                self.task.get_ordered_task_settings(),
                Some(wp),
            ))
        } else {
            self.create_start(wp)
        };
        match tp {
            None => false,
            Some(tp) => self.task.append_optional_start(&tp),
        }
    }

    /// `AppendOptionalStart(const OrderedTaskPoint &, bool)`.
    pub fn append_optional_start(&mut self, new_tp: &OrderedTaskPoint, auto_mutate: bool) -> bool {
        if auto_mutate && !self.is_valid_type(new_tp, 0) {
            let sp = self.create_start(new_tp.get_waypoint_ptr()).unwrap();
            return self.task.append_optional_start(&sp);
        }
        self.task.append_optional_start(new_tp)
    }

    pub fn update_stats_geometry(&mut self) {
        self.task.update_stats_geometry();
    }

    pub fn update_geometry(&mut self) {
        self.task.update_geometry();
    }

    // ---- Pruefungen ----

    pub fn is_closed(&self) -> bool {
        task_factory::is_closed(self.task.get_points())
    }
    pub fn is_unique(&self) -> bool {
        task_factory::is_unique(self.task.get_points())
    }
    pub fn is_homogeneous(&self) -> bool {
        task_factory::is_homogeneous(self.task.get_points())
    }

    /// `Validate()` der jeweiligen Fabrik.
    pub fn validate(&self) -> TaskValidationErrorSet {
        task_factory::validate(
            self.kind(),
            self.task.get_points(),
            self.task.has_start(),
            self.task.has_finish(),
            &|| crate::shapes::FAITriangleValidator::validate(&*self.task),
        )
    }

    /// `ValidateFAIOZs`.
    pub fn validate_fai_ozs(&self) -> TaskValidationErrorSet {
        let mut valid = true;
        let n = self.task.task_size() as usize;
        let mut i = 0;
        while i < n && valid {
            let tp = self.task.get_point(i);
            let ozsize = get_oz_size(&**tp.oz.borrow());
            match get_type(tp) {
                T::START_BGA | T::START_CYLINDER => valid = false,
                T::START_SECTOR => {
                    if ozsize > 1000.01 {
                        valid = false;
                    }
                }
                T::START_LINE => {
                    if ozsize > 2000.01 {
                        valid = false;
                    }
                }
                T::FAI_SECTOR => {}
                T::AST_CYLINDER => {
                    if ozsize > 500.01 {
                        valid = false;
                    }
                }
                T::CUSTOM_KEYHOLE
                | T::DAEC_KEYHOLE
                | T::BGAFIXEDCOURSE_SECTOR
                | T::BGAENHANCEDOPTION_SECTOR
                | T::MAT_CYLINDER
                | T::AAT_CYLINDER
                | T::AAT_SEGMENT
                | T::AAT_ANNULAR_SECTOR
                | T::AAT_KEYHOLE
                | T::SYMMETRIC_QUADRANT => valid = false,
                T::FINISH_SECTOR => {}
                T::FINISH_LINE => {
                    if ozsize > 2000.01 {
                        valid = false;
                    }
                }
                T::FINISH_CYLINDER | T::COUNT => valid = false,
            }
            i += 1;
        }
        let mut errors = TaskValidationErrorSet::new();
        if !valid {
            errors.set(TaskValidationErrorType::NON_FAI_OZS);
        }
        errors
    }

    /// `ValidateMATOZs`.
    pub fn validate_mat_ozs(&self) -> TaskValidationErrorSet {
        let mut valid = true;
        let n = self.task.task_size() as usize;
        let mut i = 0;
        while i < n && valid {
            let tp = self.task.get_point(i);
            match get_type(tp) {
                T::START_CYLINDER | T::START_LINE | T::START_SECTOR => {}
                T::START_BGA => valid = false,
                T::MAT_CYLINDER => {}
                T::AAT_CYLINDER
                | T::FAI_SECTOR
                | T::AST_CYLINDER
                | T::CUSTOM_KEYHOLE
                | T::DAEC_KEYHOLE
                | T::BGAFIXEDCOURSE_SECTOR
                | T::BGAENHANCEDOPTION_SECTOR
                | T::AAT_SEGMENT
                | T::AAT_ANNULAR_SECTOR
                | T::AAT_KEYHOLE
                | T::FINISH_SECTOR
                | T::SYMMETRIC_QUADRANT => valid = false,
                T::FINISH_LINE | T::FINISH_CYLINDER | T::COUNT => {}
            }
            i += 1;
        }
        let mut errors = TaskValidationErrorSet::new();
        if !valid {
            errors.set(TaskValidationErrorType::NON_MAT_OZS);
        }
        errors
    }
}
