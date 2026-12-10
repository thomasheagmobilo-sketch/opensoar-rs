// SPDX-License-Identifier: GPL-2.0-or-later
// Übersetzt aus OpenSoar/XCSoar (Copyright The XCSoar Project)
// Rust-Treiber zu vergleich/drv_k26_settings.cpp (Einstellungs-Standardwerte, Plattform ANDROID).
mod k26_settings_dump;

fn main() {
    k26_settings_dump::run(infoboxen::ui_settings::Platform::ANDROID);
}
