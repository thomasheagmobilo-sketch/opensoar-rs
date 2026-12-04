// SPDX-License-Identifier: GPL-2.0-or-later
// Übersetzt aus OpenSoar/XCSoar (Copyright The XCSoar Project)

//! Weather/NOAAStore.cpp/.hpp (nur Datenhaltung; LoadFromString/LoadFromProfile/SaveToProfile stehen im
//! Original in NOAAGlue.cpp und gehören nicht zu dieser Welle)

use crate::metar::{Metar, ParsedMetar, Taf};
use profile_core::cstr::at;

/// NOAAStore::Item
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Item {
    pub code: [u8; 5],

    pub metar_available: bool,
    pub parsed_metar_available: bool,
    pub taf_available: bool,

    pub metar: Metar,
    pub parsed_metar: ParsedMetar,
    pub taf: Taf,
}

impl Default for Item {
    fn default() -> Self {
        Self {
            code: [0; 5],
            metar_available: false,
            parsed_metar_available: false,
            taf_available: false,
            metar: Metar::default(),
            parsed_metar: ParsedMetar::default(),
            taf: Taf::default(),
        }
    }
}

impl Item {
    /// GetCodeT(): der Code als C-String (bis zum ersten NUL)
    pub fn get_code_t(&self) -> &[u8] {
        let n = self.code.iter().position(|&b| b == 0).unwrap_or(5);
        &self.code[..n]
    }
}

/// class NOAAStore: `stations` ist der std::list<Item>
#[derive(Clone, Debug, Default)]
pub struct NoaaStore {
    pub stations: Vec<Item>,
}

impl NoaaStore {
    pub fn new() -> Self {
        Self { stations: Vec::new() }
    }

    /// erase(iterator)
    pub fn erase(&mut self, i: usize) {
        self.stations.remove(i);
    }

    /// IsValidCode: vier Zeichen A-Z oder 0-9, danach NUL
    pub fn is_valid_code(code: &[u8]) -> bool {
        for i in 0..4 {
            let c = at(code, i);
            if !((c >= b'A' && c <= b'Z') || (c >= b'0' && c <= b'9')) {
                return false;
            }
        }

        if at(code, 4) != 0 {
            return false;
        }

        true
    }

    /// AddStation: hängt eine Station an und liefert ihren Index (--end())
    pub fn add_station(&mut self, code: &[u8]) -> usize {
        assert!(Self::is_valid_code(code));

        let mut item = Item::default();

        // Copy station code (strncpy(item.code, code, 4); item.code[4] = 0)
        for i in 0..4 {
            item.code[i] = at(code, i);
        }
        item.code[4] = 0;

        // Reset available flags
        item.metar_available = false;
        item.parsed_metar_available = false;
        item.taf_available = false;

        self.stations.push(item);
        self.stations.len() - 1
    }

    /// Count()
    pub fn count(&self) -> u32 {
        self.stations.len() as u32
    }
}
