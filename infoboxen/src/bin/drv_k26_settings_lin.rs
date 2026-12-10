// SPDX-License-Identifier: GPL-2.0-or-later
// Übersetzt aus OpenSoar/XCSoar (Copyright The XCSoar Project)
// Rust-Treiber zu vergleich/drv_k26_settings_lin.cpp (Einstellungs-Standardwerte, Plattform LINUX).
mod k26_settings_dump;

fn main() {
    k26_settings_dump::run(infoboxen::ui_settings::Platform::LINUX);
}
