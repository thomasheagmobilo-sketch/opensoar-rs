// SPDX-License-Identifier: GPL-2.0-or-later
// Übersetzt aus OpenSoar/XCSoar (Copyright The XCSoar Project)

use crate::units::UnitSetting;
use crate::units::units_store::{count, read};

const LANGUAGE_TABLE: [(&str, usize); 3] = [
    ("en_UK", 1),
    ("en_US", 2),
    ("en_AU", 3),
];

pub fn find_language(lang: &str) -> usize {
    for (code, index) in LANGUAGE_TABLE {
        if code == lang {
            return index;
        }
    }
    0
}

pub trait LanguageDetector {
    fn detect() -> Option<String>;
}

pub struct MetricDefaultDetector;

impl LanguageDetector for MetricDefaultDetector {
    fn detect() -> Option<String> {
        None
    }
}

pub fn auto_detect<D: LanguageDetector>() -> usize {
    auto_detect_from(D::detect())
}

fn auto_detect_from(lang: Option<String>) -> usize {
    match lang {
        Some(lang) => find_language(&lang),
        None => 0,
    }
}

pub fn load_from_os_language<D: LanguageDetector>() -> UnitSetting {
    read(auto_detect::<D>())
}

pub fn load_from_os_language_default() -> UnitSetting {
    load_from_os_language::<MetricDefaultDetector>()
}

pub fn language_table_len() -> usize {
    count()
}
