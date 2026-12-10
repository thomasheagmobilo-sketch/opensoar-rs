// SPDX-License-Identifier: GPL-2.0-or-later
// Übersetzt aus OpenSoar/XCSoar (Copyright The XCSoar Project)
// Rust-Treiber zu vergleich/drv_k25_menu.cpp (Menu/ExpandMacros.cpp), gleiches Zeilenprotokoll; Net-Zweig mit HTTP.
mod lauf {
    include!("../../treiber/k25_menu_lauf.rs");
}
fn main() {
    lauf::lauf(false);
}
