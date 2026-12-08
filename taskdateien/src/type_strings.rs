// SPDX-License-Identifier: GPL-2.0-or-later
// Übersetzt aus OpenSoar/XCSoar (Copyright The XCSoar Project)

//! Übersetzung von `Task/TypeStrings.cpp`. `gettext` ist hier die Identität (Quelltexte, englisch).

use engine_task::ordered::task_factory_type::TaskFactoryType;
use engine_task::ordered::task_point_factory_type::TaskPointFactoryType;

const TASK_FACTORY_NAMES: [&str; 9] = [
    "FAI badges/records",
    "FAI triangle",
    "FAI out and return",
    "FAI goal",
    "Racing",
    "AAT",
    "Modified area task (MAT)",
    "Mixed",
    "Touring",
];

const TASK_FACTORY_DESCRIPTIONS: [&str; 9] = [
    "FAI rules, allows only FAI start, finish and turn point types, for badges and records.  Enables FAI finish height for final glide calculation.",
    "FAI rules, path from a start to two turn points and return.",
    "FAI rules, path from start to a single turn point and return.",
    "FAI rules, path from start to a goal destination.",
    "Racing task around turn points.  Can also be used for FAI badge and record tasks.  Allows all shapes of observation zones.",
    "Task through assigned areas, minimum task time applies.  Restricted to cylinder and sector observation zones.",
    "Modified area task.  Task with start, finish and at least one predefined 1-mile cylinder.  Pilot can add additional points as needed.  Minimum task time applies.",
    "Racing task with a mix of assigned areas and turn points, minimum task time applies.",
    "Casual touring task, uses start and finish cylinders and FAI sector turn points.",
];

const TP_FACTORY_DESCRIPTIONS: [&str; 19] = [
    "A 90 degree sector with 1km radius. Cross corner edge from inside area to start.",
    "A straight line start gate.  Cross start gate from inside area to start.",
    "A cylinder.  Exit area to start.",
    "A 90 degree sector with 'infinite' length sides.  Cross any edge, scored from corner point.",
    "A keyhole.  Scored from center.",
    "(German rules) Any point within 1/2 km of center or 10km of a 90 degree sector.  Scored from center.",
    "(British rules) Any point within 1/2 km of center or 20km of a 90 degree sector.  Scored from center.",
    "(British rules) Any point within 1/2 km of center or 10km of a 180 degree sector.  Scored from center.",
    "A cylinder.  Any point within area scored from center.",
    "A 1 mile cylinder.  Scored by farthest point reached in area.",
    "A cylinder.  Scored by farthest point reached in area.",
    "A sector that can vary in angle and radius.  Scored by farthest point reached inside area.",
    "A 90 degree sector with 1km radius.  Cross edge to finish.",
    "Cross finish gate line into area to finish.",
    "Enter cylinder to finish.",
    "A 180 degree sector with 5km radius.  Exit area in any direction to start.",
    "A sector that can vary in angle, inner and outer radius.  Scored by farthest point reached inside area.",
    "A symmetric quadrant with a custom radius.",
    "A keyhole.  Scored by farthest point reached in area.",
];

const TP_FACTORY_NAMES: [&str; 19] = [
    "FAI start quadrant",
    "Start line",
    "Start cylinder",
    "FAI quadrant",
    "Keyhole sector",
    "Keyhole sector (DAeC)",
    "BGA Fixed Course sector",
    "BGA Enhanced Option Fixed Course sector",
    "Turn point cylinder",
    "Cylinder with 1 mile radius.",
    "Area cylinder",
    "Area sector",
    "FAI finish quadrant",
    "Finish line",
    "Finish cylinder",
    "BGA start sector",
    "Area sector with inner radius",
    "Symmetric quadrant",
    "Area keyhole",
];

/// `OrderedTaskFactoryName`. `COUNT` ist kein Aufgabentyp (im Original Zugriff ausserhalb des Feldes).
pub fn ordered_task_factory_name(t: TaskFactoryType) -> &'static str {
    TASK_FACTORY_NAMES[t as usize]
}

/// `OrderedTaskFactoryDescription`
pub fn ordered_task_factory_description(t: TaskFactoryType) -> &'static str {
    TASK_FACTORY_DESCRIPTIONS[t as usize]
}

/// `OrderedTaskPointDescription`
pub fn ordered_task_point_description(t: TaskPointFactoryType) -> &'static str {
    TP_FACTORY_DESCRIPTIONS[t as usize]
}

/// `OrderedTaskPointName`
pub fn ordered_task_point_name(t: TaskPointFactoryType) -> &'static str {
    TP_FACTORY_NAMES[t as usize]
}
