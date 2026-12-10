// SPDX-License-Identifier: GPL-2.0-or-later
// Übersetzt aus OpenSoar/XCSoar (Copyright The XCSoar Project)

//! UIUtil/KineticManager.cpp (BSD-2-Clause im Original) mit Zeit als Eingabe: `now` ist ein Zeitstempel
//! der steady_clock in Nanosekunden (`PeriodClock::Stamp`); Dauer = Nanosekunden. `ToFloatSeconds`
//! teilt die Nanosekunden durch 1e9 (libc++ und libstdc++ gleich). Vergleiche zwischen Nanosekunden und
//! `FloatDuration` laufen in Gleitkomma-Nanosekunden (`stopping_time * 1e9`).
//! Vorbedingung wie im Original: `mouse_down` vor allen anderen Aufrufen (Werte sonst nicht initialisiert);
//! Umwandlungen `double -> int` müssen im Bereich von `int` bleiben.

use basis_core::time::PeriodClock;

pub struct KineticManager {
    /// Sekunden (`FloatDuration`)
    stopping_time: f64,
    steady: bool,
    last: i32,
    end: i32,
    v: f64,
    clock: PeriodClock,
}

fn to_float_seconds(ns: i64) -> f64 {
    ns as f64 / 1e9
}

impl KineticManager {
    /// Standard: eine Sekunde.
    pub fn new(stopping_time_seconds: f64) -> Self {
        KineticManager {
            stopping_time: stopping_time_seconds,
            steady: true,
            last: 0,
            end: 0,
            v: 0.0,
            clock: PeriodClock::new(),
        }
    }

    pub fn mouse_down(&mut self, x: i32, now: i64) {
        self.steady = false;
        self.last = x;
        self.clock.update(now);
        self.v = 0.0;
    }

    pub fn mouse_move(&mut self, x: i32, now: i64) {
        // Zeit seit der letzten Positionsänderung
        let dt = self.clock.elapsed(now);

        // schnelle Updates filtern
        if dt < 15_000_000 {
            return;
        }

        self.clock.update(now);

        let dx = x - self.last;
        self.v = dx as f64 / to_float_seconds(dt);
        self.last = x;
    }

    pub fn mouse_up(&mut self, x: i32, now: i64) {
        let dt = self.clock.elapsed(now);
        if dt > 200_000_000 {
            self.end = x;
            self.steady = true;
        } else {
            self.end = self.last + ((self.v / 2.0) * self.stopping_time) as i32;
        }
    }

    pub fn get_position(&mut self, now: i64) -> i32 {
        let t = self.clock.elapsed(now);

        if t as f64 >= self.stopping_time * 1e9 {
            self.steady = true;
            return self.end;
        }

        let ts = to_float_seconds(t);
        let x = self.last + (self.v * ts - self.v * ts * ts / (2.0 * self.stopping_time)) as i32;
        if x == self.end {
            self.steady = true;
        }
        x
    }

    /// Zustand für den Differenztest (im Original private Felder).
    pub fn last(&self) -> i32 {
        self.last
    }

    pub fn end(&self) -> i32 {
        self.end
    }

    pub fn v(&self) -> f64 {
        self.v
    }

    pub fn is_steady(&self) -> bool {
        self.steady
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const MS: i64 = 1_000_000;

    #[test]
    fn filter_und_geschwindigkeit() {
        let mut k = KineticManager::new(1.0);
        k.mouse_down(100, 1000 * MS);
        k.mouse_move(150, 1014 * MS + 999_999); // 14,999999 ms: verworfen
        assert_eq!((k.last(), k.v()), (100, 0.0));
        k.mouse_move(150, 1015 * MS); // genau 15 ms: gilt
        assert_eq!(k.last(), 150);
        assert_eq!(k.v(), 50.0 / 0.015);
        k.mouse_move(160, 1020 * MS); // nur 5 ms seit der letzten Annahme: verworfen
        assert_eq!(k.last(), 150);
    }

    #[test]
    fn ende_nach_200_ms_ist_sofort_still() {
        let mut k = KineticManager::new(1.0);
        k.mouse_down(0, 1000 * MS);
        k.mouse_up(77, 1200 * MS); // genau 200 ms: kinetisch
        assert!(!k.is_steady());
        k.mouse_down(0, 1000 * MS);
        k.mouse_up(77, 1200 * MS + 1); // mehr als 200 ms: Ende = x, still
        assert!(k.is_steady());
        assert_eq!(k.get_position(1300 * MS), 0); // innerhalb der Dauer: Formel mit v = 0
        assert_eq!(k.get_position(2000 * MS), 77); // nach der Dauer: Endlage
    }

    #[test]
    fn bahn_und_ende() {
        let mut k = KineticManager::new(1.0);
        k.mouse_down(0, 1000 * MS);
        k.mouse_move(100, 1100 * MS); // v = 1000 /s
        k.mouse_up(100, 1100 * MS);
        assert_eq!(k.end(), 100 + 500); // last + v/2 * Dauer
        assert_eq!(k.get_position(1600 * MS), 100 + 375); // v*t - v*t^2/(2*T) bei t = 0,5 s
        assert!(!k.is_steady());
        assert_eq!(k.get_position(2090 * MS), 599); // t = 0,99 s: 499,95 abgeschnitten
        assert!(!k.is_steady());
        assert_eq!(k.get_position(2100 * MS), 600); // genau Dauer: Endlage, still
        assert!(k.is_steady());
    }

    #[test]
    fn still_wenn_position_gleich_ende() {
        let mut k = KineticManager::new(1.0);
        k.mouse_down(5, 1000 * MS);
        k.mouse_up(5, 1010 * MS); // v == 0: end == last
        assert!(!k.is_steady());
        assert_eq!(k.get_position(1100 * MS), 5);
        assert!(k.is_steady());
    }

    #[test]
    fn down_setzt_zurueck() {
        let mut k = KineticManager::new(1.0);
        k.mouse_down(0, 1000 * MS);
        k.mouse_move(100, 1100 * MS);
        k.mouse_up(100, 1100 * MS);
        k.mouse_down(7, 2000 * MS);
        assert!(!k.is_steady());
        assert_eq!((k.last(), k.v()), (7, 0.0));
    }
}
