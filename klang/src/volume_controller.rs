// SPDX-License-Identifier: GPL-2.0-or-later
// Übersetzt aus OpenSoar/XCSoar (Copyright The XCSoar Project)
use crate::pcm_mixer::PcmMixer;

/// VolumeController.cpp ohne die ALSA-Fassung für externe Lautstärkeregler (nur Kobo+ALSA, nicht übersetzt).
#[derive(Default)]
pub struct VolumeController;

impl VolumeController {
    pub const fn max_value() -> u32 {
        150
    }

    /// Lautstärke in Prozent (0..=150) auf die Mischerlautstärke abbilden: 100 % = sicherer Höchstwert, darüber bis 100 (Übersteuern möglich).
    pub fn set_volume(&self, mixer: &mut PcmMixer, vol_percent: u32) {
        let max_safe = PcmMixer::max_safe_volume();
        let pcm_mixer_vol = if vol_percent == 0 {
            0
        } else if vol_percent == 100 {
            max_safe
        } else if vol_percent == Self::max_value() {
            100
        } else if vol_percent < 100 {
            max_safe * vol_percent / 100
        } else {
            max_safe + ((100 - max_safe) as f32 * (vol_percent - 100) as f32 / (Self::max_value() - 100) as f32) as u32
        };
        mixer.set_volume(pcm_mixer_vol);
    }
}
