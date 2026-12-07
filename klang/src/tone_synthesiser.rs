// SPDX-License-Identifier: GPL-2.0-or-later
// Übersetzt aus OpenSoar/XCSoar (Copyright The XCSoar Project)
use crate::pcm_synthesiser::{host_is_big_endian, synth_get_data, PcmDataSource, PcmSynthesiser};
use math_core::fast_trig::{INT_ANGLE_MASK, ISINETABLE};

/// ToneSynthesiser.cpp: Sinuston aus der Tabelle ISINETABLE.
pub struct ToneSynthesiser {
    volume: u32,
    angle: u32,
    increment: u32,
    sample_rate: u32,
}

impl ToneSynthesiser {
    pub fn new(sample_rate: u32) -> Self {
        Self { volume: 100, angle: 0, increment: 0, sample_rate }
    }

    pub fn sample_rate(&self) -> u32 {
        self.sample_rate
    }

    pub fn set_volume(&mut self, volume: u32) {
        self.volume = volume;
    }

    pub fn set_tone(&mut self, tone_hz: u32) {
        // size_t-Arithmetik (64 Bit), danach auf unsigned (32 Bit) gekürzt
        self.increment = ((ISINETABLE.len() as u64) * tone_hz as u64 / self.sample_rate as u64) as u32;
    }

    pub fn angle(&self) -> u32 {
        self.angle
    }

    pub fn increment(&self) -> u32 {
        self.increment
    }

    /// Noch fehlende Samples bis zum nächsten Nulldurchgang (increment muss > 0 sein; im Original sonst Division durch 0).
    pub fn to_zero(&self) -> u32 {
        if self.angle < self.increment {
            return 0;
        }
        (ISINETABLE.len() as u32 - self.angle) / self.increment
    }

    pub fn restart(&mut self) {
        self.angle = 0;
    }
}

impl PcmSynthesiser for ToneSynthesiser {
    fn synthesise(&mut self, buffer: &mut [i16]) {
        for b in buffer.iter_mut() {
            *b = ((ISINETABLE[self.angle as usize] as i32 * (32767 / 1024))
                .wrapping_mul(self.volume as i32)
                / 100) as i16;
            self.angle = self.angle.wrapping_add(self.increment) & INT_ANGLE_MASK as u32;
        }
    }
}

impl PcmDataSource for ToneSynthesiser {
    fn is_big_endian(&self) -> bool {
        host_is_big_endian()
    }
    fn sample_rate(&self) -> u32 {
        self.sample_rate
    }
    fn get_data(&mut self, buffer: &mut [i16], n: usize) -> usize {
        synth_get_data(self, buffer, n)
    }
}
