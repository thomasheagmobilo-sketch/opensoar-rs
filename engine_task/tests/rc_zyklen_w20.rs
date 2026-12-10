// SPDX-License-Identifier: GPL-2.0-or-later
//! w20: Task-Punkte duerfen sich nicht gegenseitig festhalten (Rc-Zyklen). C++ nutzt rohe
//! Zeiger; ohne Schwach-Verweise leckten Strecke->Ziel und Vorgaenger<->Nachfolger.

use std::rc::Rc;

use engine_task::observation_zones::CylinderZone;
use engine_task::ordered::OrderedTaskPoint;
use engine_task::points::TaskPointType;
use engine_task::{TaskBehaviour, Waypoint};
use geo_core::GeoPoint;
use math_core::Angle;

fn punkt(art: TaskPointType, lon: f64) -> Rc<OrderedTaskPoint> {
    let ort = GeoPoint::new(Angle::degrees(lon), Angle::degrees(50.0));
    let wp = Rc::new(Waypoint::new(ort));
    let tb = TaskBehaviour::default_values();
    OrderedTaskPoint::new(art, Box::new(CylinderZone::new(ort, 500.0)), wp, &tb, false)
}

#[test]
fn einzelner_punkt_wird_freigegeben() {
    let p = punkt(TaskPointType::START, 8.0);
    let w = Rc::downgrade(&p);
    assert_eq!(Rc::strong_count(&p), 1, "Strecke haelt ihr Ziel fest");
    drop(p);
    assert!(w.upgrade().is_none());
}

#[test]
fn kette_wird_freigegeben_und_nachbarn_bleiben_erreichbar() {
    let a = punkt(TaskPointType::START, 8.0);
    let b = punkt(TaskPointType::AST, 8.5);
    let c = punkt(TaskPointType::FINISH, 9.0);
    a.set_neighbours(None, Some(b.clone()));
    b.set_neighbours(Some(a.clone()), Some(c.clone()));
    c.set_neighbours(Some(b.clone()), None);
    assert!(Rc::ptr_eq(&b.get_previous().unwrap(), &a));
    assert!(Rc::ptr_eq(&b.get_next().unwrap(), &c));
    assert!(Rc::ptr_eq(&c.get_previous().unwrap(), &b));
    let w = [Rc::downgrade(&a), Rc::downgrade(&b), Rc::downgrade(&c)];
    drop((a, b, c));
    assert!(w.iter().all(|x| x.upgrade().is_none()), "Zyklus haelt Punkte fest");
}
