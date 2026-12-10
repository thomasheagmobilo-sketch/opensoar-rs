// SPDX-License-Identifier: GPL-2.0-or-later
//! w31: riesige Winkel (aus kaputten Dateien) duerfen nicht haengen. Das Original haengt hier ebenfalls.
use math_core::Angle;
use std::sync::mpsc;
use std::time::Duration;

fn in_zeit(v: f64) -> (f64, f64) {
    let (tx, rx) = mpsc::channel();
    std::thread::spawn(move || {
        let w = Angle::native(v);
        let _ = tx.send((w.as_bearing().native_value(), w.as_delta().native_value()));
    });
    rx.recv_timeout(Duration::from_secs(5)).expect("Winkelnormalisierung haengt")
}

#[test]
fn riesige_winkel_haengen_nicht() {
    use std::f64::consts::{PI, TAU};
    for v in [1.0e300, -1.0e300, 1.0e18, -1.0e18, f64::MAX, f64::MIN] {
        let (b, d) = in_zeit(v);
        assert!((0.0..TAU).contains(&b), "{v}: {b}");
        assert!(d > -PI && d <= PI, "{v}: {d}");
    }
}

/// Die Sprungreduktion muss bitgleich zu den Einzelschritten des Originals sein.
#[test]
fn grosse_winkel_bitgleich_zu_einzelschritten() {
    use math_core::constants::{M_2PI as TAU, M_PI as PI};
    fn schritte(v: f64, unten: f64, oben: f64, unten_offen: bool) -> f64 {
        let mut r = v;
        while r < unten || (unten_offen && r == unten) {
            r += TAU;
        }
        while r > oben || (!unten_offen && r == oben) {
            r -= TAU;
        }
        r
    }
    let mut x = 0x9E37_79B9_7F4A_7C15u64;
    let mut zufall = move || {
        x ^= x << 13;
        x ^= x >> 7;
        x ^= x << 17;
        x
    };
    // Betraege von rund 2^9 bis 2^23, dazu Werte knapp um Zweierpotenzen
    let mut werte: Vec<f64> = (0..300)
        .map(|_| {
            let e = 1023 + 9 + zufall() % 14;
            f64::from_bits((e << 52) | (zufall() >> 12))
        })
        .collect();
    for e in 10..24 {
        let p = (1u64 << e) as f64;
        werte.extend([p, p + 1.0, p - 1.0]);
    }
    werte.extend([1.0e6, 12_345_678.9, 987_654.321e2]);
    for (i, &w) in werte.iter().enumerate() {
        let v = if i % 2 == 0 { w } else { -w };
        let a = Angle::native(v);
        assert_eq!(a.as_bearing().native_value().to_bits(), schritte(v, 0.0, TAU, false).to_bits(), "bearing {v}");
        assert_eq!(a.as_delta().native_value().to_bits(), schritte(v, -PI, PI, true).to_bits(), "delta {v}");
    }
}
