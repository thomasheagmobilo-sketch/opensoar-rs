// SPDX-License-Identifier: GPL-2.0-or-later
// Übersetzt aus OpenSoar/XCSoar (Copyright The XCSoar Project)

//! Weather/Rasp/RaspCache.cpp (Zeit- und Parameterauswahl, Nachladen) und Weather/Rasp/Configured.cpp
//! (Pfadwahl der RASP-Datei). Die Raster-Karte (`RasterMap`, `LoadTerrainOverview`) und der Profil-Zugriff
//! bleiben draußen: Der Treiber liefert sie über die Merkmale `RaspTerrain` und die Parameter von
//! `load_configured_rasp`. Texte sind Bytes.

use crate::rasp_store::{RaspStore, MAX_WEATHER_TIMES, RASP_FILENAME};
use crate::zip_archive::{ZipArchive, ZipError};
use basis_core::BrokenTime;
use geo_core::GeoPoint;

/// Der Teil von Terrain/RasterMap und Terrain/Loader, den RaspCache braucht
pub trait RaspTerrain {
    type Map;
    /// `new RasterMap` + `LoadTerrainOverview(archive, name, ...)`; `Err` = Ausnahme (Datei defekt)
    #[allow(clippy::result_unit_err)]
    fn load_overview(&mut self, name: &[u8]) -> Result<Self::Map, ()>;
    /// `UpdateProjection()` auf der geladenen Karte
    fn update_projection(&mut self, map: &mut Self::Map);
    /// `RasterMap::IsInside(p)`
    fn map_is_inside(&self, map: &Self::Map, p: GeoPoint) -> bool;
    /// `LogError(std::current_exception(), "Failed to load RASP file")`
    fn log_load_error(&mut self);
}

/// ToQuarterHours(BrokenTime)
const fn to_quarter_hours(t: BrokenTime) -> u32 {
    t.hour as u32 * 4 + t.minute as u32 / 15
}

/// class RaspCache
pub struct RaspCache<'a, T: RaspTerrain> {
    store: &'a RaspStore,
    parameter: u32,
    time: u32,
    last_time: u32,
    map: Option<T::Map>,
}

impl<'a, T: RaspTerrain> RaspCache<'a, T> {
    pub fn new(store: &'a RaspStore, parameter: u32) -> Self {
        Self { store, parameter, time: 0, last_time: 0, map: None }
    }

    pub fn get_store(&self) -> &RaspStore {
        self.store
    }

    pub fn get_map(&self) -> Option<&T::Map> {
        self.map.as_ref()
    }

    pub fn get_parameter(&self) -> u32 {
        self.parameter
    }

    /// GetMapName()
    pub fn get_map_name(&self) -> &[u8] {
        self.store.get_item_info(self.parameter as usize).name.c_str()
    }

    /// GetMapLabel(): übersetzt wird nicht (gettext liefert den Originaltext)
    pub fn get_map_label(&self) -> &[u8] {
        let info = self.store.get_item_info(self.parameter as usize);
        match info.label {
            Some(l) => l.as_bytes(),
            None => info.name.c_str(),
        }
    }

    /// IsInside(p)
    pub fn is_inside(&self, terrain: &T, p: GeoPoint) -> bool {
        match &self.map {
            Some(m) => terrain.map_is_inside(m, p),
            None => false,
        }
    }

    /// SetTime(t)
    pub fn set_time(&mut self, t: BrokenTime) {
        self.time = if t.is_plausible() { to_quarter_hours(t) } else { 0 };
    }

    /// GetTime()
    pub fn get_time(&self) -> BrokenTime {
        if self.time == 0 { BrokenTime::invalid() } else { RaspStore::index_to_time(self.time) }
    }

    /// Reload(time_local, operation)
    /// `Err`: `OpenArchive()` wirft im Original (Datei fehlt) und die Ausnahme verlässt `Reload`;
    /// `last_time` und die gelöschte Karte bleiben dann wie im Original.
    pub fn reload<A: ZipArchive>(&mut self, time_local: BrokenTime, terrain: &mut T) -> Result<(), ZipError> {
        let mut effective_time = self.time;
        if effective_time == 0 {
            // "Jetzt": die Zeit in Viertelstunden suchen
            if !time_local.is_plausible() {
                return Ok(());
            }
            effective_time = to_quarter_hours(time_local);
        }

        if effective_time == self.last_time {
            return Ok(());
        }
        self.last_time = effective_time;

        effective_time = self.store.get_nearest_time(self.parameter as usize, effective_time as usize);
        if effective_time == MAX_WEATHER_TIMES as u32 {
            return Ok(());
        }

        self.map = None;

        let _archive = self.store.open_archive::<A>()?;

        let name = self.store.get_item_info(self.parameter as usize).name.c_str().to_vec();
        let new_name = RaspStore::weather_filename(&name, effective_time).unwrap_or_default();

        let mut new_map = match terrain.load_overview(&new_name) {
            Ok(m) => m,
            Err(()) => {
                terrain.log_load_error();
                return Ok(());
            }
        };

        terrain.update_projection(&mut new_map);
        self.map = Some(new_map);
        Ok(())
    }
}

/// LoadConfiguredRasp: `configured` ist `Profile::GetPath(ProfileKeys::RaspFile)` (None = nicht gesetzt),
/// `local_path` ist `LocalPath(name)`. Danach `ScanAll()`.
pub fn load_configured_rasp<A: ZipArchive>(
    configured: Option<Vec<u8>>,
    local_path: impl FnOnce(&[u8]) -> Vec<u8>,
) -> RaspStore {
    // `AllocatedPath` mit leerem Text ist `nullptr` (`path == nullptr` im Original)
    let path = match configured.filter(|p| !p.is_empty()) {
        Some(p) => p,
        // wenn kein Pfad eingestellt ist, wird xcsoar-rasp.dat versucht (XCSoar < 7.29)
        None => local_path(RASP_FILENAME),
    };
    let mut rasp = RaspStore::new(path);
    rasp.scan_all::<A>();
    rasp
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::rasp_store::MapItem;
    use crate::zip_archive::StubArchive;
    use math_core::Angle;

    struct Gelaende {
        geladen: u32,
        fehler: bool,
        gemeldet: u32,
    }
    impl RaspTerrain for Gelaende {
        type Map = ();
        fn load_overview(&mut self, _name: &[u8]) -> Result<(), ()> {
            self.geladen += 1;
            if self.fehler {
                Err(())
            } else {
                Ok(())
            }
        }
        fn update_projection(&mut self, _map: &mut ()) {}
        fn map_is_inside(&self, _map: &(), _p: GeoPoint) -> bool {
            true
        }
        fn log_load_error(&mut self) {
            self.gemeldet += 1;
        }
    }

    #[test]
    fn parameter_ohne_zeit_laedt_nichts() {
        // in der Praxis entsteht kein Parameter ohne Zeit; GetNearestTime liefert dann MAX_WEATHER_TIMES
        let mut store = RaspStore::new(b"x".to_vec());
        store.push_item_for_test(MapItem::new(b"leer"));
        let mut c: RaspCache<Gelaende> = RaspCache::new(&store, 0);
        let mut g = Gelaende { geladen: 0, fehler: false, gemeldet: 0 };
        c.set_time(BrokenTime::new(12, 0, 0));
        assert!(c.reload::<StubArchive>(BrokenTime::new(12, 0, 0), &mut g).is_ok());
        assert_eq!(g.geladen, 0);
        assert!(c.get_map().is_none());
        assert_eq!(c.get_store().get_item_count(), 1);
    }

    #[test]
    fn laden_und_ladefehler() {
        crate::zip_archive::stub_set_missing(false);
        crate::zip_archive::stub_set_names(vec![b"wstar.curr.1200lst.d2.jp2".to_vec(), b"wstar.curr.1300lst.d2.jp2".to_vec()]);
        let mut store = RaspStore::new(b"x".to_vec());
        store.scan_all::<StubArchive>();
        let mut c: RaspCache<Gelaende> = RaspCache::new(&store, 0);
        let mut g = Gelaende { geladen: 0, fehler: false, gemeldet: 0 };
        c.set_time(BrokenTime::new(12, 0, 0));
        assert!(c.reload::<StubArchive>(BrokenTime::new(0, 0, 0), &mut g).is_ok());
        assert_eq!((g.geladen, c.is_inside(&g, GeoPoint::new(Angle::degrees(0.0), Angle::degrees(0.0)))), (1, true));
        g.fehler = true;
        c.set_time(BrokenTime::new(13, 0, 0));
        assert!(c.reload::<StubArchive>(BrokenTime::new(0, 0, 0), &mut g).is_ok());
        assert_eq!((g.geladen, g.gemeldet), (2, 1));
        assert!(c.get_map().is_none());
        assert_eq!((c.get_parameter(), c.get_time().hour), (0, 13));
        assert_eq!(c.get_map_name(), b"wstar");
        assert_eq!(c.get_map_label(), b"W*");
    }

    #[test]
    fn jetzt_gleiche_zeit_unplausibel_und_zipfehler() {
        crate::zip_archive::stub_set_missing(false);
        crate::zip_archive::stub_set_names(vec![b"eigener_wert.curr.1200lst.d2.jp2".to_vec()]);
        let mut store = RaspStore::new(b"x".to_vec());
        store.scan_all::<StubArchive>();
        let mut c: RaspCache<Gelaende> = RaspCache::new(&store, 0);
        let mut g = Gelaende { geladen: 0, fehler: false, gemeldet: 0 };
        // ohne Karte: nicht "innen"; Parameter ohne Beschriftung: Name statt Label
        assert!(!c.is_inside(&g, GeoPoint::new(Angle::degrees(0.0), Angle::degrees(0.0))));
        assert_eq!(c.get_map_label(), b"eigener_wert");
        // Zeit 0 = jetzt: unplausible Ortszeit lädt nichts, plausible lädt; gleiche Zeit danach nicht noch einmal
        assert!(c.reload::<StubArchive>(BrokenTime::new(24, 0, 0), &mut g).is_ok());
        assert_eq!(g.geladen, 0);
        assert!(c.reload::<StubArchive>(BrokenTime::new(12, 20, 0), &mut g).is_ok());
        assert!(c.reload::<StubArchive>(BrokenTime::new(12, 20, 0), &mut g).is_ok());
        assert_eq!(g.geladen, 1);
        // unplausible Einstellung = "jetzt"; fehlende Zip-Datei wirft beim Nachladen
        c.set_time(BrokenTime::new(24, 0, 0));
        assert!(!c.get_time().is_plausible());
        crate::zip_archive::stub_set_missing(true);
        assert!(c.reload::<StubArchive>(BrokenTime::new(13, 0, 0), &mut g).is_err());
    }
}
