// SPDX-License-Identifier: GPL-2.0-or-later
// Übersetzt aus OpenSoar/XCSoar (Copyright The XCSoar Project)

//! Weather/Rasp/RaspStore.cpp/.hpp
//! Die Dateinamen und Zeiten kommen aus dem Zip-Verzeichnis (Merkmal `ZipArchive`, Prüfstütze in zip_archive.rs).

use crate::static_string::StaticString;
use crate::zip_archive::{ZipArchive, ZipError};
use basis_core::BrokenTime;
use profile_core::cstr::c_str;
use std::collections::BTreeSet;

pub const RASP_FILENAME: &[u8] = b"xcsoar-rasp.dat";

/// Max number of items stored
pub const MAX_WEATHER_MAP: usize = 50;
/// Max time segments of each item
pub const MAX_WEATHER_TIMES: usize = 96;

/// MAX_PATH (windef.h der Unix-Kompatibilität)
const MAX_PATH: usize = 4096;

/// struct RaspStore::MapInfo
#[derive(Clone, Copy, Debug)]
pub struct MapInfo {
    pub name: &'static str,
    pub label: Option<&'static str>,
    pub help: Option<&'static str>,
}

/// WeatherDescriptors[] (N_() ist die Identität)
pub static WEATHER_DESCRIPTORS: [MapInfo; 10] = [
    MapInfo {
        name: "wstar",
        label: Some(r#"W*"#),
        help: Some(r#"Average dry thermal updraft strength near mid-BL height.  Subtract glider descent rate to get average vario reading for cloudless thermals.  Updraft strengths will be stronger than this forecast if convective clouds are present, since cloud condensation adds buoyancy aloft (i.e. this neglects "cloudsuck").  W* depends upon both the surface heating and the BL depth."#),
    },
    MapInfo {
        name: "wstar_bsratio",
        label: Some(r#"W*"#),
        help: Some(r#"Average dry thermal updraft strength near mid-BL height.  Subtract glider descent rate to get average vario reading for cloudless thermals.  Updraft strengths will be stronger than this forecast if convective clouds are present, since cloud condensation adds buoyancy aloft (i.e. this neglects "cloudsuck").  W* depends upon both the surface heating and the BL depth."#),
    },
    MapInfo {
        name: "blwindspd",
        label: Some(r#"BL Wind spd"#),
        help: Some(r#"The speed and direction of the vector-averaged wind in the BL.  This prediction can be misleading if there is a large change in wind direction through the BL."#),
    },
    MapInfo {
        name: "hbl",
        label: Some(r#"H bl"#),
        help: Some(r#"Height of the top of the mixing layer, which for thermal convection is the average top of a dry thermal.  Over flat terrain, maximum thermalling heights will be lower due to the glider descent rate and other factors.  In the presence of clouds (which release additional buoyancy aloft, creating "cloudsuck") the updraft top will be above this forecast, but the maximum thermalling height will then be limited by the cloud base.  Further, when the mixing results from shear turbulence rather than thermal mixing this parameter is not useful for glider flying. "#),
    },
    MapInfo {
        name: "dwcrit",
        label: Some(r#"dwcrit"#),
        help: Some(r#"This parameter estimates the height above ground at which the average dry updraft strength drops below 225 fpm and is expected to give better quantitative numbers for the maximum cloudless thermalling height than the BL Top height, especially when mixing results from vertical wind shear rather than thermals.  (Note: the present assumptions tend to underpredict the max. thermalling height for dry consitions.) In the presence of clouds the maximum thermalling height may instead be limited by the cloud base.  Being for "dry" thermals, this parameter omits the effect of "cloudsuck"."#),
    },
    MapInfo {
        name: "blcloudpct",
        label: Some(r#"bl cloud"#),
        help: Some(r#"This parameter provides an additional means of evaluating the formation of clouds within the BL and might be used either in conjunction with or instead of the other cloud prediction parameters.  It assumes a very simple relationship between cloud cover percentage and the maximum relative humidity within the BL.  The cloud base height is not predicted, but is expected to be below the BL Top height."#),
    },
    MapInfo {
        name: "sfctemp",
        label: Some(r#"Sfc temp"#),
        help: Some(r#"The temperature at a height of 2m above ground level.  This can be compared to observed surface temperatures as an indication of model simulation accuracy; e.g. if observed surface temperatures are significantly below those forecast, then soaring conditions will be poorer than forecast."#),
    },
    MapInfo {
        name: "hwcrit",
        label: Some(r#"hwcrit"#),
        help: Some(r#"This parameter estimates the height at which the average dry updraft strength drops below 225 fpm and is expected to give better quantitative numbers for the maximum cloudless thermalling height than the BL Top height, especially when mixing results from vertical wind shear rather than thermals.  (Note: the present assumptions tend to underpredict the max. thermalling height for dry consitions.) In the presence of clouds the maximum thermalling height may instead be limited by the cloud base.  Being for "dry" thermals, this parameter omits the effect of "cloudsuck"."#),
    },
    MapInfo {
        name: "wblmaxmin",
        label: Some(r#"wblmaxmin"#),
        help: Some(r#"Maximum grid-area-averaged extensive upward or downward motion within the BL as created by horizontal wind convergence. Positive convergence is associated with local small-scale convergence lines.  Negative convergence (divergence) produces subsiding vertical motion, creating low-level inversions which limit thermalling heights."#),
    },
    MapInfo {
        name: "blcwbase",
        label: Some(r#"blcwbase"#),
        help: None,
    },
];

/// struct RaspStore::MapItem
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct MapItem {
    pub name: StaticString<32>,
    pub label: Option<&'static str>,
    pub help: Option<&'static str>,
    pub times: [bool; MAX_WEATHER_TIMES],
}

impl MapItem {
    /// explicit MapItem(const char *_name)
    pub fn new(name: &[u8]) -> Self {
        let mut n = StaticString::<32>::new();
        n.assign(name);
        Self { name: n, label: None, help: None, times: [false; MAX_WEATHER_TIMES] }
    }
}

/// class RaspStore
#[derive(Clone, Debug)]
pub struct RaspStore {
    path: Vec<u8>,
    maps: Vec<MapItem>,
}

impl RaspStore {
    pub fn new(path: Vec<u8>) -> Self {
        Self { path, maps: Vec::new() }
    }

    /// nur für Tests: Eintrag ohne Scan anfügen
    #[cfg(test)]
    pub(crate) fn push_item_for_test(&mut self, item: MapItem) {
        self.maps.push(item);
    }

    /// OpenArchive(): `Err`, wenn die Datei fehlt (im Original wirft der Konstruktor)
    pub fn open_archive<A: ZipArchive>(&self) -> Result<A, ZipError> {
        A::open(&self.path)
    }

    /// GetItemCount()
    pub fn get_item_count(&self) -> u32 {
        self.maps.len() as u32
    }

    /// GetItemInfo(i)
    pub fn get_item_info(&self, i: usize) -> &MapItem {
        &self.maps[i]
    }

    /// IsTimeAvailable
    pub fn is_time_available(&self, item_index: usize, time_index: usize) -> bool {
        assert!(item_index < self.maps.len());
        assert!(time_index < MAX_WEATHER_TIMES);

        self.maps[item_index].times[time_index]
    }

    /// ForEachTime: die Zeiten der verfügbaren Indizes
    pub fn for_each_time(&self, item_index: usize, mut c: impl FnMut(BrokenTime)) {
        assert!(item_index < self.maps.len());

        let mi = &self.maps[item_index];

        for i in 0..MAX_WEATHER_TIMES {
            if mi.times[i] {
                c(Self::index_to_time(i as u32));
            }
        }
    }

    /// IndexToTime
    pub fn index_to_time(index: u32) -> BrokenTime {
        BrokenTime::new(index / 4, (index % 4) * 15, 0)
    }

    /// GetNearestTime
    pub fn get_nearest_time(&self, item_index: usize, time_index: usize) -> u32 {
        assert!(item_index < self.maps.len());
        assert!(time_index < MAX_WEATHER_TIMES);

        // scan forward to next valid time
        for t in time_index..MAX_WEATHER_TIMES {
            if self.is_time_available(item_index, t) {
                return t as u32;
            }
        }

        let mut t = time_index as i32;
        while t >= 0 {
            if self.is_time_available(item_index, t as usize) {
                return t as u32;
            }
            t -= 1;
        }

        MAX_WEATHER_TIMES as u32
    }

    /// WeatherFilename: None, wenn der Pfad leer ist; sonst "%s.curr.%02u%02ulst.d2.jp2" (auf MAX_PATH-1 gekürzt)
    pub fn weather_filename(path: &[u8], time_index: u32) -> Option<Vec<u8>> {
        if path.is_empty() {
            return None;
        }
        let t = Self::index_to_time(time_index);
        let mut s = path.to_vec();
        s.extend_from_slice(format!(".curr.{:02}{:02}lst.d2.jp2", t.hour, t.minute).as_bytes());
        s.truncate(MAX_PATH - 1);
        Some(s)
    }

    /// ExistsItem
    fn exists_item<A: ZipArchive>(archive: &A, name: &[u8], time_index: u32) -> bool {
        match Self::weather_filename(name, time_index) {
            None => false,
            Some(filename) => archive.exists(&filename),
        }
    }

    /// ScanMapItem
    fn scan_map_item<A: ZipArchive>(archive: &A, item: &mut MapItem) -> bool {
        let mut found = false;
        for i in 0..MAX_WEATHER_TIMES {
            if Self::exists_item(archive, item.name.c_str(), i as u32) {
                item.times[i] = true;
                found = true;
            }
        }

        found
    }

    /// ScanAll: bei einer Ausnahme (Datei fehlt) bleibt der Zustand unverändert
    pub fn scan_all<A: ZipArchive>(&mut self) {
        let mut archive = match A::open(&self.path) {
            Ok(a) => a,
            Err(_) => {
                crate::zip_archive::log_error(b"No rasp data file");
                return;
            }
        };

        self.maps.clear();

        let mut names: BTreeSet<Vec<u8>> = BTreeSet::new();

        for i in WEATHER_DESCRIPTORS.iter() {
            if self.maps.len() >= MAX_WEATHER_MAP {
                break;
            }

            let mut item = MapItem::new(i.name.as_bytes());
            item.label = i.label;
            item.help = i.help;
            if Self::scan_map_item(&archive, &mut item) {
                self.maps.push(item);
            }

            names.insert(i.name.as_bytes().to_vec());
        }

        loop {
            if self.maps.len() >= MAX_WEATHER_MAP {
                break;
            }
            let name = archive.next_name();
            if name.is_empty() {
                break;
            }

            if !c_str(&name).ends_with(b".jp2") {
                continue;
            }

            let mut item = MapItem::new(b"");

            let dot = name.iter().position(|&b| b == b'.');
            let dot = match dot {
                None => continue,
                Some(0) => continue,
                Some(d) if d >= item.name.capacity() => continue,
                Some(d) => d,
            };

            item.name.set_ascii(&name[..dot]);
            item.label = None;
            item.help = None;

            if !names.insert(item.name.c_str().to_vec()) {
                continue;
            }

            if Self::scan_map_item(&archive, &mut item) {
                self.maps.push(item);
            }
        }

        // TODO: scan the rest
    }
}
