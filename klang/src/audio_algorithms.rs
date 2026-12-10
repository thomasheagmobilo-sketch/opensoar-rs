// SPDX-License-Identifier: GPL-2.0-or-later
// Übersetzt aus OpenSoar/XCSoar (Copyright The XCSoar Project)
// AudioAlgorithms.hpp

/// Clip(): int32 auf int16 sättigen.
pub const fn clip(value: i32) -> i16 {
    if value < i16::MIN as i32 {
        i16::MIN
    } else if value > i16::MAX as i32 {
        i16::MAX
    } else {
        value as i16
    }
}

/// UpmixMonoPCM: aus `num_mono_frames` Mono-Samples (vorn in `buf`) werden Frames mit `num_channels` Kanälen.
pub fn upmix_mono_pcm(buf: &mut [i16], num_mono_frames: usize, num_channels: usize) {
    if num_channels == 1 {
        return;
    }
    for i in (0..num_mono_frames).rev() {
        let v = buf[i];
        buf[i * num_channels..i * num_channels + num_channels].fill(v);
    }
}

/// MixPCM mit Leser: dest[i] += Clip(src(i) * vol / 100); der int16-Zuwachs läuft über (kein Sättigen). Bei vol == 0 wird dest mit 0 überschrieben.
pub fn mix_pcm_with<F: Fn(usize) -> i32>(dest: &mut [i16], num_frames: usize, vol_percent: u32, src_reader: F) {
    if vol_percent == 0 {
        dest[..num_frames].fill(0);
        return;
    }
    for (i, d) in dest.iter_mut().enumerate().take(num_frames) {
        *d = d.wrapping_add(clip(src_reader(i).wrapping_mul(vol_percent as i32) / 100));
    }
}

pub fn mix_pcm(dest: &mut [i16], src: &[i16], num_frames: usize, vol_percent: u32) {
    mix_pcm_with(dest, num_frames, vol_percent, |i| src[i] as i32);
}

/// GenericByteSwap16
pub const fn byte_swap16(v: u16) -> u16 {
    v.swap_bytes()
}

/// ByteSwapAndMixPCM: die getauschten Werte gelten als 0..65535 (uint16 nach int32, ohne Vorzeichenerweiterung).
pub fn byte_swap_and_mix_pcm(dest: &mut [i16], src: &[i16], num_frames: usize, vol_percent: u32) {
    mix_pcm_with(dest, num_frames, vol_percent, |i| byte_swap16(src[i] as u16) as i32);
}

pub fn lower_volume(buffer: &mut [i16], num_frames: usize, vol_percent: u32) {
    if vol_percent == 0 {
        buffer[..num_frames].fill(0);
        return;
    }
    for b in buffer.iter_mut().take(num_frames) {
        *b = ((vol_percent as i32).wrapping_mul(*b as i32) / 100) as i16;
    }
}

pub fn byte_swap_and_lower_volume(buffer: &mut [i16], num_frames: usize, vol_percent: u32) {
    if vol_percent == 0 {
        buffer[..num_frames].fill(0);
        return;
    }
    for b in buffer.iter_mut().take(num_frames) {
        *b = ((vol_percent as i32).wrapping_mul(byte_swap16(*b as u16) as i32) / 100) as i16;
    }
}
