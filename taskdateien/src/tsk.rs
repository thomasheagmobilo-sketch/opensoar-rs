// SPDX-License-Identifier: GPL-2.0-or-later
// Übersetzt aus OpenSoar/XCSoar (Copyright The XCSoar Project)

//! Übersetzung von `Task/Deserialiser.cpp` (LoadTask), `Task/LoadFile.cpp` und
//! `Task/TaskFileXCSoar.cpp` (.tsk, XML).
//! Namen und Kommentare aus der Datei werden als `String` gehalten; nicht-UTF-8-Bytes sind nicht
//! darstellbar (siehe Bericht, NICHT übersetzt).

use dateileser::xml::data_node::{ConstDataNode, ConstDataNodeXml};
use dateileser::xml::parser::parse_file_bytes;
use engine_task::abstract_task::AbstractTask;
use engine_task::observation_zones::{
    AnnularSectorZone, CylinderZone, KeyholeZone, LineSectorZone, ObservationZonePoint, SectorZone,
    SymmetricSectorZone,
};
use engine_task::ordered::abstract_task_factory::TaskFactory;
use engine_task::ordered::ordered_task::OrderedTask;
use engine_task::ordered::settings::OrderedTaskSettings;
use engine_task::ordered::task_factory_type::TaskFactoryType;
use engine_task::points::TaskPointType;
use engine_task::task_behaviour::TaskBehaviour;
use engine_task::waypoint::{Waypoint, WaypointPtr};
use engine_trace_wp::waypoint::task_adapter::WaypointsAdapter;
use geo_core::{AltitudeReference, GeoPoint};
use math_core::Angle;
use std::rc::Rc;

fn deserialise_geo_point(data: &mut GeoPoint, node: &dyn ConstDataNode) {
    node.get_attribute_angle(b"longitude", &mut data.longitude);
    node.get_attribute_angle(b"latitude", &mut data.latitude);
}

fn text(b: &[u8]) -> String {
    String::from_utf8_lossy(b).into_owned()
}

fn deserialise_waypoint(node: &dyn ConstDataNode, waypoints: Option<&WaypointsAdapter>) -> Option<WaypointPtr> {
    let loc_node = node.get_child_named(b"Location")?;
    let mut loc = GeoPoint::invalid();
    deserialise_geo_point(&mut loc, &*loc_node);

    // Wendepunkte brauchen Namen
    let name = node.get_attribute(b"name")?;

    if let Some(wps) = waypoints {
        // Wegpunkt über den Namen suchen
        let found = wps.waypoints().lookup_name(&text(name));
        if let Some(p) = found {
            // gefunden und näher als 10 m am Original
            let d = p.0.borrow().location.distance_s(&loc);
            if d <= 10.0 {
                return Some(wps.to_task_ptr(&p));
            }
        }
        // den nächsten Wegpunkt suchen
        let found = wps.waypoints().get_nearest(&loc, 10.0);
        if let Some(p) = found {
            let d = p.0.borrow().location.distance_s(&loc);
            if d <= 10.0 {
                return Some(wps.to_task_ptr(&p));
            }
        }
    }

    // neuen Wegpunkt aus dem Original erzeugen
    let mut wp = Waypoint::new(loc);
    wp.name = text(name);
    node.get_attribute_u32(b"id", &mut wp.id);
    if let Some(comment) = node.get_attribute(b"comment") {
        wp.comment = text(comment);
    }
    if node.get_attribute_f64(b"altitude", &mut wp.elevation) {
        wp.has_elevation = true;
    }
    Some(Rc::new(wp))
}

fn deserialise_oz(wp: &Waypoint, node: &dyn ConstDataNode, is_turnpoint: bool) -> Option<Box<dyn ObservationZonePoint>> {
    let ty = node.get_attribute(b"type")?;
    let loc = wp.location;
    match ty {
        b"Line" => {
            let mut ls = LineSectorZone::new_default(loc);
            let mut length = 0.0;
            if node.get_attribute_f64(b"length", &mut length) && length > 0.0 {
                ls.set_length(length);
            }
            Some(Box::new(ls))
        }
        b"Cylinder" => {
            let mut ls = CylinderZone::new(loc, 10000.0);
            let mut radius = 0.0;
            if node.get_attribute_f64(b"radius", &mut radius) && radius > 0.0 {
                ls.set_radius(radius);
            }
            Some(Box::new(ls))
        }
        b"MatCylinder" => Some(CylinderZone::create_mat_cylinder_zone(loc)),
        b"Sector" => {
            let mut radius = 0.0;
            let mut inner_radius = 0.0;
            let mut start = Angle::zero();
            let mut end = Angle::zero();
            if node.get_attribute_f64(b"inner_radius", &mut inner_radius) {
                let mut als = AnnularSectorZone::new_default(loc);
                als.set_inner_radius(inner_radius);
                if node.get_attribute_f64(b"radius", &mut radius) && radius > 0.0 {
                    als.set_radius(radius);
                }
                if node.get_attribute_angle(b"start_radial", &mut start) {
                    als.set_start_radial(start);
                }
                if node.get_attribute_angle(b"end_radial", &mut end) {
                    als.set_end_radial(end);
                }
                Some(Box::new(als))
            } else {
                let mut ls = SectorZone::new(loc, 10000.0, Angle::zero(), Angle::full_circle());
                if node.get_attribute_f64(b"radius", &mut radius) && radius > 0.0 {
                    ls.set_radius(radius);
                }
                if node.get_attribute_angle(b"start_radial", &mut start) {
                    ls.set_start_radial(start);
                }
                if node.get_attribute_angle(b"end_radial", &mut end) {
                    ls.set_end_radial(end);
                }
                Some(Box::new(ls))
            }
        }
        b"FAISector" => Some(SymmetricSectorZone::create_fai_sector_zone(loc, is_turnpoint)),
        b"SymmetricQuadrant" => {
            let mut radius = 10000.0;
            node.get_attribute_f64(b"radius", &mut radius);
            Some(Box::new(SymmetricSectorZone::new(loc, radius)))
        }
        b"Keyhole" => Some(KeyholeZone::create_daec_keyhole_zone(loc)),
        b"CustomKeyhole" => {
            let mut radius = 10000.0;
            let mut inner_radius = 500.0;
            let mut angle = Angle::quarter_circle();
            node.get_attribute_f64(b"radius", &mut radius);
            node.get_attribute_f64(b"inner_radius", &mut inner_radius);
            node.get_attribute_angle(b"angle", &mut angle);
            let mut keyhole = KeyholeZone::create_custom_keyhole_zone(loc, radius, angle);
            keyhole.set_inner_radius(inner_radius);
            Some(keyhole)
        }
        b"BGAStartSector" => Some(SymmetricSectorZone::create_bga_start_sector_zone(loc)),
        b"BGAFixedCourse" => Some(KeyholeZone::create_bga_fixed_course_zone(loc)),
        b"BGAEnhancedOption" => Some(KeyholeZone::create_bga_enhanced_option_zone(loc)),
        _ => None,
    }
}

fn deserialise_taskpoint(fact: &mut TaskFactory, node: &dyn ConstDataNode, waypoints: Option<&WaypointsAdapter>) {
    let Some(ty) = node.get_attribute(b"type") else { return };
    let Some(wp_node) = node.get_child_named(b"Waypoint") else { return };
    let Some(wp) = deserialise_waypoint(&*wp_node, waypoints) else { return };

    let mut oz: Option<Box<dyn ObservationZonePoint>> = None;
    if let Some(oz_node) = node.get_child_named(b"ObservationZone") {
        let is_turnpoint = ty == b"Turn" || ty == b"Area";
        oz = deserialise_oz(&wp, &*oz_node, is_turnpoint);
    }

    let pt = match ty {
        b"Start" => match oz {
            Some(oz) => Some(fact.create_start_oz(oz, wp)),
            None => fact.create_start(wp),
        },
        b"OptionalStart" => {
            let pt = match oz {
                Some(oz) => Some(fact.create_start_oz(oz, wp)),
                None => fact.create_start(wp),
            };
            // `*pt`: das Original dereferenziert ohne Prüfung (nullptr nur bei ungültigem Start-Typ)
            fact.append_optional_start(pt.as_deref().expect("create_start lieferte nullptr"), true);
            // nicht vom allgemeinen Code unten anhängen lassen
            None
        }
        b"Turn" => match oz {
            Some(oz) => Some(fact.create_ast_oz(oz, wp)),
            None => fact.create_intermediate(wp),
        },
        b"Area" => match oz {
            Some(oz) => Some(fact.create_aat_oz(oz, wp)),
            None => fact.create_intermediate(wp),
        },
        b"Finish" => match oz {
            Some(oz) => Some(fact.create_finish_oz(oz, wp)),
            None => fact.create_finish(wp),
        },
        _ => None,
    };
    let Some(pt) = pt else { return };

    if pt.get_type() == TaskPointType::AST {
        let mut score_exit = false;
        if node.get_attribute_bool(b"score_exit", &mut score_exit) {
            pt.set_score_exit(score_exit);
        }
    }

    fact.append(&pt, false);
}

fn get_height_ref(node: &dyn ConstDataNode, nodename: &[u8], value: &mut AltitudeReference) -> bool {
    let Some(ty) = node.get_attribute(nodename) else { return false };
    *value = if ty == b"MSL" { AltitudeReference::MSL } else { AltitudeReference::AGL };
    true
}

fn deserialise_settings(data: &mut OrderedTaskSettings, node: &dyn ConstDataNode) {
    // `std::chrono::duration<unsigned>`: ganze Sekunden (ParseInt als unsigned)
    let mut u = 0u32;
    if node.get_attribute_duration_unsigned(b"aat_min_time", &mut u) {
        data.aat_min_time = u as f64;
    }
    node.get_attribute_bool(b"start_requires_arm", &mut data.start_constraints.require_arm);
    node.get_attribute_bool(b"start_score_exit", &mut data.start_constraints.score_exit);
    node.get_attribute_f64(b"start_max_speed", &mut data.start_constraints.max_speed);
    node.get_attribute_u32(b"start_max_height", &mut data.start_constraints.max_height);
    get_height_ref(node, b"start_max_height_ref", &mut data.start_constraints.max_height_ref);
    data.start_constraints.open_time_span =
        node.get_attribute_rough_time_span(b"start_open_time", b"start_close_time");

    node.get_attribute_u32(b"finish_min_height", &mut data.finish_constraints.min_height);
    get_height_ref(node, b"finish_min_height_ref", &mut data.finish_constraints.min_height_ref);
    node.get_attribute_bool(b"fai_finish", &mut data.finish_constraints.fai_finish);
    data.start_constraints.fai_finish = data.finish_constraints.fai_finish;

    if node.get_attribute_duration_unsigned(b"pev_start_wait_time", &mut u) {
        data.start_constraints.pev_start_wait_time = u as f64;
    }
    if node.get_attribute_duration_unsigned(b"pev_start_window", &mut u) {
        data.start_constraints.pev_start_window = u as f64;
    }
}

fn get_task_factory_type(node: &dyn ConstDataNode) -> TaskFactoryType {
    let Some(ty) = node.get_attribute(b"type") else { return TaskFactoryType::FAI_GENERAL };
    match ty {
        b"FAIGeneral" => TaskFactoryType::FAI_GENERAL,
        b"FAITriangle" => TaskFactoryType::FAI_TRIANGLE,
        b"FAIOR" => TaskFactoryType::FAI_OR,
        b"FAIGoal" => TaskFactoryType::FAI_GOAL,
        b"RT" => TaskFactoryType::RACING,
        b"AAT" => TaskFactoryType::AAT,
        b"MAT" => TaskFactoryType::MAT,
        b"Mixed" => TaskFactoryType::MIXED,
        b"Touring" => TaskFactoryType::TOURING,
        _ => TaskFactoryType::FAI_GENERAL,
    }
}

/// `LoadTask(OrderedTask &, const ConstDataNode &, const Waypoints *)`
pub fn load_task_node(task: &mut OrderedTask, node: &dyn ConstDataNode, waypoints: Option<&WaypointsAdapter>) {
    task.clear();
    task.set_factory(get_task_factory_type(node));
    AbstractTask::reset(task);

    let mut beh = task.get_ordered_task_settings().clone();
    deserialise_settings(&mut beh, node);
    task.set_ordered_task_settings(&beh);

    let mut fact = TaskFactory::new(task);
    for i in node.list_children_named(b"Point") {
        deserialise_taskpoint(&mut fact, &*i, waypoints);
    }
}

/// `LoadTask(Path, ...)`: `Err` entspricht einer Ausnahme (Parserfehler, "Invalid task file").
pub fn load_task(
    bytes: &[u8],
    task_behaviour: &TaskBehaviour,
    waypoints: Option<&WaypointsAdapter>,
) -> Result<OrderedTask, String> {
    let xml_root = parse_file_bytes(bytes)?;
    let root = ConstDataNodeXml::new(&xml_root);
    if root.get_name() != b"Task" {
        return Err("Invalid task file".to_string());
    }
    let mut task = OrderedTask::new(task_behaviour);
    load_task_node(&mut task, &root, waypoints);
    Ok(task)
}

/// `TaskFileXCSoar::GetTask`: Ausnahmen werden zu `nullptr` (= `None`)
pub fn xcsoar_get_task(bytes: &[u8], task_behaviour: &TaskBehaviour, waypoints: Option<&WaypointsAdapter>) -> Option<OrderedTask> {
    load_task(bytes, task_behaviour, waypoints).ok()
}
