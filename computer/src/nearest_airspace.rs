// SPDX-License-Identifier: GPL-2.0-or-later
// Übersetzt aus OpenSoar/XCSoar (Copyright The XCSoar Project)

//! Airspace/NearestAirspace.{hpp,cpp}. ProtectedAirspaceWarningManager (Mutex/Lease) entfällt: der Warnmanager
//! kommt als `Option<&AirspaceWarningManager>` (None = Rückfall auf `AbstractAirspace::is_active`).

use engine_airspace::predicate::{AirspacePredicateHeightRange, OutsideAirspacePredicate};
use engine_airspace::warning_manager::AirspaceWarningManager;
use engine_airspace::{AirspacePtr, Airspaces};
use engine_glide::AltitudeState;
use geo_core::{AGeoPoint, GeoPoint};
use luftraumleser::predicates::active_airspace_predicate;

use crate::state::{DerivedInfo, MoreData};

/// NearestAirspace: `distance` ist nur bei `is_defined()` belegt (im Original sonst uninitialisiert).
#[derive(Clone, Default)]
pub struct NearestAirspace {
    pub airspace: Option<AirspacePtr>,
    /// Horizontale oder vertikale Entfernung [m], je nach Aufruf.
    pub distance: f64,
}

impl NearestAirspace {
    pub fn new(airspace: AirspacePtr, distance: f64) -> Self {
        Self { airspace: Some(airspace), distance }
    }

    pub fn is_defined(&self) -> bool {
        self.airspace.is_some()
    }

    /// Findet den nächsten aktiven Luftraum, in dem man nicht ist, im 50-m-Höhenband (falls Höhe bekannt).
    pub fn find_horizontal(basic: &MoreData, airspace_warnings: Option<&AirspaceWarningManager>, airspace_database: &Airspaces) -> Self {
        if !basic.location_available.is_valid() {
            /* can't check for airspaces without a GPS fix */
            return Self::default();
        }
        let outside = OutsideAirspacePredicate::new(AGeoPoint::new(basic.info.location, 0.0));
        let range = basic.nav_altitude_available().then(|| {
            /* hard-coded margin of 50m (for now) */
            AirspacePredicateHeightRange::new(basic.nav_altitude - 50.0, basic.nav_altitude + 50.0)
        });
        let pred = |a: &AirspacePtr| {
            active_airspace_predicate(airspace_warnings, a)
                && outside.call(&a.borrow())
                && range.as_ref().is_none_or(|r| r.call(&a.borrow()))
        };
        find_horizontal(&basic.info.location, airspace_database, pred)
    }

    pub fn find_vertical(
        basic: &MoreData,
        calculated: &DerivedInfo,
        airspace_warnings: Option<&AirspaceWarningManager>,
        airspace_database: &Airspaces,
    ) -> Self {
        if !basic.location_available.is_valid()
            || (!basic.baro_altitude_available.is_valid() && !basic.gps_altitude_available.is_valid())
        {
            /* can't check for airspaces without a GPS fix and altitude value */
            return Self::default();
        }
        let altitude = AltitudeState {
            altitude: basic.nav_altitude,
            working_band_fraction: 0.0,
            altitude_agl: calculated.terrain.altitude_agl,
        };
        let mut nearest: Option<AirspacePtr> = None;
        let mut nearest_delta = 100000.0_f64;
        for i in airspace_database.query_inside(&basic.info.location) {
            let airspace = i.get_airspace_ptr();
            if !active_airspace_predicate(airspace_warnings, &airspace) {
                continue;
            }
            /* check delta below */
            let base = airspace.borrow().get_base().get_altitude(&altitude);
            let base_delta = base - altitude.altitude;
            if base_delta >= 0.0 && base_delta < nearest_delta.abs() {
                nearest = Some(airspace.clone());
                nearest_delta = base_delta;
            }
            /* check delta above */
            let top = airspace.borrow().get_top().get_altitude(&altitude);
            let top_delta = altitude.altitude - top;
            if top_delta >= 0.0 && top_delta < nearest_delta.abs() {
                nearest = Some(airspace.clone());
                nearest_delta = -top_delta;
            }
        }
        match nearest {
            Some(a) => Self::new(a, nearest_delta),
            None => Self::default(),
        }
    }
}

/// FindHorizontal (statisch): FindMinimum über 30 km mit CompareNearestAirspace (`!b.IsDefined() || a.distance < b.distance`).
/// Das Prädikat bekommt hier den AirspacePtr (der Warnmanager sucht über den Zeiger).
fn find_horizontal(location: &GeoPoint, db: &Airspaces, predicate: impl Fn(&AirspacePtr) -> bool) -> NearestAirspace {
    let projection = db.get_projection();
    let mut minimum = NearestAirspace::default();
    for i in db.query_within_range(location, 30000.0) {
        let aa = i.get_airspace_ptr();
        if !predicate(&aa) {
            continue;
        }
        let closest = aa.borrow().closest_point(location, projection);
        let result = NearestAirspace::new(aa, closest.distance_s(location));
        if !minimum.is_defined() || result.distance < minimum.distance {
            minimum = result;
        }
    }
    minimum
}

#[cfg(test)]
mod tests {
    use super::*;
    use basis_core::TimeStamp;
    use engine_airspace::abstract_airspace::AbstractAirspace;
    use engine_airspace::altitude::AirspaceAltitude;
    use engine_airspace::class::AirspaceClass;
    use geo_core::AltitudeReference;
    use math_core::Angle;
    use std::cell::RefCell;
    use std::rc::Rc;

    fn gp(lon: f64, lat: f64) -> GeoPoint {
        GeoPoint::new(Angle::native(lon), Angle::native(lat))
    }

    fn msl(alt: f64) -> AirspaceAltitude {
        AirspaceAltitude { reference: AltitudeReference::MSL, altitude: alt, flight_level: 0.0, altitude_above_terrain: 0.0 }
    }

    fn circle(c: GeoPoint, r: f64, base: f64, top: f64) -> AirspacePtr {
        let mut a = AbstractAirspace::new_circle(c, r);
        a.set_properties("T".to_string(), AirspaceClass::from_u8(1).unwrap(), AirspaceClass::from_u8(1).unwrap(), msl(base), msl(top));
        Rc::new(RefCell::new(a))
    }

    fn db(list: &[AirspacePtr]) -> Airspaces {
        let mut d = Airspaces::new();
        for a in list {
            d.add(a.clone());
        }
        d.optimise();
        d
    }

    fn basic(loc: GeoPoint, alt: Option<f64>) -> MoreData {
        let mut b = MoreData::zeroed();
        b.info.location = loc;
        b.location_available.update(TimeStamp::new(1.0));
        if let Some(a) = alt {
            b.baro_altitude_available.update(TimeStamp::new(1.0));
            b.nav_altitude = a;
        }
        b
    }

    #[test]
    fn leere_datenbank_und_kein_fix() {
        let d = db(&[]);
        let b = basic(gp(0.1, 0.8), Some(1000.0));
        assert!(!NearestAirspace::find_horizontal(&b, None, &d).is_defined());
        assert!(!NearestAirspace::find_vertical(&b, &DerivedInfo::zeroed(), None, &d).is_defined());
        let mut nofix = b.clone();
        nofix.location_available = Default::default();
        let d = db(&[circle(gp(0.1, 0.8), 1000.0, 0.0, 5000.0)]);
        assert!(!NearestAirspace::find_horizontal(&nofix, None, &d).is_defined());
        assert!(!NearestAirspace::find_vertical(&nofix, &DerivedInfo::zeroed(), None, &d).is_defined());
    }

    #[test]
    fn horizontal_naechster_und_gleichstand_erster() {
        let a1 = circle(gp(0.1, 0.8), 1000.0, 0.0, 5000.0);
        let a2 = circle(gp(0.1, 0.8 + 0.001), 1000.0, 0.0, 5000.0);
        let d = db(&[a1.clone(), a2.clone()]);
        let b = basic(gp(0.1, 0.8 - 0.0045), Some(1000.0));
        let r = NearestAirspace::find_horizontal(&b, None, &d);
        assert!(r.is_defined());
        assert!(Rc::ptr_eq(r.airspace.as_ref().unwrap(), &a1));
        assert!(r.distance > 0.0);
        /* Luftraum, in dem man sitzt, zählt nicht (OutsideAirspacePredicate) */
        let inside = basic(gp(0.1, 0.8), Some(1000.0));
        let r = NearestAirspace::find_horizontal(&inside, None, &db(std::slice::from_ref(&a1)));
        assert!(!r.is_defined());
    }

    #[test]
    fn horizontal_hoehenband_50m() {
        let a = circle(gp(0.1, 0.8), 1000.0, 3000.0, 5000.0);
        let d = db(&[a]);
        let b = basic(gp(0.1, 0.8 - 0.0045), Some(1000.0));
        assert!(!NearestAirspace::find_horizontal(&b, None, &d).is_defined());
        let b = basic(gp(0.1, 0.8 - 0.0045), Some(2950.0));
        assert!(NearestAirspace::find_horizontal(&b, None, &d).is_defined());
        /* ohne Höhe zählt das Band nicht */
        let b = basic(gp(0.1, 0.8 - 0.0045), None);
        assert!(NearestAirspace::find_horizontal(&b, None, &d).is_defined());
    }

    #[test]
    fn vertikal_unterkante_oberkante() {
        let a = circle(gp(0.1, 0.8), 1000.0, 2000.0, 4000.0);
        let d = db(std::slice::from_ref(&a));
        let calc = DerivedInfo::zeroed();
        let r = NearestAirspace::find_vertical(&basic(gp(0.1, 0.8), Some(1500.0)), &calc, None, &d);
        assert_eq!(r.distance, 500.0);
        /* innerhalb: weder Unter- noch Oberkante liegt im zulässigen Vorzeichen */
        let r = NearestAirspace::find_vertical(&basic(gp(0.1, 0.8), Some(3000.0)), &calc, None, &d);
        assert!(!r.is_defined());
        let r = NearestAirspace::find_vertical(&basic(gp(0.1, 0.8), Some(4300.0)), &calc, None, &d);
        assert_eq!(r.distance, -300.0);
        /* genau auf der Grenze: Unterkante gewinnt mit 0 */
        let r = NearestAirspace::find_vertical(&basic(gp(0.1, 0.8), Some(2000.0)), &calc, None, &d);
        assert_eq!(r.distance, 0.0);
        assert!(r.is_defined());
        /* ohne Höhenwert undefiniert */
        let mut b = basic(gp(0.1, 0.8), None);
        b.nav_altitude = 1500.0;
        assert!(!NearestAirspace::find_vertical(&b, &calc, None, &d).is_defined());
    }

    #[test]
    fn warnmanager_quittierter_tag() {
        use engine_airspace::{AirspaceWarningConfig, AirspaceWarningManager};
        let a = circle(gp(0.1, 0.8), 1000.0, 2000.0, 4000.0);
        let d = db(std::slice::from_ref(&a));
        let cfg = AirspaceWarningConfig { class_warnings: [true; engine_airspace::warning_config::AIRSPACECLASSCOUNT], ..Default::default() };
        let mut m = AirspaceWarningManager::new(&cfg, &d);
        let b = basic(gp(0.1, 0.8), Some(1500.0));
        let calc = DerivedInfo::zeroed();
        assert!(NearestAirspace::find_vertical(&b, &calc, Some(&m), &d).is_defined());
        m.acknowledge_day(&a, true);
        assert!(!NearestAirspace::find_vertical(&b, &calc, Some(&m), &d).is_defined());
    }
}
