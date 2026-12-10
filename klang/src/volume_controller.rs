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
            // C++: unsigned-Summe, rechnet modulo 2^32 (Gleitkomma->unsigned saettigt auf arm64)
            max_safe.wrapping_add(((100 - max_safe) as f32 * (vol_percent - 100) as f32 / (Self::max_value() - 100) as f32) as u32)
        };
        mixer.set_volume(pcm_mixer_vol);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::pcm_mixer::PcmPlayer;
    use crate::pcm_mixer_data_source::PcmMixerDataSource;

    struct Stumm;
    impl PcmPlayer for Stumm {
        fn start(&mut self, _: &mut PcmMixerDataSource) -> bool {
            true
        }
        fn stop(&mut self) {}
    }

    fn lautstaerke(v: u32) -> u32 {
        let mut m = PcmMixer::new(44100, Box::new(Stumm));
        VolumeController.set_volume(&mut m, v);
        m.mixer_data_source().vol_percent()
    }

    #[test]
    fn normale_werte() {
        assert_eq!(lautstaerke(0), 0);
        assert_eq!(lautstaerke(100), 50);
        assert_eq!(lautstaerke(150), 100);
        assert_eq!(lautstaerke(50), 25);
    }

    /// Sehr grosse Eingabe: Gleitkomma-Anteil saettigt auf u32::MAX, die Summe laeuft wie in C++
    /// (unsigned) modulo 2^32 um, statt zu paniken (Differenzlauf mit overflow-checks, w20).
    #[test]
    fn riesige_eingabe_laeuft_modulo_um() {
        assert_eq!(lautstaerke(u32::MAX), 49);
    }
}
