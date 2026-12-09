// SPDX-License-Identifier: GPL-2.0-or-later
// Übersetzt aus OpenSoar/XCSoar (Copyright The XCSoar Project)
use crate::audio_algorithms::{
    byte_swap_and_lower_volume, byte_swap_and_mix_pcm, lower_volume, mix_pcm,
};
use crate::pcm_synthesiser::{host_is_big_endian, PcmDataSource};
use std::cell::RefCell;
use std::rc::Rc;

/// Gemeinsam gehaltene Quelle; die Gleichheit der Quellen im Original ist Zeigergleichheit (Rc::ptr_eq).
pub type SharedSource = Rc<RefCell<dyn PcmDataSource>>;

pub const MAX_MIXER_SOURCES_COUNT: usize = 2;
const TEMP_LEN: usize = 1024;

fn same(a: &SharedSource, b: &SharedSource) -> bool {
    std::ptr::addr_eq(Rc::as_ptr(a), Rc::as_ptr(b))
}

/// PCMMixerDataSource.cpp: mischt bis zu zwei Quellen gleicher Abtastrate (ohne Mutex).
pub struct PcmMixerDataSource {
    sample_rate: u32,
    vol_percent: u32,
    sources: [Option<SharedSource>; MAX_MIXER_SOURCES_COUNT],
}

impl PcmMixerDataSource {
    pub fn new(sample_rate: u32) -> Self {
        Self { sample_rate, vol_percent: 100 / MAX_MIXER_SOURCES_COUNT as u32, sources: [None, None] }
    }

    pub fn vol_percent(&self) -> u32 {
        self.vol_percent
    }

    /// Ist die Quelle (Zeigergleichheit) in einem der Plätze?
    pub fn has_source(&self, source: &SharedSource) -> bool {
        self.sources.iter().any(|s| s.as_ref().is_some_and(|x| same(x, source)))
    }

    /// false, wenn die Kapazität erschöpft ist.
    pub fn add_source(&mut self, source: &SharedSource) -> bool {
        for s in self.sources.iter_mut() {
            if s.is_none() {
                *s = Some(Rc::clone(source));
                return true;
            }
        }
        false
    }

    pub fn remove_source(&mut self, source: &SharedSource) {
        for s in self.sources.iter_mut() {
            if s.as_ref().is_some_and(|x| same(x, source)) {
                *s = None;
                return;
            }
        }
    }

    pub fn set_volume(&mut self, vol_percent: u32) {
        self.vol_percent = vol_percent;
    }

    pub const fn max_safe_volume() -> u32 {
        100 / MAX_MIXER_SOURCES_COUNT as u32
    }
}

impl PcmDataSource for PcmMixerDataSource {
    fn is_big_endian(&self) -> bool {
        host_is_big_endian()
    }

    fn sample_rate(&self) -> u32 {
        self.sample_rate
    }

    fn get_data(&mut self, buffer: &mut [i16], n: usize) -> usize {
        let mut copied_count = 0usize;
        let mut to_remove: Vec<SharedSource> = Vec::new();
        let vol = self.vol_percent;

        for i in 0..MAX_MIXER_SOURCES_COUNT {
            let Some(source) = self.sources[i].clone() else { continue };
            let do_byte_swap = host_is_big_endian() != source.borrow().is_big_endian();

            if copied_count == 0 {
                // erste Quelle: direkt in den Zielpuffer lesen
                copied_count = source.borrow_mut().get_data(buffer, n);
                if copied_count == 0 {
                    to_remove.push(source);
                } else if do_byte_swap {
                    byte_swap_and_lower_volume(buffer, copied_count, vol);
                } else {
                    lower_volume(buffer, copied_count, vol);
                }
            } else {
                // weitere Quellen: in Blöcken über den Zwischenpuffer dazumischen
                let mut temp = [0i16; TEMP_LEN];
                let mut cur = 0usize;
                let mut end = false;
                while !end && cur < copied_count {
                    let to_read = (copied_count - cur).min(TEMP_LEN);
                    let got = source.borrow_mut().get_data(&mut temp, to_read);
                    if do_byte_swap {
                        byte_swap_and_mix_pcm(&mut buffer[cur..], &temp, got, vol);
                    } else {
                        mix_pcm(&mut buffer[cur..], &temp, got, vol);
                    }
                    cur += got;
                    end = got < to_read;
                }

                if !end && copied_count < n {
                    let to_read = n - copied_count;
                    let got = source.borrow_mut().get_data(&mut buffer[copied_count..], to_read);
                    if do_byte_swap {
                        byte_swap_and_lower_volume(&mut buffer[copied_count..], got, vol);
                    } else {
                        lower_volume(&mut buffer[copied_count..], got, vol);
                    }
                    copied_count += got;
                    end = got < to_read;
                }

                if end {
                    to_remove.push(source);
                }
            }
        }

        for r in &to_remove {
            for j in 0..MAX_MIXER_SOURCES_COUNT {
                if self.sources[j].as_ref().is_some_and(|x| same(x, r)) {
                    self.sources[j] = None;
                }
            }
        }
        copied_count
    }
}
