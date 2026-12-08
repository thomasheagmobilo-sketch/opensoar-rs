// SPDX-License-Identifier: GPL-2.0-or-later
// Übersetzt aus OpenSoar/XCSoar (Copyright The XCSoar Project)
use crate::pcm_synthesiser::{host_is_big_endian, synth_get_data, PcmDataSource, PcmSynthesiser};
use crate::tone_synthesiser::ToneSynthesiser;

/// Steigwertbereich [cm/s] (VarioSynthesiser.cpp)
const MIN_VARIO: i32 = -500;
const MAX_VARIO: i32 = 500;

/// VarioSynthesiser.cpp (ohne Mutex: Rust-Zugriff über &mut self).
pub struct VarioSynthesiser {
    tone: ToneSynthesiser,
    audible_count: usize,
    silence_count: usize,
    audible_remaining: usize,
    silence_remaining: usize,
    dead_band_enabled: bool,
    min_frequency: u32,
    zero_frequency: u32,
    max_frequency: u32,
    min_period_ms: u32,
    max_period_ms: u32,
    min_dead: i32,
    max_dead: i32,
}

impl VarioSynthesiser {
    pub fn new(sample_rate: u32) -> Self {
        Self {
            tone: ToneSynthesiser::new(sample_rate),
            audible_count: 0,
            silence_count: 1,
            audible_remaining: 0,
            silence_remaining: 0,
            dead_band_enabled: false,
            min_frequency: 200,
            zero_frequency: 500,
            max_frequency: 1500,
            min_period_ms: 150,
            max_period_ms: 600,
            min_dead: -30,
            max_dead: 10,
        }
    }

    pub fn tone(&self) -> &ToneSynthesiser {
        &self.tone
    }

    pub fn set_volume(&mut self, volume: u32) {
        self.tone.set_volume(volume);
    }

    /// Zähler (audible_count, silence_count, audible_remaining, silence_remaining) zum Vergleich mit dem Original.
    pub fn counts(&self) -> (usize, usize, usize, usize) {
        (self.audible_count, self.silence_count, self.audible_remaining, self.silence_remaining)
    }

    pub fn set_dead_band(&mut self, enabled: bool) {
        self.dead_band_enabled = enabled;
    }

    pub fn set_frequencies(&mut self, min: u32, zero: u32, max: u32) {
        self.min_frequency = min;
        self.zero_frequency = zero;
        self.max_frequency = max;
    }

    pub fn set_periods(&mut self, min: u32, max: u32) {
        self.min_period_ms = min;
        self.max_period_ms = max;
    }

    pub fn set_dead_band_range(&mut self, min: f64, max: f64) {
        self.min_dead = (min * 100.0) as i32;
        self.max_dead = (max * 100.0) as i32;
    }

    /// Totband-Grenzen [cm/s] (zum Vergleich mit dem Original).
    pub fn dead_band(&self) -> (i32, i32) {
        (self.min_dead, self.max_dead)
    }

    fn in_dead_band(&self, ivario: i32) -> bool {
        ivario >= self.min_dead && ivario <= self.max_dead
    }

    fn vario_to_frequency(&self, ivario: i32) -> u32 {
        if ivario > 0 {
            self.zero_frequency.wrapping_add(
                (ivario as u32).wrapping_mul(self.max_frequency.wrapping_sub(self.zero_frequency)) / MAX_VARIO as u32,
            )
        } else {
            self.zero_frequency.wrapping_sub(
                (ivario.wrapping_mul(self.zero_frequency.wrapping_sub(self.min_frequency) as i32) / MIN_VARIO) as u32,
            )
        }
    }

    pub fn set_vario(&mut self, vario: f64) {
        let ivario = ((vario * 100.0) as i32).clamp(MIN_VARIO, MAX_VARIO);

        if self.dead_band_enabled && self.in_dead_band(ivario) {
            self.unsafe_set_silence();
            return;
        }

        let f = self.vario_to_frequency(ivario);
        self.tone.set_tone(f);

        if ivario > 0 {
            // Steigen: der Ton wird periodisch durch Stille unterbrochen (unsigned-Arithmetik mit Umlauf)
            let period_ms = self.tone.sample_rate().wrapping_mul(
                self.min_period_ms.wrapping_add(
                    ((MAX_VARIO - ivario) as u32).wrapping_mul(self.max_period_ms.wrapping_sub(self.min_period_ms))
                        / MAX_VARIO as u32,
                ),
            ) / 1000;

            self.silence_count = (period_ms / 3) as usize;
            self.audible_count = (period_ms - period_ms / 3) as usize;

            // alte "_remaining"-Werte soweit möglich behalten, damit der laufende Ton nicht abgeschnitten wird
            if self.audible_remaining > self.audible_count {
                self.audible_remaining = self.audible_count;
            }
            if self.silence_remaining > self.silence_count {
                self.silence_remaining = self.silence_count;
            }
        } else {
            // Sinken: Dauerton
            self.audible_count = 1;
            self.silence_count = 0;
        }
    }

    pub fn set_silence(&mut self) {
        self.unsafe_set_silence();
    }

    fn unsafe_set_silence(&mut self) {
        self.audible_count = 0;
        self.silence_count = 1;

        if self.audible_remaining > 0 {
            // laufende Periode so früh wie möglich beenden; synthesise() führt die Sinuswelle zu Ende (kein Knacken)
            self.audible_remaining = 1;
        }
        self.silence_remaining = 0;
    }
}

impl PcmSynthesiser for VarioSynthesiser {
    fn synthesise(&mut self, buffer: &mut [i16]) {
        if self.silence_count == 0 {
            // Sonderwert für "Dauerton"
            self.tone.synthesise(buffer);
            return;
        }

        let mut pos = 0usize;
        let mut n = buffer.len();
        while n > 0 {
            if self.audible_remaining > 0 {
                // hörbare Periode (silence_count > 0 ist hier gesichert: sonst kehrte die Funktion oben zurück,
                // darum entfällt der Zweig "silence_count > 0 ? min : n" des Originals, VarioSynthesiser.cpp:93)
                let o = n.min(self.audible_remaining);
                self.tone.synthesise(&mut buffer[pos..pos + o]);
                pos += o;
                n -= o;
                self.audible_remaining -= o;

                if self.audible_remaining == 0 && self.silence_remaining > 0 {
                    // laufende Sinuswelle zu Ende führen (kein Knacken)
                    self.audible_remaining = self.tone.to_zero() as usize;
                    if self.audible_remaining == 0 {
                        self.tone.restart();
                    }
                }
            } else if self.silence_remaining > 0 {
                // Stille (Steigen); "audible_count == 0" meldet "für immer still"
                let o = if self.audible_count > 0 { n.min(self.silence_remaining) } else { n };
                buffer[pos..pos + o].fill(0);
                pos += o;
                n -= o;
                // size_t-Unterlauf wie im Original (bei o > silence_remaining bleibt es still)
                self.silence_remaining = self.silence_remaining.wrapping_sub(o);
            } else {
                // Periode zu Ende, nächste beginnen
                self.audible_remaining = self.audible_count;
                self.silence_remaining = self.silence_count;
            }
        }
    }
}

impl PcmDataSource for VarioSynthesiser {
    fn is_big_endian(&self) -> bool {
        host_is_big_endian()
    }
    fn sample_rate(&self) -> u32 {
        self.tone.sample_rate()
    }
    fn get_data(&mut self, buffer: &mut [i16], n: usize) -> usize {
        synth_get_data(self, buffer, n)
    }
}
