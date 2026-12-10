// SPDX-License-Identifier: GPL-2.0-or-later
//! w31: ungueltige Orte (Aufgabendatei ohne brauchbare `Location`) duerfen nicht in Panik fuehren: die Asserts des
//! Originals sind im Android-Release aus.
use geo_core::{earth_math, simplified_math, GeoPoint};
use math_core::Angle;

#[test]
fn rechnen_mit_ungueltigem_ort() {
    let gut = GeoPoint::new(Angle::degrees(10.0), Angle::degrees(50.0));
    for schlecht in [GeoPoint::invalid(), GeoPoint::new(Angle::degrees(f64::INFINITY), Angle::degrees(50.0))] {
        let mut d = Angle::zero();
        simplified_math::distance_bearing_s_angle(&schlecht, &gut, Some(&mut d), None);
        simplified_math::distance_bearing_s_angle(&gut, &schlecht, Some(&mut d), None);
        let _ = simplified_math::find_latitude_longitude_s(&schlecht, Angle::zero(), 100.0);
        let _ = earth_math::distance(&schlecht, &gut);
        let _ = earth_math::double_distance(&schlecht, &gut, &schlecht);
        let _ = earth_math::find_latitude_longitude(&schlecht, Angle::zero(), 100.0);
    }
}
