// SPDX-License-Identifier: GPL-2.0-or-later
// Übersetzt aus OpenSoar/XCSoar (Copyright The XCSoar Project)
//! w32: `find_latitude_longitude` mit riesigen Entfernungen.

use geo_core::earth_math::find_latitude_longitude;
use geo_core::GeoPoint;
use math_core::Angle;
use std::sync::mpsc;
use std::time::Duration;

#[test]
fn fund_naeherung_pendelt_bei_riesiger_entfernung() {
    let (tx, rx) = mpsc::channel();
    std::thread::spawn(move || {
        let ort = GeoPoint::new(Angle::degrees(10.0), Angle::degrees(50.0));
        let z = find_latitude_longitude(&ort, Angle::degrees(90.0), 6.79e16);
        tx.send(z.latitude.degrees_value()).ok();
        // Stufen ueber alle Groessenordnungen, auch unendlich und NaN
        for e in 0..=308 {
            for m in [1.0, 2.7, 6.79, 8.93] {
                for kurs in [0.0, 45.0, 90.0, 181.0] {
                    let _ = find_latitude_longitude(&ort, Angle::degrees(kurs), m * 10f64.powi(e));
                }
            }
        }
        for d in [f64::INFINITY, f64::NAN, f64::MAX] {
            let _ = find_latitude_longitude(&ort, Angle::degrees(90.0), d);
        }
        tx.send(0.0).ok();
    });
    for _ in 0..2 {
        let lat = rx.recv_timeout(Duration::from_secs(20)).expect("Haenger");
        assert!(lat.abs() <= 90.0);
    }
}
