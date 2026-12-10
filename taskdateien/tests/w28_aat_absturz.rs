// SPDX-License-Identifier: GPL-2.0-or-later
//! w28: Aufgabe ohne Ziel (Gebiet als letzter Punkt), geladen ueber die portierten Lader.
//!
//! Das C++-Original stuerzt hier ab (`AATIsoline` aus `UpdateIdle`, siehe berichte/w28.md). Der Port weicht
//! bewusst ab: er laesst die Zieloptimierung aus. Diese Tests halten fest, dass nichts mehr in Panik geraet.
use basis_core::TimeStamp;
use engine_glide::AircraftState;
use engine_task::ordered::abstract_task_factory::TaskFactory;
use engine_task::ordered::ordered_task::OrderedTask;
use engine_task::task_behaviour::TaskBehaviour;
use engine_task::task_manager::TaskManager;
use engine_task::task_type::TaskType;
use engine_task::waypoint::{Waypoint, WaypointPtr};
use engine_task::waypoint_source::WaypointSource;
use geo_core::GeoPoint;
use math_core::Angle;
use std::panic::{AssertUnwindSafe, catch_unwind};
use std::rc::Rc;
use taskdateien::default_task::load_default_task_bytes;

struct KeineWegpunkte;

impl WaypointSource for KeineWegpunkte {
    fn get_nearest_landable(&self, _: &GeoPoint, _: f64) -> Option<WaypointPtr> {
        None
    }
    fn visit_within_range(&self, _: &GeoPoint, _: f64, _: &mut dyn FnMut(&WaypointPtr)) {}
    fn get_home(&self) -> Option<WaypointPtr> {
        None
    }
    fn generate_takeoff_point(&self, _: &GeoPoint, _: f64) -> Waypoint {
        unreachable!()
    }
    fn check_exists_or_append(&self, wp: WaypointPtr) -> WaypointPtr {
        wp
    }
}

fn punkt(art: &str, name: &str, lon: &str, radius: u32) -> String {
    format!(
        "<Point type=\"{art}\"><Waypoint name=\"{name}\" altitude=\"100\">\
         <Location longitude=\"{lon}\" latitude=\"50\"/></Waypoint>\
         <ObservationZone type=\"Cylinder\" radius=\"{radius}\"/></Point>"
    )
}

fn start() -> String {
    punkt("Start", "S", "10", 1000)
}
fn gebiet() -> String {
    punkt("Area", "A", "10.5", 5000)
}
fn ziel() -> String {
    punkt("Finish", "F", "11", 1000)
}

fn lade(punkte: &[String]) -> OrderedTask {
    lade_mit("", punkte)
}

fn lade_mit(attribute: &str, punkte: &[String]) -> OrderedTask {
    let xml = format!("<Task type=\"AAT\" {attribute}>{}</Task>", punkte.concat());
    load_default_task_bytes(Some(xml.as_bytes()), &TaskBehaviour::default(), None)
}

fn manager() -> TaskManager {
    TaskManager::new(&TaskBehaviour::default(), Rc::new(KeineWegpunkte))
}

fn zustand(lon: f64, zeit: f64) -> AircraftState {
    let mut s = AircraftState::blank();
    s.location = GeoPoint::new(Angle::degrees(lon), Angle::degrees(50.0));
    s.time = TimeStamp { value: zeit };
    s.altitude = 1500.0;
    s.ground_speed = 30.0;
    s.true_airspeed = 30.0;
    s.flying = true;
    s
}

/// Ruft `update_idle` und liefert die Panikmeldung, falls es eine gab.
fn leerlauf(tm: &mut TaskManager, s: &AircraftState) -> Result<(), String> {
    catch_unwind(AssertUnwindSafe(|| {
        tm.update_idle(s);
    }))
    .map_err(|e| {
        e.downcast_ref::<&str>()
            .map(|m| m.to_string())
            .or_else(|| e.downcast_ref::<String>().cloned())
            .unwrap_or_default()
    })
}

/// Start der App mit `Default.tsk` ohne Ziel (kein `CheckTask` davor), dann Taste "naechster Punkt".
#[test]
fn default_tsk_ohne_ziel_dann_weiterschalten() {
    let aufgabe = lade(&[start(), gebiet()]);
    assert_eq!(aufgabe.task_size(), 2);
    let mut tm = manager();
    tm.commit(&aufgabe);
    assert_eq!(tm.get_mode(), TaskType::ORDERED);
    assert_eq!(tm.get_active_task_point_index(), 0);
    assert!(!tm.check_task(), "die Pruefung meldet den Fehler, wird aber nicht gefragt");
    let s = zustand(10.0, 100.0);
    assert_eq!(leerlauf(&mut tm, &s), Ok(()));
    tm.increment_active_task_point(1);
    assert_eq!(tm.get_active_task_point_index(), 1);
    let r = leerlauf(&mut tm, &s);
    println!("Weiterschalten: {r:?}");
    assert_eq!(r, Ok(()));
}

/// Ereignis `TaskLoad` waehrend eine gueltige Aufgabe auf Punkt 1 laeuft: der Index bleibt stehen.
#[test]
fn laden_ueber_laufende_aufgabe_ohne_tastendruck() {
    let mut tm = manager();
    tm.commit(&lade(&[start(), gebiet(), ziel()]));
    tm.increment_active_task_point(1);
    let s = zustand(10.2, 100.0);
    assert_eq!(leerlauf(&mut tm, &s), Ok(()), "gueltige Aufgabe laeuft");
    tm.commit(&lade(&[start(), gebiet()]));
    assert_eq!(tm.get_active_task_point_index(), 1);
    let r = leerlauf(&mut tm, &s);
    println!("Laden ueber laufende Aufgabe: {r:?}");
    assert_eq!(r, Ok(()));
}

/// Ein Ziel ohne `Location` verwirft der Lader stillschweigend.
#[test]
fn ziel_ohne_ort_wird_verworfen() {
    let kaputt = "<Point type=\"Finish\"><Waypoint name=\"F\"/></Point>".to_string();
    let aufgabe = lade(&[start(), gebiet(), kaputt]);
    assert_eq!(aufgabe.task_size(), 2);
    let mut tm = manager();
    tm.commit(&aufgabe);
    tm.increment_active_task_point(1);
    assert_eq!(leerlauf(&mut tm, &zustand(10.0, 100.0)), Ok(()));
}

/// Im Flug ohne Tastendruck: Ausflug aus dem Startzylinder schaltet auf das Gebiet weiter. Dafuer braucht die
/// Datei `start_requires_arm="0"` (Voreinstellung der AAT-Fabrik: Start muss scharf geschaltet werden).
#[test]
fn startausflug_schaltet_selbst_weiter() {
    let mut tm = manager();
    tm.commit(&lade_mit("start_requires_arm=\"0\"", &[start(), gebiet()]));
    let mut letzter = zustand(10.0, 100.0);
    tm.update(&letzter, &letzter);
    for i in 1..=10 {
        let s = zustand(10.0 + 0.004 * f64::from(i), 100.0 + 10.0 * f64::from(i));
        tm.update(&s, &letzter);
        letzter = s;
        if tm.get_active_task_point_index() == 1 {
            break;
        }
        assert_eq!(leerlauf(&mut tm, &s), Ok(()));
    }
    assert_eq!(tm.get_active_task_point_index(), 1, "kein selbsttaetiges Weiterschalten");
    assert_eq!(leerlauf(&mut tm, &letzter), Ok(()));
}

/// Gegenprobe Editorweg: `CheckAddFinish` macht aus dem letzten Gebiet ein Ziel.
#[test]
fn gegenprobe_check_add_finish() {
    let mut aufgabe = lade(&[start(), gebiet()]);
    assert!(TaskFactory::new(&mut aufgabe).check_add_finish());
    let mut tm = manager();
    tm.commit(&aufgabe);
    tm.increment_active_task_point(1);
    assert_eq!(tm.get_active_task_point_index(), 1);
    assert_eq!(leerlauf(&mut tm, &zustand(10.0, 100.0)), Ok(()));
}

/// Gegenprobe Gebiet als erster Punkt: ohne Startpunkt wird gar nicht optimiert.
#[test]
fn gegenprobe_gebiet_zuerst() {
    let aufgabe = lade(&[gebiet(), ziel()]);
    assert_eq!(aufgabe.task_size(), 2);
    let mut tm = manager();
    tm.commit(&aufgabe);
    assert_eq!(tm.get_active_task_point_index(), 0);
    assert_eq!(leerlauf(&mut tm, &zustand(10.5, 100.0)), Ok(()));
}
