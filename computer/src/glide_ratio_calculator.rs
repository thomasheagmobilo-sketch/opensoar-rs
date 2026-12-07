// SPDX-License-Identifier: GPL-2.0-or-later
// Übersetzt aus OpenSoar/XCSoar (Copyright The XCSoar Project)

//! Computer/GlideRatioCalculator.cpp/.hpp (inkl. UpdateGR/LimitGR)

use crate::settings::*;
use crate::state::INVALID_GR;
use math_core::low_pass_filter::low_pass_filter;
use std::sync::atomic::{AtomicI16, Ordering};

/// über diesem Wert INVALID_GR anzeigen
const MAXEFFICIENCYSHOW: f64 = 200.0;

/// `static short errs` in GlideRatioCalculator::Add: gemeinsam für alle Instanzen.
static ERRS: AtomicI16 = AtomicI16::new(0);

#[derive(Clone, Copy)]
pub struct Record {
    pub distance: u32,
    pub altitude: i32,
}

pub struct GlideRatioCalculator {
    pub records: [Record; 180],
    pub totaldistance: u32,
    pub start: u16,
    pub size: u16,
    pub valid: bool,
}

impl GlideRatioCalculator {
    /// Wie C++ nach memset(0) (der Konstruktor ist trivial).
    pub fn zeroed() -> Self {
        Self {
            records: [Record { distance: 0, altitude: 0 }; 180],
            totaldistance: 0,
            start: 0,
            size: 0,
            valid: false,
        }
    }

    pub fn initialize(&mut self, settings: &ComputerSettings) {
        let bsize: u32 = match settings.average_eff_time {
            AE_15_SECONDS => 15,
            AE_30_SECONDS => 30,
            AE_60_SECONDS => 60,
            AE_90_SECONDS => 90,
            AE_2_MINUTES => 120,
            AE_3_MINUTES => 180,
            _ => 30,
        };

        self.totaldistance = 0;
        self.start = 0u16.wrapping_sub(1);
        self.size = bsize as u16;
        self.valid = false;
    }

    pub fn add(&mut self, distance: u32, altitude: i32) {
        if !(3..=150).contains(&distance) {
            // einfach ignorieren, kein Zurücksetzen des Ringpuffers
            let errs = ERRS.load(Ordering::Relaxed);
            if errs > 2 {
                ERRS.store(0, Ordering::Relaxed);
                return;
            }
            ERRS.store(errs + 1, Ordering::Relaxed);
            return;
        }
        ERRS.store(0, Ordering::Relaxed);

        self.start = self.start.wrapping_add(1);
        if self.start >= self.size {
            self.start = 0;
            self.valid = true; // Puffer voll nutzbar
        }

        // erst füllen, dann leeren
        let s = self.start as usize;
        if self.valid {
            self.totaldistance = self.totaldistance.wrapping_sub(self.records[s].distance);
        }
        self.totaldistance = self.totaldistance.wrapping_add(distance);
        self.records[s].distance = distance;
        self.records[s].altitude = altitude;
    }

    /// liefert 0 wenn ungültig, 999 wenn zu hoch
    pub fn calculate(&self) -> f64 {
        if self.start >= self.size {
            return 0.0;
        }

        let bcold: usize;
        if !self.valid {
            if self.start == 0 {
                return 0.0; // nicht verfügbar
            }
            bcold = 0;
        } else if (self.start as i32) < self.size as i32 - 1 {
            bcold = self.start as usize + 1;
        } else {
            bcold = 0;
        }

        let altdiff = self.records[bcold].altitude.wrapping_sub(self.records[self.start as usize].altitude);
        if altdiff == 0 {
            return INVALID_GR; // unendlich
        }

        let mut eff = self.totaldistance as f64 / altdiff as f64;
        if eff > MAXEFFICIENCYSHOW {
            eff = INVALID_GR;
        }
        eff
    }
}

/// auf vernünftige Werte begrenzen
fn limit_gr(gr: f64) -> f64 {
    if gr.abs() > INVALID_GR {
        return INVALID_GR;
    }
    if (0.0..1.0).contains(&gr) {
        return 1.0;
    }
    if gr < 0.0 && gr > -1.0 {
        return -1.0;
    }
    gr
}

pub fn update_gr(gr: f64, leg_distance: f64, height_above_leg: f64, filter_factor: f64) -> f64 {
    if leg_distance <= 0.0 {
        return gr;
    }

    let mut glideangle = height_above_leg / leg_distance;
    if gr != INVALID_GR {
        glideangle = low_pass_filter(1.0 / gr, glideangle, filter_factor);
    }

    if glideangle.abs() > 1.0 / INVALID_GR {
        limit_gr(1.0 / glideangle)
    } else {
        INVALID_GR
    }
}
