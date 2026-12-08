// SPDX-License-Identifier: GPL-2.0-or-later
// Übersetzt aus OpenSoar/XCSoar (Copyright The XCSoar Project)
// Rust-Treiber zu vergleich/drv_k25_menu_nohttp.cpp: wie drv_k25_menu, aber ohne HAVE_HTTP (z. B. Plattform ohne HTTP).
mod lauf {
    include!("../../treiber/k25_menu_lauf.rs");
}
fn main() {
    lauf::lauf(true);
}
