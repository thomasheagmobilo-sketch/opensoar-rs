// SPDX-License-Identifier: GPL-2.0-or-later
// Übersetzt aus OpenSoar/XCSoar (Copyright The XCSoar Project)

//! Übersetzung von `Task/Serialiser.cpp` (SaveTask) und `Task/SaveFile.cpp` (.tsk schreiben).
//! Die Datei-Ausgabe (`FileOutputStream`, `Commit`) bleibt beim Aufrufer: `save_task` liefert die Bytes.

use dateileser::xml::data_node::{WritableDataNode, WritableDataNodeXml};
use dateileser::xml::node::XmlNode;
use engine_task::observation_zones::observation_zone::Shape;
use engine_task::observation_zones::{
    AnnularSectorZone, CylinderZone, KeyholeZone, LineSectorZone, ObservationZonePoint, SectorZone,
    SymmetricSectorZone,
};
use engine_task::ordered::ordered_task::OrderedTask;
use engine_task::ordered::settings::OrderedTaskSettings;
use engine_task::ordered::task_factory_type::TaskFactoryType;
use engine_task::ordered::OrderedTaskPoint;
use engine_task::points::TaskPointType;
use engine_task::waypoint::Waypoint;
use geo_core::{AltitudeReference, GeoPoint};

/// `GetName(TaskPointType, bool)`: `UNORDERED` ist im Original `gcc_unreachable()` (hier Panik).
fn point_name(ty: TaskPointType, mode_optional_start: bool) -> &'static [u8] {
    match ty {
        TaskPointType::UNORDERED => unreachable!("UNORDERED hat keinen Namen"),
        TaskPointType::START => {
            if mode_optional_start {
                b"OptionalStart"
            } else {
                b"Start"
            }
        }
        TaskPointType::AST => b"Turn",
        TaskPointType::AAT => b"Area",
        TaskPointType::FINISH => b"Finish",
    }
}

fn serialise_geo_point(node: &mut dyn WritableDataNode, data: &GeoPoint) {
    node.set_attribute_angle(b"longitude", data.longitude);
    node.set_attribute_angle(b"latitude", data.latitude);
}

fn serialise_waypoint(node: &mut dyn WritableDataNode, data: &Waypoint) {
    node.set_attribute(b"name", &data.name);
    node.set_attribute_u32(b"id", data.id.get());
    node.set_attribute(b"comment", &data.comment);
    if data.has_elevation {
        node.set_attribute_f64(b"altitude", data.elevation);
    }
    let mut loc = node.append_child(b"Location");
    serialise_geo_point(&mut *loc, &data.location);
}

fn visit_sector(node: &mut dyn WritableDataNode, data: &SectorZone) {
    node.set_attribute(b"type", b"Sector");
    node.set_attribute_f64(b"radius", data.get_radius());
    node.set_attribute_angle(b"start_radial", data.get_start_radial());
    node.set_attribute_angle(b"end_radial", data.get_end_radial());
}

fn visit_symmetric(node: &mut dyn WritableDataNode, data: &SymmetricSectorZone) {
    node.set_attribute(b"type", b"SymmetricQuadrant");
    node.set_attribute_f64(b"radius", data.get_radius());
    node.set_attribute_angle(b"angle", data.get_sector_angle());
}

fn serialise_oz(node: &mut dyn WritableDataNode, data: &dyn ObservationZonePoint) {
    let any = data.as_any();
    match data.shape() {
        Shape::FAI_SECTOR => node.set_attribute(b"type", b"FAISector"),
        Shape::SECTOR => visit_sector(node, any.downcast_ref::<SectorZone>().expect("Sektor")),
        Shape::LINE => {
            let z = any.downcast_ref::<LineSectorZone>().expect("Linie");
            node.set_attribute(b"type", b"Line");
            node.set_attribute_f64(b"length", z.get_length());
        }
        Shape::MAT_CYLINDER => node.set_attribute(b"type", b"MatCylinder"),
        Shape::CYLINDER => {
            let z = any.downcast_ref::<CylinderZone>().expect("Zylinder");
            node.set_attribute(b"type", b"Cylinder");
            node.set_attribute_f64(b"radius", z.get_radius());
        }
        Shape::CUSTOM_KEYHOLE => {
            let z = any.downcast_ref::<KeyholeZone>().expect("Schluesselloch");
            node.set_attribute(b"type", b"CustomKeyhole");
            node.set_attribute_angle(b"angle", z.get_sector_angle());
            node.set_attribute_f64(b"radius", z.get_radius());
            node.set_attribute_f64(b"inner_radius", z.get_inner_radius());
        }
        Shape::DAEC_KEYHOLE => node.set_attribute(b"type", b"Keyhole"),
        Shape::BGAFIXEDCOURSE => node.set_attribute(b"type", b"BGAFixedCourse"),
        Shape::BGAENHANCEDOPTION => node.set_attribute(b"type", b"BGAEnhancedOption"),
        Shape::BGA_START => node.set_attribute(b"type", b"BGAStartSector"),
        Shape::ANNULAR_SECTOR => {
            let z = any.downcast_ref::<AnnularSectorZone>().expect("Ring");
            node.set_attribute(b"type", b"Sector");
            node.set_attribute_f64(b"radius", z.get_radius());
            node.set_attribute_angle(b"start_radial", z.get_start_radial());
            node.set_attribute_angle(b"end_radial", z.get_end_radial());
            node.set_attribute_f64(b"inner_radius", z.get_inner_radius());
        }
        Shape::SYMMETRIC_QUADRANT => {
            visit_symmetric(node, any.downcast_ref::<SymmetricSectorZone>().expect("symmetrisch"))
        }
    }
}

fn serialise_point_named(node: &mut dyn WritableDataNode, data: &OrderedTaskPoint, name: &[u8]) {
    let mut child = node.append_child(b"Point");
    child.set_attribute(b"type", name);

    {
        let mut wp = child.append_child(b"Waypoint");
        serialise_waypoint(&mut *wp, &data.get_waypoint_ptr());
    }
    {
        let mut oz = child.append_child(b"ObservationZone");
        data.with_oz(|z| serialise_oz(&mut *oz, z));
    }

    if data.get_type() == TaskPointType::AST && data.get_score_exit() {
        child.set_attribute_bool(b"score_exit", true);
    }
}

fn serialise_point(node: &mut dyn WritableDataNode, tp: &OrderedTaskPoint, mode_optional_start: bool) {
    serialise_point_named(node, tp, point_name(tp.get_type(), mode_optional_start));
}

/// `GetHeightRef`: STD ist "not applicable" (nullptr), das Attribut entfällt dann (im Original
/// wäre `SetAttribute(name, nullptr)` undefiniert; über die Deserialisierung nicht erreichbar).
fn height_ref(r: AltitudeReference) -> Option<&'static [u8]> {
    match r {
        AltitudeReference::AGL => Some(b"AGL"),
        AltitudeReference::MSL => Some(b"MSL"),
        AltitudeReference::STD => None,
    }
}

fn task_factory_type_name(t: TaskFactoryType) -> &'static [u8] {
    match t {
        TaskFactoryType::FAI_GENERAL => b"FAIGeneral",
        TaskFactoryType::FAI_TRIANGLE => b"FAITriangle",
        TaskFactoryType::FAI_OR => b"FAIOR",
        TaskFactoryType::FAI_GOAL => b"FAIGoal",
        TaskFactoryType::RACING => b"RT",
        TaskFactoryType::AAT => b"AAT",
        TaskFactoryType::MAT => b"MAT",
        TaskFactoryType::MIXED => b"Mixed",
        TaskFactoryType::TOURING => b"Touring",
        TaskFactoryType::COUNT => unreachable!("COUNT ist kein Aufgabentyp"),
    }
}

fn serialise_settings(node: &mut dyn WritableDataNode, data: &OrderedTaskSettings) {
    let sc = &data.start_constraints;
    let fc = &data.finish_constraints;
    // `std::chrono::duration<unsigned>`: ganze Sekunden
    node.set_attribute_duration_unsigned(b"aat_min_time", data.aat_min_time as u32);
    node.set_attribute_bool(b"start_requires_arm", sc.require_arm);
    node.set_attribute_bool(b"start_score_exit", sc.score_exit);
    node.set_attribute_f64(b"start_max_speed", sc.max_speed);
    node.set_attribute_u32(b"start_max_height", sc.max_height);
    if let Some(r) = height_ref(sc.max_height_ref) {
        node.set_attribute(b"start_max_height_ref", r);
    }
    node.set_attribute_rough_time(b"start_open_time", sc.open_time_span.start);
    node.set_attribute_rough_time(b"start_close_time", sc.open_time_span.end);
    node.set_attribute_u32(b"finish_min_height", fc.min_height);
    if let Some(r) = height_ref(fc.min_height_ref) {
        node.set_attribute(b"finish_min_height_ref", r);
    }
    node.set_attribute_bool(b"fai_finish", fc.fai_finish);
    node.set_attribute_duration_unsigned(b"pev_start_wait_time", sc.pev_start_wait_time as u32);
    node.set_attribute_duration_unsigned(b"pev_start_window", sc.pev_start_window as u32);
}

/// `SaveTask(WritableDataNode &, const OrderedTask &)`
pub fn save_task_node(node: &mut dyn WritableDataNode, task: &OrderedTask) {
    node.set_attribute(b"type", task_factory_type_name(task.get_factory_type()));
    serialise_settings(node, task.get_ordered_task_settings());

    for tp in task.get_points() {
        serialise_point(node, tp, false);
    }
    for tp in task.get_optional_start_points() {
        serialise_point(node, tp, true);
    }
}

/// `SaveTask(Path, const OrderedTask &)` ohne Datei: der Inhalt der .tsk-Datei (XML, eingerückt).
pub fn save_task(task: &OrderedTask) -> Vec<u8> {
    let mut root = XmlNode::create_root(b"Task");
    {
        let mut w = WritableDataNodeXml::new(&mut root);
        save_task_node(&mut w, task);
    }
    let mut out = Vec::new();
    root.serialise(&mut out, true);
    out
}

/// `SaveTask(Path, const OrderedTask &)` aus `Task/SaveFile.cpp`: schreibt die .tsk-Datei.
pub fn save_task_file(path: &std::path::Path, task: &OrderedTask) -> std::io::Result<()> {
    std::fs::write(path, save_task(task))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::tsk::load_task;
    use engine_task::task_behaviour::TaskBehaviour;

    const XML: &[u8] = b"<?xml version=\"1.0\" encoding=\"utf-8\"?>\n<Task type=\"RT\">\n\
<Point type=\"Start\"><Waypoint name=\"A\" comment=\"\"><Location longitude=\"7\" latitude=\"50\"/></Waypoint><ObservationZone type=\"Line\" length=\"1000\"/></Point>\n\
<Point type=\"Turn\" score_exit=\"1\"><Waypoint name=\"B\" comment=\"\"><Location longitude=\"7.5\" latitude=\"50.5\"/></Waypoint><ObservationZone type=\"Cylinder\" radius=\"500\"/></Point>\n\
<Point type=\"Finish\"><Waypoint name=\"C\" comment=\"\"><Location longitude=\"7\" latitude=\"50\"/></Waypoint><ObservationZone type=\"Cylinder\" radius=\"3000\"/></Point>\n</Task>\n";

    fn contains(h: &[u8], n: &[u8]) -> bool {
        h.windows(n.len()).any(|w| w == n)
    }

    #[test]
    fn score_exit_nur_bei_wendepunkt() {
        let task = load_task(XML, &TaskBehaviour::default(), None).unwrap();
        let pts = task.get_points();
        assert_eq!(pts.len(), 3);
        // das Laden setzt score_exit nur an Wendepunkten; hier zusaetzlich direkt am Start gesetzt
        pts[0].set_score_exit(true);
        let out = save_task(&task);
        assert_eq!(out.windows(12).filter(|w| *w == b" score_exit=").count(), 1, "{}", String::from_utf8_lossy(&out));
        assert!(contains(&out, b" score_exit=\"1\""));
    }

    #[test]
    fn hoehenbezug_std_entfaellt() {
        assert_eq!(height_ref(AltitudeReference::AGL), Some(&b"AGL"[..]));
        assert_eq!(height_ref(AltitudeReference::MSL), Some(&b"MSL"[..]));
        assert_eq!(height_ref(AltitudeReference::STD), None);
    }

    #[test]
    #[should_panic]
    fn unordered_hat_keinen_namen() {
        point_name(TaskPointType::UNORDERED, false);
    }

    #[test]
    #[should_panic]
    fn count_ist_kein_aufgabentyp() {
        task_factory_type_name(TaskFactoryType::COUNT);
    }

    #[test]
    fn datei_schreiben() {
        let task = load_task(XML, &TaskBehaviour::default(), None).unwrap();
        let p = std::env::temp_dir().join(format!("k16_save_{}.tsk", std::process::id()));
        save_task_file(&p, &task).unwrap();
        assert_eq!(std::fs::read(&p).unwrap(), save_task(&task));
        std::fs::remove_file(&p).unwrap();
        assert!(save_task_file(std::path::Path::new("/nicht/da/x.tsk"), &task).is_err());
    }
}
