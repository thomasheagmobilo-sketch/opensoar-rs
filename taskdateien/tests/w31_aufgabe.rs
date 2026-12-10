// SPDX-License-Identifier: GPL-2.0-or-later
//! w31: kaputte XCSoar-Aufgaben. Ungueltige Orte laedt das Original im Release klaglos (drv_k2d_tsk), bei einer
//! Laenge von -1e308 haengt es.
use engine_task::task_behaviour::TaskBehaviour;
use engine_task::task_manager::TaskManager;
use engine_task::waypoint::{Waypoint, WaypointPtr};
use engine_task::waypoint_source::WaypointSource;
use geo_core::GeoPoint;
use std::rc::Rc;
use std::sync::mpsc;
use std::time::Duration;
use taskdateien::taskfile::get_task;

struct KeineWegpunkte;

impl WaypointSource for KeineWegpunkte {
    fn get_nearest_landable(&self, _: &GeoPoint, _: f64) -> Option<WaypointPtr> {
        None
    }
    fn visit_within_range(&self, _: &GeoPoint, _: f64, _: &mut dyn FnMut(&WaypointPtr)) {}
    fn get_home(&self) -> Option<WaypointPtr> {
        None
    }
    fn generate_takeoff_point(&self, loc: &GeoPoint, _: f64) -> Waypoint {
        Waypoint::new(*loc)
    }
    fn check_exists_or_append(&self, wp: WaypointPtr) -> WaypointPtr {
        wp
    }
}

fn lade_und_committe(xml: String) {
    let (tx, rx) = mpsc::channel();
    std::thread::spawn(move || {
        let tb = TaskBehaviour::default();
        let geladen = get_task(b"a.tsk", xml.as_bytes(), &tb, None, 0);
        if let Ok(Some(a)) = geladen {
            let mut tm = TaskManager::new(&tb, Rc::new(KeineWegpunkte));
            tm.commit(&a);
            let _ = tm.check_task();
        }
        let _ = tx.send(());
    });
    rx.recv_timeout(Duration::from_secs(5)).expect("Laden haengt oder ist abgebrochen");
}

fn aufgabe(laenge: &str) -> String {
    format!(
        "<Task type=\"RT\"><Point type=\"Start\"><Waypoint name=\"S\"><Location longitude=\"{laenge}\" latitude=\"50.2\"/></Waypoint>\
         <ObservationZone type=\"Line\" length=\"1000\"/></Point><Point type=\"Finish\"><Waypoint name=\"G\">\
         <Location longitude=\"10\" latitude=\"50\"/></Waypoint><ObservationZone type=\"Line\" length=\"1000\"/></Point></Task>"
    )
}

#[test]
fn ort_ohne_attribute() {
    lade_und_committe("<Task ><Point type=\"Start\"><Waypoint name=\"><Location ".into());
}

#[test]
fn laenge_unendlich() {
    lade_und_committe(aufgabe("5e999"));
}

#[test]
fn laenge_riesig() {
    lade_und_committe(aufgabe("-1e308.4"));
}

/// Ein absurder Zonenradius liefert Laengengrade um 1e9 rad: Einzelschritte je Randpunkt dauern dann Minuten.
#[test]
fn zonenradius_riesig() {
    lade_und_committe(aufgabe("10.2").replace(
        "type=\"Line\" length=\"1000\"/></Point></Task>",
        "type=\"Cylinder\" radius=\"9223372036854775807\"/></Point></Task>",
    ));
}
