// SPDX-License-Identifier: GPL-2.0-or-later
// Übersetzt aus OpenSoar/XCSoar (Copyright The XCSoar Project)
// PCMDataSource.hpp und PCMSynthesiser.hpp
/// Quelle für 16-Bit-Mono-PCM (PCMDataSource.hpp); `get_data` füllt `buffer[..n]` und liefert die Zahl der Samples.
pub trait PcmDataSource {
    fn is_big_endian(&self) -> bool;
    fn sample_rate(&self) -> u32;
    fn get_data(&mut self, buffer: &mut [i16], n: usize) -> usize;
}

/// Erzeuger (PCMSynthesiser.hpp): liefert immer Samples in Host-Bytereihenfolge.
pub trait PcmSynthesiser {
    fn synthesise(&mut self, buffer: &mut [i16]);
}

/// `::IsBigEndian()` des Hosts.
pub const fn host_is_big_endian() -> bool {
    cfg!(target_endian = "big")
}

/// PCMSynthesiser::GetData: erzeugt `n` Samples und meldet `n`.
pub fn synth_get_data<S: PcmSynthesiser + ?Sized>(s: &mut S, buffer: &mut [i16], n: usize) -> usize {
    s.synthesise(&mut buffer[..n]);
    n
}
