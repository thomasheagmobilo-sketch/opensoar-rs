// SPDX-License-Identifier: GPL-2.0-or-later
// Übersetzt aus OpenSoar/XCSoar (Copyright The XCSoar Project)

//! Freie Teile der Aufgaben-Fabriken (Engine/Task/Factory): Randbedingungen je
//! Aufgabentyp, `GetType`, `Validate`, `IsClosed/IsUnique/IsHomogeneous`,
//! `UpdateOrderedTaskSettings`. Punkt-Erzeugung, Mutate/Append/Insert/Remove,
//! `ValidateFAIOZs` und `ValidateMATOZs` stehen in `abstract_task_factory.rs`.

use super::ordered_task_point::OrderedTaskPoint;
use super::settings::OrderedTaskSettings;
use super::task_factory_type::TaskFactoryType;
use super::task_point_factory_type::TaskPointFactoryType;
use super::validation_error::{TaskValidationErrorSet, TaskValidationErrorType};
use crate::observation_zones::Shape;
use crate::points::TaskPointType;
use geo_core::AltitudeReference;
use std::rc::Rc;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct TaskFactoryConstraints {
    pub start_requires_arm: bool,
    pub task_scored: bool,
    pub fai_finish: bool,
    pub homogeneous_tps: bool,
    pub is_closed: bool,
    pub min_points: u32,
    pub max_points: u32,
}

impl TaskFactoryConstraints {
    pub const fn is_fixed_size(&self) -> bool {
        self.min_points == self.max_points
    }
}

const fn c(
    task_scored: bool,
    fai_finish: bool,
    homogeneous_tps: bool,
    is_closed: bool,
    start_requires_arm: bool,
    min_points: u32,
    max_points: u32,
) -> TaskFactoryConstraints {
    TaskFactoryConstraints {
        start_requires_arm,
        task_scored,
        fai_finish,
        homogeneous_tps,
        is_closed,
        min_points,
        max_points,
    }
}

/// Randbedingungen der jeweiligen Fabrik (`*TaskFactory::*_constraints`).
pub fn constraints_for(t: TaskFactoryType) -> TaskFactoryConstraints {
    match t {
        TaskFactoryType::MIXED => c(true, false, false, false, true, 2, 10),
        TaskFactoryType::AAT => c(true, false, false, false, true, 2, 13),
        TaskFactoryType::RACING => c(true, false, false, false, false, 2, 30),
        TaskFactoryType::MAT => c(true, false, false, false, false, 2, 30),
        TaskFactoryType::FAI_GENERAL => c(true, true, false, false, false, 2, 13),
        TaskFactoryType::FAI_OR => c(true, true, false, true, false, 3, 3),
        TaskFactoryType::FAI_GOAL => c(true, true, false, false, false, 2, 2),
        TaskFactoryType::FAI_TRIANGLE => c(true, true, false, false, false, 4, 4),
        TaskFactoryType::TOURING | TaskFactoryType::COUNT => c(false, false, true, false, false, 2, 10),
    }
}

/// `AbstractTaskFactory::GetType(const OrderedTaskPoint &)`.
pub fn get_type(point: &OrderedTaskPoint) -> TaskPointFactoryType {
    use TaskPointFactoryType as T;
    let shape = point.oz.borrow().shape();
    match point.get_type() {
        TaskPointType::START => match shape {
            Shape::FAI_SECTOR | Shape::SYMMETRIC_QUADRANT => T::START_SECTOR,
            Shape::LINE => T::START_LINE,
            Shape::CYLINDER
            | Shape::MAT_CYLINDER
            | Shape::SECTOR
            | Shape::DAEC_KEYHOLE
            | Shape::CUSTOM_KEYHOLE
            | Shape::BGAFIXEDCOURSE
            | Shape::BGAENHANCEDOPTION
            | Shape::ANNULAR_SECTOR => T::START_CYLINDER,
            Shape::BGA_START => T::START_BGA,
        },
        TaskPointType::AAT => match shape {
            Shape::SECTOR
            | Shape::FAI_SECTOR
            | Shape::SYMMETRIC_QUADRANT
            | Shape::DAEC_KEYHOLE
            | Shape::BGAFIXEDCOURSE
            | Shape::BGAENHANCEDOPTION
            | Shape::BGA_START
            | Shape::LINE => T::AAT_SEGMENT,
            Shape::ANNULAR_SECTOR => T::AAT_ANNULAR_SECTOR,
            Shape::CYLINDER => T::AAT_CYLINDER,
            Shape::CUSTOM_KEYHOLE => T::AAT_KEYHOLE,
            Shape::MAT_CYLINDER => T::MAT_CYLINDER,
        },
        TaskPointType::AST => match shape {
            Shape::FAI_SECTOR => T::FAI_SECTOR,
            Shape::CUSTOM_KEYHOLE => T::CUSTOM_KEYHOLE,
            Shape::DAEC_KEYHOLE => T::DAEC_KEYHOLE,
            Shape::BGAFIXEDCOURSE => T::BGAFIXEDCOURSE_SECTOR,
            Shape::BGAENHANCEDOPTION => T::BGAENHANCEDOPTION_SECTOR,
            Shape::BGA_START
            | Shape::CYLINDER
            | Shape::MAT_CYLINDER
            | Shape::SECTOR
            | Shape::LINE
            | Shape::ANNULAR_SECTOR => T::AST_CYLINDER,
            Shape::SYMMETRIC_QUADRANT => T::SYMMETRIC_QUADRANT,
        },
        TaskPointType::FINISH => match shape {
            Shape::BGA_START | Shape::FAI_SECTOR | Shape::SYMMETRIC_QUADRANT => T::FINISH_SECTOR,
            Shape::LINE => T::FINISH_LINE,
            Shape::CYLINDER
            | Shape::MAT_CYLINDER
            | Shape::SECTOR
            | Shape::DAEC_KEYHOLE
            | Shape::CUSTOM_KEYHOLE
            | Shape::BGAFIXEDCOURSE
            | Shape::BGAENHANCEDOPTION
            | Shape::ANNULAR_SECTOR => T::FINISH_CYLINDER,
        },
        TaskPointType::UNORDERED => unreachable!("unordered Punkt in OrderedTask"),
    }
}

/// `AbstractTaskFactory::IsClosed`.
pub fn is_closed(points: &[Rc<OrderedTaskPoint>]) -> bool {
    if points.len() < 3 {
        return false;
    }
    let wp_start = points[0].get_waypoint_ptr();
    let wp_finish = points[points.len() - 1].get_waypoint_ptr();
    wp_start.location == wp_finish.location
}

/// `AbstractTaskFactory::IsUnique` (Vergleich der Wegpunkt-Zeiger).
#[allow(clippy::needless_range_loop)] // bitgleich zu C++: Indexschleife wie Original
pub fn is_unique(points: &[Rc<OrderedTaskPoint>]) -> bool {
    let size = points.len();
    for i in 0..size.saturating_sub(1) {
        let wp_0 = points[i].get_waypoint_ptr();
        for j in (i + 1)..size {
            if i == 0 && j + 1 == size {
                // Start darf gleich Ziel sein
            } else {
                let wp_1 = points[j].get_waypoint_ptr();
                if Rc::ptr_eq(&wp_1, &wp_0) {
                    return false;
                }
            }
        }
    }
    true
}

/// `AbstractTaskFactory::IsHomogeneous`.
pub fn is_homogeneous(points: &[Rc<OrderedTaskPoint>]) -> bool {
    let size = points.len();
    let mut valid = true;
    if size > 2 {
        let homogtype = get_type(&points[1]);
        for tp in points.iter().skip(2) {
            if tp.get_type() == TaskPointType::FINISH {
                // Zielpunkt wird nicht geprueft
            } else if get_type(tp) != homogtype {
                valid = false;
                break;
            }
        }
    }
    valid
}

/// `*TaskFactory::Validate`. `triangle_ok` wird nur fuer FAI_TRIANGLE ausgewertet
/// (`FAITriangleValidator::Validate(task)`).
pub fn validate(
    t: TaskFactoryType,
    points: &[Rc<OrderedTaskPoint>],
    has_start: bool,
    has_finish: bool,
    triangle_ok: &dyn Fn() -> bool,
) -> TaskValidationErrorSet {
    let constraints = constraints_for(t);
    let size = points.len() as u32;
    let mut errors = TaskValidationErrorSet::new();

    if size == 0 {
        errors.set(TaskValidationErrorType::EMPTY_TASK);
    }
    if !has_start {
        errors.set(TaskValidationErrorType::NO_VALID_START);
    }
    if !has_finish {
        errors.set(TaskValidationErrorType::NO_VALID_FINISH);
    }
    if constraints.is_closed && !is_closed(points) {
        errors.set(TaskValidationErrorType::TASK_NOT_CLOSED);
    }
    if constraints.is_fixed_size() {
        if size != constraints.max_points {
            errors.set(TaskValidationErrorType::INCORRECT_NUMBER_TURNPOINTS);
        }
    } else {
        if size < constraints.min_points {
            errors.set(TaskValidationErrorType::UNDER_MIN_TURNPOINTS);
        }
        if size > constraints.max_points {
            errors.set(TaskValidationErrorType::EXCEEDS_MAX_TURNPOINTS);
        }
    }
    if constraints.homogeneous_tps && !is_homogeneous(points) {
        errors.set(TaskValidationErrorType::TASK_NOT_HOMOGENEOUS);
    }

    let is_fai_family = matches!(
        t,
        TaskFactoryType::FAI_GENERAL
            | TaskFactoryType::FAI_OR
            | TaskFactoryType::FAI_GOAL
            | TaskFactoryType::FAI_TRIANGLE
    );
    if is_fai_family && !is_unique(points) {
        errors.set(TaskValidationErrorType::TURNPOINTS_NOT_UNIQUE);
    }
    if t == TaskFactoryType::FAI_TRIANGLE && !triangle_ok() {
        errors.set(TaskValidationErrorType::WRONG_SHAPE);
    }
    errors
}

/// `*TaskFactory::UpdateOrderedTaskSettings`.
pub fn update_ordered_task_settings(t: TaskFactoryType, to: &mut OrderedTaskSettings) {
    let constraints = constraints_for(t);
    to.start_constraints.require_arm = constraints.start_requires_arm;
    to.finish_constraints.fai_finish = constraints.fai_finish;

    match t {
        TaskFactoryType::FAI_GENERAL
        | TaskFactoryType::FAI_OR
        | TaskFactoryType::FAI_GOAL
        | TaskFactoryType::FAI_TRIANGLE => {
            to.start_constraints.max_speed = 0.0;
            to.start_constraints.max_height = 0;
            to.start_constraints.max_height_ref = AltitudeReference::AGL;
            to.finish_constraints.min_height = 0;
        }
        TaskFactoryType::TOURING => {
            to.aat_min_time = 0.0;
            to.start_constraints.max_speed = 0.0;
            to.start_constraints.max_height = 0;
            to.start_constraints.max_height_ref = AltitudeReference::AGL;
            to.finish_constraints.min_height = 0;
        }
        _ => {}
    }
}
