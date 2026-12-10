// SPDX-License-Identifier: GPL-2.0-or-later
// Übersetzt aus OpenSoar/XCSoar (Copyright The XCSoar Project)

use crate::time::TimeStamp;

pub struct DeltaTime {
    last_time: TimeStamp,
}

impl DeltaTime {
    pub fn new() -> Self {
        let mut result = Self {
            last_time: TimeStamp::new(0.0),
        };
        result.reset();
        result
    }

    /// Lesezugriff auf den letzten Zeitstempel (Differenztest k12).
    pub fn last_time(&self) -> TimeStamp {
        self.last_time
    }

    pub fn reset(&mut self) {
        self.last_time = TimeStamp::undefined();
    }

    pub fn is_defined(&self) -> bool {
        self.last_time.is_defined()
    }

    pub fn update(
        &mut self,
        current_time: TimeStamp,
        min_delta: f64,
        warp_tolerance: f64,
    ) -> f64 {
        // Ungueltige Eingaben (undefinierte Zeit, negative oder NaN-Schwellen)
        // lassen den Zustand unveraendert und liefern 0.0, statt abzustuerzen.
        let gueltig = |x: f64| x >= 0.0;
        if !current_time.is_defined() || !gueltig(min_delta) || !gueltig(warp_tolerance) {
            return 0.0;
        }

        if !self.is_defined() {
            self.last_time = current_time;
            return 0.0;
        }

        if current_time < self.last_time {
            let delta = self.last_time - current_time;
            self.last_time = current_time;
            return if delta < warp_tolerance { 0.0 } else { -1.0 };
        }

        let delta = current_time - self.last_time;
        if delta < min_delta {
            return 0.0;
        }

        self.last_time = current_time;
        if delta > 4.0 * 3600.0 {
            -1.0
        } else {
            delta
        }
    }
}

impl Default for DeltaTime {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ungueltige_eingaben_aendern_nichts() {
        let mut d = DeltaTime::new();
        assert_eq!(d.update(TimeStamp::undefined(), 0.0, 0.0), 0.0);
        assert!(!d.is_defined());
        assert_eq!(d.update(TimeStamp::new(100.0), 0.0, 0.0), 0.0);
        let t = d.last_time();
        assert_eq!(d.update(TimeStamp::new(110.0), -1.0, 0.0), 0.0);
        assert_eq!(d.update(TimeStamp::new(110.0), f64::NAN, 0.0), 0.0);
        assert_eq!(d.update(TimeStamp::new(110.0), 0.0, f64::NAN), 0.0);
        assert_eq!(d.update(TimeStamp::undefined(), 0.0, 0.0), 0.0);
        assert_eq!(d.last_time(), t);
    }

    #[test]
    fn gueltiger_pfad_unveraendert() {
        let mut d = DeltaTime::new();
        d.update(TimeStamp::new(100.0), 1.0, 5.0);
        assert_eq!(d.update(TimeStamp::new(110.0), 1.0, 5.0), 10.0);
        assert_eq!(d.update(TimeStamp::new(108.0), 1.0, 5.0), 0.0);
        assert_eq!(d.update(TimeStamp::new(50.0), 1.0, 5.0), -1.0);
    }
}
