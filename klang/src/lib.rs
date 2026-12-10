#![forbid(unsafe_code)]
// SPDX-License-Identifier: GPL-2.0-or-later
// Übersetzt aus OpenSoar/XCSoar (Copyright The XCSoar Project)
//! Crate klang = src/Audio (plattformunabhängige Synthese und Mischung).
//! Nicht übersetzt: ALSA/SDL/Android/SLES-Player, Global*-Singletons, Sound.cpp, VarioGlue (Ausgabe auf Audiogeräte, Threads, UI).
pub mod audio_algorithms;
pub mod pcm_buffer_data_source;
pub mod pcm_mixer;
pub mod pcm_mixer_data_source;
pub mod pcm_synthesiser;
pub mod settings;
pub mod tone_synthesiser;
pub mod vario_settings;
pub mod vario_synthesiser;
pub mod volume_controller;
