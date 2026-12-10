// SPDX-License-Identifier: GPL-2.0-or-later
//! w31: Mutanten durch die Aufgabenlader, danach wird die Aufgabe wie in der App benutzt.
#[path = "../../fuzz_w31/mutator.rs"]
mod mutator;

use basis_core::TimeStamp;
use engine_glide::{AircraftState, GlidePolar};
use engine_task::ordered::ordered_task::OrderedTask;
use engine_task::task_behaviour::TaskBehaviour;
use engine_task::task_manager::TaskManager;
use engine_task::waypoint::{Waypoint, WaypointPtr};
use engine_task::waypoint_source::WaypointSource;
use geo_core::GeoPoint;
use math_core::Angle;
use std::rc::Rc;
use taskdateien::taskfile::{get_list, get_task};

struct KeineWegpunkte;

impl WaypointSource for KeineWegpunkte {
    fn get_nearest_landable(&self, _: &GeoPoint, _: f64) -> Option<WaypointPtr> {
        None
    }
    fn visit_within_range(&self, _: &GeoPoint, _: f64, _: &mut dyn FnMut(&WaypointPtr)) {}
    fn get_home(&self) -> Option<WaypointPtr> {
        None
    }
    fn generate_takeoff_point(&self, loc: &GeoPoint, alt: f64) -> Waypoint {
        let mut w = Waypoint::new(*loc);
        w.elevation = alt;
        w.has_elevation = true;
        w
    }
    fn check_exists_or_append(&self, wp: WaypointPtr) -> WaypointPtr {
        wp
    }
}

fn zustand(ort: GeoPoint, zeit: f64, hoehe: f64) -> AircraftState {
    let mut s = AircraftState::blank();
    s.location = ort;
    s.time = TimeStamp { value: zeit };
    s.altitude = hoehe;
    s.ground_speed = 30.0;
    s.true_airspeed = 30.0;
    s.flying = true;
    s
}

fn benutze(aufgabe: &OrderedTask) {
    let tb = TaskBehaviour::default();
    let mut tm = TaskManager::new(&tb, Rc::new(KeineWegpunkte));
    tm.set_glide_polar(&GlidePolar::new(1.0, 1.0, 1.0));
    tm.commit(aufgabe);
    let _ = tm.check_task();
    let n = aufgabe.task_size().min(12) as usize;
    let mut orte: Vec<GeoPoint> = (0..n).map(|i| tm.get_location_target(i as u32)).collect();
    orte.retain(GeoPoint::is_valid);
    if orte.is_empty() {
        orte.push(GeoPoint::new(Angle::degrees(10.0), Angle::degrees(50.0)));
    }
    let mut letzter = zustand(orte[0], 36000.0, 1500.0);
    let mut zeit = 36000.0;
    tm.update(&letzter, &letzter);
    tm.update_idle(&letzter);
    for (i, ziel) in orte.iter().enumerate() {
        for (dl, dh) in [(-0.02, 1500.0), (0.0, 800.0), (0.03, 2500.0)] {
            zeit += 300.0;
            let mut ort = *ziel;
            ort.longitude += Angle::degrees(dl);
            let s = zustand(ort, zeit, dh);
            tm.update(&s, &letzter);
            tm.update_idle(&s);
            letzter = s;
        }
        if i % 2 == 0 {
            tm.set_target(i as u32 + 1, orte[0], false);
            tm.target_lock(i as u32, true);
        }
        tm.increment_active_task_point(1);
        tm.update_idle(&letzter);
        tm.update_auto_mc(&letzter, 1.0);
    }
    tm.increment_active_task_point(-1);
    tm.set_active_task_point(u32::MAX);
    tm.abort();
    tm.update(&letzter, &letzter);
    tm.update_idle(&letzter);
    tm.resume();
    tm.update(&letzter, &letzter);
    tm.reset_task();
    tm.update_idle(&letzter);
    let kopie = tm.clone_ordered(&tb);
    let _ = taskdateien::tsk_schreiber::save_task(&kopie);
}

fn lade(pfad: &[u8], d: &[u8]) -> bool {
    let tb = TaskBehaviour::default();
    let mut an = false;
    let liste = get_list(pfad, d).ok().flatten().map_or(0, |l| l.len());
    for i in 0..liste.clamp(1, 3) {
        if let Ok(Some(a)) = get_task(pfad, d, &tb, None, i as u32)
            && a.task_size() > 0
        {
            an = true;
            benutze(&a);
        }
    }
    an
}

fn tsk(d: &[u8]) -> bool {
    lade(b"a.tsk", d)
}
fn cup(d: &[u8]) -> bool {
    lade(b"a.cup", d)
}
fn igc(d: &[u8]) -> bool {
    lade(b"a.igc", d)
}
fn xctsk(d: &[u8]) -> bool {
    lade(b"a.xctsk", d)
}

const TSK_AAT: &[u8] = br#"<Task type="AAT" aat_min_time="10800" start_requires_arm="0" start_max_speed="50" start_max_height="1000" start_max_height_ref="AGL" finish_min_height="300" fai_finish="0" start_open_time="36000" start_close_time="50000">
<Point type="Start"><Waypoint name="S" altitude="100" id="1" comment="c"><Location longitude="10" latitude="50"/></Waypoint><ObservationZone type="Line" length="2000"/></Point>
<Point type="OptionalStart"><Waypoint name="O" altitude="100"><Location longitude="10.1" latitude="50"/></Waypoint><ObservationZone type="Cylinder" radius="1000"/></Point>
<Point type="Area"><Waypoint name="A" altitude="100"><Location longitude="10.5" latitude="50.2"/></Waypoint><ObservationZone type="Sector" radius="9000" start_radial="10" end_radial="200" inner_radius="100"/></Point>
<Point type="Area"><Waypoint name="B" altitude="100"><Location longitude="10.8" latitude="50.1"/></Waypoint><ObservationZone type="Cylinder" radius="5000"/></Point>
<Point type="Finish"><Waypoint name="F" altitude="100"><Location longitude="11" latitude="50"/></Waypoint><ObservationZone type="Cylinder" radius="1000"/></Point>
</Task>"#;

const TSK_RT: &[u8] = br#"<Task type="RT">
<Point type="Start"><Waypoint name="S"><Location longitude="10" latitude="50"/></Waypoint><ObservationZone type="StartSector"/></Point>
<Point type="Turn"><Waypoint name="A"><Location longitude="10.4" latitude="50.2"/></Waypoint><ObservationZone type="FAISector"/></Point>
<Point type="Turn"><Waypoint name="B"><Location longitude="10.6" latitude="50.4"/></Waypoint><ObservationZone type="Keyhole" radius="10000" inner_radius="500"/></Point>
<Point type="Turn"><Waypoint name="C"><Location longitude="10.6" latitude="50.1"/></Waypoint><ObservationZone type="SymmetricQuadrant" radius="3000"/></Point>
<Point type="Turn"><Waypoint name="D"><Location longitude="10.2" latitude="50.1"/></Waypoint><ObservationZone type="MatCylinder"/></Point>
<Point type="Finish"><Waypoint name="S"><Location longitude="10" latitude="50"/></Waypoint><ObservationZone type="Line" length="1000"/></Point>
</Task>"#;

const CUP: &[u8] = b"name,code,country,lat,lon,elev,style,rwdir,rwlen,freq,desc\r\n\
\"S\",S,DE,5000.000N,01000.000E,100m,1,,,,\r\n\
\"A\",A,DE,5012.000N,01030.000E,500ft,1,,,,\r\n\
\"B\",B,DE,5006.000N,01048.000E,100m,1,,,,\r\n\
\"F\",F,DE,5000.000N,01100.000E,100m,2,090,800m,123.500,x\r\n\
-----Related Tasks-----\r\n\
\"T\",\"???\",\"S\",\"A\",\"B\",\"F\",\"???\"\r\n\
Options,NoStart=12:00:00,TaskTime=03:00:00,WpDis=True,NearDis=0.5km,NearAlt=200.0m,MinDis=False,RandomOrder=False,MaxPts=2\r\n\
ObsZone=0,Style=2,R1=3000m,A1=45,R2=500m,A2=180,A12=0.0,Line=1\r\n\
ObsZone=1,Style=1,R1=10000m,A1=45,AAT=1\r\n\
ObsZone=2,Style=0,R1=500m,A1=45,R2=10000m,A2=45\r\n\
ObsZone=3,Style=3,R1=1000m,A1=180\r\n\
STARTS=\"S\",\"A\"\r\n";

const IGC: &[u8] = b"AXXX001\r\nHFDTE010120\r\nC0101201200000101200001032Task\r\nC5000000N01000000ETakeoff\r\n\
C5000000N01000000EStart\r\nC5012000N01030000EA\r\nC5006000N01048000EB\r\nC5012000N01010000EC\r\n\
C5000000N01100000EFinish\r\nC5000000N01100000ELanding\r\nB1200005000000N01000000EA0010000100\r\n";

const XCTSK: &[u8] = br#"{"taskType":"CLASSIC","version":2,"t":[{"z":"_c`|@_sdpHgEozD","n":"S"},{"z":"_xa_A_ukqHgEo}@","n":"A"},{"z":"_|oaA_sdpHgE_|B","n":"B"},{"z":"_mcbA_sdpHgEg^","n":"G"}],"e":0}"#;

#[test]
fn w31_tsk() {
    let w = [
        "<Point type=\"Area\">", "</Point>", "<Task type=\"AAT\">", "</Task>", "type=\"Start\"", "type=\"Finish\"",
        "type=\"Turn\"", "type=\"OptionalStart\"", "Mixed", "FAIGeneral", "Touring", "MAT", "RT", "FAITriangle",
        "FAIOR", "FAIGoal", "<ObservationZone type=\"", "Sector", "AnnularSector", "BGAFixedCourse",
        "BGAEnhancedOption", "BGAStartSector", "radius=\"0\"", "length=\"0\"", "<Location/>", "&#0;", "<!--", "<![CDATA[",
        "aat_min_time=\"1\"", "fai_finish=\"1\"", "pev_start=\"1\"", "score_exit=\"1\"",
    ];
    mutator::fuzz("tsk", tsk, &[TSK_AAT, TSK_RT], &w, 1500, 10);
}

#[test]
fn w31_cup() {
    let w = [
        "\"???\"", ",", "\"", "-----Related Tasks-----", "Options,", "ObsZone=", "Style=", "R1=", "A1=", "R2=", "A2=",
        "A12=", "Line=1", "AAT=1", "STARTS=", "WpDis=False", "TaskTime=", "NoStart=", "\"S\"", "\"X\"", "\r\n", "km",
        "ml", "nm",
    ];
    mutator::fuzz("cup_aufgabe", cup, &[CUP], &w, 1500, 10);
}

#[test]
fn w31_igc() {
    let w = ["C", "\r\nC5000000N01000000EX", "\r\nC0000000N00000000E", "HFDTE", "B", "N", "S", "W", "E"];
    mutator::fuzz("igc_aufgabe", igc, &[IGC], &w, 1500, 10);
}

#[test]
fn w31_xctsk() {
    let w = [
        "{", "}", "[", "]", ",", "\"z\":\"\",", "\"n\":\"\",", "\"t\":[]", "null", "true", "\"\\u0000\"", "\\ud800",
        "1e999", "~~~~~~~", "??????", "_sdpH", "{\"z\":\"????\",\"n\":\"x\"}",
    ];
    mutator::fuzz("xctsk", xctsk, &[XCTSK], &w, 1500, 3);
}
