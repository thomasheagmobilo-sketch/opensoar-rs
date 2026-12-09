// SPDX-License-Identifier: GPL-2.0-or-later
// Übersetzt aus OpenSoar/XCSoar (Copyright The XCSoar Project)

//! UIUtil/GestureManager.cpp und UIUtil/TrackingGestureManager.cpp (BSD-2-Clause im Original).
//! Wie im Original wird keine Überlaufprüfung nachgebildet: Koordinatenunterschiede, deren Quadratsumme
//! nicht in `int` passt, sind im Original undefiniertes Verhalten und gehören nicht zu den Eingaben.

use math_core::fast_math::compare_squared;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub struct PixelPoint {
    pub x: i32,
    pub y: i32,
}

/// `StaticString<11>`: höchstens 10 Zeichen.
const GESTURE_CAPACITY: usize = 10;

fn get_direction(dx: i32, dy: i32) -> u8 {
    if dy < 0 && -dy >= dx.abs() * 2 {
        return b'U';
    }
    if dy > 0 && dy >= dx.abs() * 2 {
        return b'D';
    }
    if dx > 0 && dx >= dy.abs() * 2 {
        return b'R';
    }
    if dx < 0 && -dx >= dy.abs() * 2 {
        return b'L';
    }
    0
}

#[derive(Clone, Debug, Default)]
pub struct GestureManager {
    drag_last: PixelPoint,
    gesture: Vec<u8>,
    threshold: i32,
}

impl GestureManager {
    pub fn new() -> Self {
        Self::default()
    }

    /// `NULL` = `None`.
    pub fn get_gesture(&self) -> Option<&[u8]> {
        if self.gesture.is_empty() { None } else { Some(&self.gesture) }
    }

    pub fn finish(&self) -> Option<&[u8]> {
        self.get_gesture()
    }

    pub fn start(&mut self, p: PixelPoint, threshold: i32) {
        self.drag_last = p;
        self.gesture.clear();
        self.threshold = threshold;
    }

    pub fn update(&mut self, p: PixelPoint) -> bool {
        let dx = p.x - self.drag_last.x;
        let dy = p.y - self.drag_last.y;

        if compare_squared(dx, dy, self.threshold) != 1 {
            return false;
        }

        self.drag_last = p;

        let direction = get_direction(dx, dy);
        if direction == 0 {
            return true;
        }

        if (self.gesture.is_empty() || *self.gesture.last().unwrap() != direction)
            && self.gesture.len() < GESTURE_CAPACITY
        {
            self.gesture.push(direction);
        }
        true
    }
}

#[derive(Clone, Debug, Default)]
pub struct TrackingGestureManager {
    base: GestureManager,
    points: Vec<PixelPoint>,
}

impl TrackingGestureManager {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn get_gesture(&self) -> Option<&[u8]> {
        self.base.get_gesture()
    }

    /// Leert die Punkte und liefert die erkannte Geste (Original: `points.clear()`).
    pub fn finish(&mut self) -> Option<&[u8]> {
        self.points.clear();
        self.base.finish()
    }

    /// Fügt (ohne vorheriges Leeren) zwei Anfangspunkte an, wie das Original.
    pub fn start(&mut self, p: PixelPoint, threshold: i32) {
        self.points.push(p);
        self.points.push(p);
        self.base.start(p, threshold);
    }

    /// Voraussetzung wie im Original: nach `start` (Punkte nicht leer).
    pub fn update(&mut self, p: PixelPoint) -> bool {
        if let Some(last) = self.points.last_mut() {
            *last = p;
        }
        if !self.base.update(p) {
            return false;
        }
        self.points.push(p);
        true
    }

    pub fn has_points(&self) -> bool {
        self.points.len() >= 2
    }

    pub fn get_points(&self) -> &[PixelPoint] {
        &self.points
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn p(x: i32, y: i32) -> PixelPoint {
        PixelPoint { x, y }
    }

    #[test]
    fn schwelle_nur_echt_groesser() {
        let mut g = GestureManager::new();
        g.start(p(0, 0), 10);
        assert!(!g.update(p(10, 0))); // Abstand == Schwelle zählt nicht
        assert!(g.update(p(11, 0)));
        assert_eq!(g.get_gesture(), Some(&b"R"[..]));
    }

    #[test]
    fn richtungsgrenze_faktor_zwei() {
        let mut g = GestureManager::new();
        g.start(p(0, 0), 1);
        assert!(g.update(p(5, -10))); // dy == 2|dx|: oben
        assert_eq!(g.get_gesture(), Some(&b"U"[..]));
        g.start(p(0, 0), 1);
        assert!(g.update(p(5, -9))); // unklar: Schwelle erreicht, aber keine Richtung
        assert_eq!(g.get_gesture(), None);
        g.start(p(0, 0), 1);
        g.update(p(-10, 5)); // dx == -2|dy|: links
        g.update(p(-10, 15)); // nach unten (dy 10 gegen dx 0)
        assert_eq!(g.get_gesture(), Some(&b"LD"[..]));
    }

    #[test]
    fn gleiche_richtung_einmal_und_kapazitaet_zehn() {
        let mut g = GestureManager::new();
        g.start(p(0, 0), 1);
        g.update(p(10, 0));
        g.update(p(20, 0));
        assert_eq!(g.get_gesture(), Some(&b"R"[..]));
        g.start(p(0, 0), 1);
        let mut x = 0;
        for i in 0..14 {
            x += if i % 2 == 0 { 10 } else { -10 };
            assert!(g.update(p(x, 0)));
        }
        assert_eq!(g.get_gesture(), Some(&b"RLRLRLRLRL"[..])); // höchstens 10 Zeichen
        assert_eq!(g.finish(), Some(&b"RLRLRLRLRL"[..]));
    }

    #[test]
    fn start_setzt_zurueck() {
        let mut g = GestureManager::new();
        g.start(p(0, 0), 1);
        g.update(p(10, 0));
        g.start(p(100, 100), 50); // neue Schwelle, neue Lage, leere Geste
        assert_eq!(g.get_gesture(), None);
        assert!(!g.update(p(130, 100)));
        assert!(g.update(p(151, 100)));
    }

    #[test]
    fn tracking_punkte() {
        let mut t = TrackingGestureManager::new();
        assert!(!t.has_points());
        t.start(p(0, 0), 10);
        assert!(t.has_points());
        assert_eq!(t.get_points(), &[p(0, 0), p(0, 0)]);
        assert!(!t.update(p(3, 0))); // unter der Schwelle: letzter Punkt wird überschrieben, nichts angehängt
        assert_eq!(t.get_points(), &[p(0, 0), p(3, 0)]);
        assert!(t.update(p(20, 0))); // Schwelle erreicht: letzter Punkt überschrieben und ein Punkt angehängt
        assert_eq!(t.get_points(), &[p(0, 0), p(20, 0), p(20, 0)]);
        t.start(p(5, 5), 10); // Start leert nicht
        assert_eq!(t.get_points().len(), 5);
        assert_eq!(t.finish(), None);
        assert!(!t.has_points());
        assert!(t.get_points().is_empty());
    }
}
