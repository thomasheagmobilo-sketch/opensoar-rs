// SPDX-License-Identifier: GPL-2.0-or-later
// Übersetzt aus OpenSoar/XCSoar (Copyright The XCSoar Project)

//! Weather/NOAAUpdater.cpp, NOAADownloader.cpp (Textauswertung der Antworten) und NOAAGlue.cpp
//! (NOAAStore::LoadFromString/LoadFromProfile/SaveToProfile).
//!
//! Anders als im Original gibt es keinen Netzabruf (curl/Co::Task): der Aufrufer liefert den Text der
//! Antwort über [`NoaaFetcher`] (`None` = Abruf fehlgeschlagen, im Original eine Ausnahme). Die
//! Wanduhr `NowUTC()` ist der Parameter `now` (Unix-Sekunden). `Profile::Get/Set` entfällt: die
//! Stationsliste kommt als Text hinein bzw. heraus. Fehler werden wie im Original nur verworfen
//! (dort `LogError`), sie bestimmen nur den Rückgabewert.

use crate::metar_parser;
use crate::noaa_store::{Item, NoaaStore};

/// Quelle der Antworttexte (ersetzt CoGet/CurlEasy)
pub trait NoaaFetcher {
    /// Text der decoded-METAR-Datei zu `code` oder `None` bei Abruffehler
    fn get_metar(&mut self, code: &[u8]) -> Option<Vec<u8>>;
    /// Text der TAF-Datei zu `code` oder `None` bei Abruffehler
    fn get_taf(&mut self, code: &[u8]) -> Option<Vec<u8>>;
}

// Antwortauswertung (NOAADownloader) liegt seit der Zusammenführung von k19/k20 nur noch in noaa_downloader.rs.
use crate::noaa_downloader::{parse_metar_response, parse_taf_response};

/// NOAAUpdater::Update(Item&): METAR und TAF holen; `true` nur, wenn beide gelungen sind
pub fn update_item<F: NoaaFetcher>(item: &mut Item, fetcher: &mut F, now: i64) -> bool {
    let mut metar_downloaded = false;
    let mut taf_downloaded = false;
    let code = item.get_code_t().to_vec();

    if let Some(body) = fetcher.get_metar(&code)
        && let Ok(m) = parse_metar_response(&body, now)
    {
        item.metar = m;
        item.metar_available = true;
        metar_downloaded = true;
        if metar_parser::parse(&item.metar, &mut item.parsed_metar) {
            item.parsed_metar_available = true;
        }
    }
    if let Some(body) = fetcher.get_taf(&code)
        && let Ok(t) = parse_taf_response(&body, now)
    {
        item.taf = t;
        item.taf_available = true;
        taf_downloaded = true;
    }
    metar_downloaded && taf_downloaded
}

/// NOAAUpdater::Update(NOAAStore&): alle Stationen aktualisieren; `true` nur, wenn alle gelungen sind
pub fn update_store<F: NoaaFetcher>(store: &mut NoaaStore, fetcher: &mut F, now: i64) -> bool {
    let mut result = true;
    for i in store.stations.iter_mut() {
        result = update_item(i, fetcher, now) && result;
    }
    result
}

impl NoaaStore {
    /// NOAAStore::LoadFromString: kommagetrennte Codes (nur genau vier gültige Zeichen), liefert immer `true`
    pub fn load_from_string(&mut self, string: &[u8]) -> bool {
        let n = string.iter().position(|&b| b == 0).unwrap_or(string.len());
        let s = &string[..n];
        let mut start = Some(0usize);
        while let Some(st) = start {
            if st >= s.len() {
                break;
            }
            let rest = &s[st..];
            let next = rest.iter().position(|&b| b == b',');
            let hit = match next {
                Some(k) => k == 4,
                None => rest.len() == 4,
            };
            if hit {
                let mut code = [0u8; 5];
                code[..4].copy_from_slice(&rest[..4]);
                if NoaaStore::is_valid_code(&code) {
                    self.add_station(&code);
                }
            }
            start = next.map(|k| st + k + 1);
        }
        true
    }

    /// NOAAStore::LoadFromProfile: `stations` ist der Profilwert (`None` = fehlt)
    pub fn load_from_profile(&mut self, stations: Option<&[u8]>) -> bool {
        match stations {
            None => false,
            Some(s) => self.load_from_string(s),
        }
    }

    /// NOAAStore::SaveToProfile: der Wert, der unter `WeatherStations` gespeichert wird
    pub fn save_to_profile(&self) -> Vec<u8> {
        let mut buffer = Vec::new();
        for i in &self.stations {
            buffer.extend_from_slice(i.get_code_t());
            buffer.push(b',');
        }
        buffer
    }
}
