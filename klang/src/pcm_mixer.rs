// SPDX-License-Identifier: GPL-2.0-or-later
// Übersetzt aus OpenSoar/XCSoar (Copyright The XCSoar Project)
use crate::pcm_mixer_data_source::{PcmMixerDataSource, SharedSource};
use crate::pcm_synthesiser::PcmDataSource;

/// Abstrakter Spieler (PCMPlayer.hpp); die echten Spieler (ALSA, SDL, Android, SLES) sind nicht übersetzt.
pub trait PcmPlayer {
    fn start(&mut self, source: &mut PcmMixerDataSource) -> bool;
    fn stop(&mut self);
}

/// PCMMixer.cpp (ohne Mutex): mischt mehrere Quellen über eine PcmMixerDataSource für einen Spieler.
pub struct PcmMixer {
    mixer_data_source: PcmMixerDataSource,
    player: Box<dyn PcmPlayer>,
}

impl PcmMixer {
    pub fn new(sample_rate: u32, player: Box<dyn PcmPlayer>) -> Self {
        Self { mixer_data_source: PcmMixerDataSource::new(sample_rate), player }
    }

    pub fn mixer_data_source(&self) -> &PcmMixerDataSource {
        &self.mixer_data_source
    }

    /// Zugriff für den Spieler (der die Daten abruft).
    pub fn mixer_data_source_mut(&mut self) -> &mut PcmMixerDataSource {
        &mut self.mixer_data_source
    }

    /// Wiedergabe für eine Quelle starten; false bei anderer Abtastrate, voller Kapazität oder wenn der Spieler ablehnt.
    pub fn start(&mut self, source: &SharedSource) -> bool {
        let src_sample_rate = source.borrow().sample_rate();
        let mixer_sample_rate = self.mixer_data_source.sample_rate();
        if src_sample_rate != mixer_sample_rate {
            // Resampling wird nicht unterstützt (im Original nur eine Logzeile)
            return false;
        }
        if !self.mixer_data_source.add_source(source) {
            return false;
        }
        if !self.player.start(&mut self.mixer_data_source) {
            self.mixer_data_source.remove_source(source);
            return false;
        }
        true
    }

    pub fn stop(&mut self, source: &SharedSource) {
        self.mixer_data_source.remove_source(source);
    }

    pub fn set_volume(&mut self, vol_percent: u32) {
        self.mixer_data_source.set_volume(vol_percent);
    }

    pub const fn max_safe_volume() -> u32 {
        PcmMixerDataSource::max_safe_volume()
    }
}
