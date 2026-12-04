// SPDX-License-Identifier: GPL-2.0-or-later
// Übersetzt aus OpenSoar/XCSoar (Copyright The XCSoar Project)

use crate::polar::{PolarInfo, parser::parse_polar, store};

pub fn get_default() -> PolarInfo {
    store::get_default().to_polar_info()
}

pub trait ProfileAccess {
    fn get_polar(&self) -> Option<String>;
    fn exists_polar(&self) -> bool;
    fn exists_polar_id(&self) -> bool;
    fn show_message(&self, text: &str, caption: &str);
}

pub fn load_from_profile<P: ProfileAccess>(polar: &mut PolarInfo, profile: &P) -> bool {
    match profile.get_polar() {
        Some(s) if !s.is_empty() => parse_polar(polar, &s),
        _ => false,
    }
}

pub fn load_from_profile_or_default<P: ProfileAccess>(profile: &P) -> PolarInfo {
    let mut polar = PolarInfo {
        max_ballast: 0.0,
        shape: crate::polar::PolarShape::new(
            [crate::polar::PolarPoint { v: 0.0, w: 0.0 }; 3],
            0.0,
        ),
        wing_area: 0.0,
        v_no: 0.0,
    };
    if !load_from_profile(&mut polar, profile) || !polar.is_valid() {
        if profile.exists_polar() || profile.exists_polar_id() {
            profile.show_message(
                "Polar has invalid coefficients.\nUsing LS8 polar instead!",
                "Warning",
            );
        }
        polar = get_default();
    }
    polar
}
