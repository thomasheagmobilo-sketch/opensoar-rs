// SPDX-License-Identifier: GPL-2.0-or-later
// Übersetzt aus OpenSoar/XCSoar (Copyright The XCSoar Project)

//! BallastDumpManager.cpp mit Zeit als Eingabe (`now` = steady_clock-Zeitstempel in Nanosekunden).
//! Vorbedingungen wie im Original (assert): `start` nur wenn nicht aktiv, `stop`/`update` nur wenn aktiv.

use basis_core::time::PeriodClock;
use engine_glide::glide_solvers::glide_polar::GlidePolar;

#[derive(Default)]
pub struct BallastDumpManager {
    enabled: bool,
    ballast_clock: PeriodClock,
}

impl BallastDumpManager {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn is_enabled(&self) -> bool {
        self.enabled
    }

    pub fn start(&mut self, now: i64) {
        self.enabled = true;
        // Uhr für den nächsten Aufruf von update()
        self.ballast_clock.update(now);
    }

    pub fn stop(&mut self) {
        self.enabled = false;
    }

    pub fn set_enabled(&mut self, enabled: bool, now: i64) {
        if enabled && !self.is_enabled() {
            self.start(now);
        } else if !enabled && self.is_enabled() {
            self.stop();
        }
    }

    /// `true`: Ballast noch nicht ganz abgelassen; `false`: trocken oder `dump_time` null.
    pub fn update(&mut self, glide_polar: &mut GlidePolar, dump_time: u32, now: i64) -> bool {
        // wir kennen die Durchflussrate nicht
        if dump_time == 0 {
            self.stop();
            return false;
        }

        // ElapsedUpdate
        let dt = self.ballast_clock.elapsed(now);
        self.ballast_clock.update(now);

        let ballast = glide_polar.get_ballast() - (dt as f64 / 1e9) / dump_time as f64;

        if ballast < 0.0 {
            self.stop();
            glide_polar.set_ballast_litres(0.0);
            return false;
        }

        glide_polar.set_ballast(ballast);
        true
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const S: i64 = 1_000_000_000;

    fn polar(litres: f64) -> GlidePolar {
        let mut gp = GlidePolar::new(1.0, 1.0, litres);
        gp.set_reference_mass(300.0, false);
        gp.set_ballast_ratio(0.3);
        gp
    }

    #[test]
    fn leert_gleichmaessig() {
        let mut gp = polar(90.0); // Verhältnis 1,0 bei 300 kg * 0,3
        let mut m = BallastDumpManager::new();
        m.set_enabled(true, S);
        assert!(m.is_enabled());
        assert!(m.update(&mut gp, 100, 2 * S)); // 1 s von 100 s: 1 % weniger
        assert!((gp.get_ballast() - 0.99).abs() < 1e-12);
        assert!(m.update(&mut gp, 100, 12 * S)); // 10 s seit dem letzten Aufruf (Uhr wurde mitgeführt)
        assert!((gp.get_ballast() - 0.89).abs() < 1e-12);
    }

    #[test]
    fn leer_stoppt_und_setzt_null() {
        let mut gp = polar(9.0); // 0,1 des Maximums
        let mut m = BallastDumpManager::new();
        m.start(S);
        assert!(!m.update(&mut gp, 10, 3 * S)); // 2 s von 10 s = 0,2 > 0,1
        assert!(!m.is_enabled());
        assert_eq!(gp.get_ballast_litres(), 0.0);
    }

    #[test]
    fn dump_zeit_null_stoppt_ohne_aenderung() {
        let mut gp = polar(45.0);
        let mut m = BallastDumpManager::new();
        m.start(S);
        assert!(!m.update(&mut gp, 0, 2 * S));
        assert!(!m.is_enabled());
        assert_eq!(gp.get_ballast_litres(), 45.0);
    }

    #[test]
    fn set_enabled_startet_nur_aus_dem_stillstand() {
        let mut gp = polar(90.0);
        let mut m = BallastDumpManager::new();
        m.set_enabled(true, S);
        m.set_enabled(true, 50 * S); // läuft schon: Uhr bleibt bei S
        assert!(m.update(&mut gp, 100, 51 * S)); // dt = 50 s
        assert!((gp.get_ballast() - 0.5).abs() < 1e-12);
        m.set_enabled(false, 52 * S);
        assert!(!m.is_enabled());
    }
}
