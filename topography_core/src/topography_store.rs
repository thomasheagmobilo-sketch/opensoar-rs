// SPDX-License-Identifier: GPL-2.0-or-later
// Übersetzt aus OpenSoar/XCSoar (Copyright The XCSoar Project)
// Topography/TopographyStore.cpp
use crate::index::parse_topography_index_line;
use crate::topography_file::TopographyFile;
use crate::zipdir::ZipDir;
use geo_core::geo_bounds::GeoBounds;
use std::rc::Rc;

/// MAX_PATH aus windef.h (unix)
pub const MAX_PATH: usize = 4096;

#[derive(Default)]
pub struct TopographyStore {
    pub files: Vec<TopographyFile>,
    serial: u32,
    /// Meldungen der geschluckten Ausnahmen (LogError im Original)
    pub log: Vec<String>,
}

impl TopographyStore {
    pub fn new() -> Self {
        TopographyStore { files: Vec::new(), serial: 0, log: Vec::new() }
    }
    pub fn get_serial(&self) -> u32 {
        self.serial
    }
    pub fn get_next_scale_threshold(&self, map_scale: f64) -> f64 {
        let mut result = -1.0;
        for f in &self.files {
            let t = f.get_next_scale_threshold(map_scale);
            if t > result {
                result = t;
            }
        }
        result
    }
    /// ScanVisibility(m_projection, max_update)
    pub fn scan_visibility(&mut self, map_scale: f64, screen_bounds: &GeoBounds, max_update: u32) -> u32 {
        let mut num_updated: u32 = 0;
        for f in self.files.iter_mut() {
            match f.update(map_scale, screen_bounds) {
                Ok(true) => {
                    num_updated += 1;
                    if num_updated >= max_update {
                        break;
                    }
                }
                Ok(false) => {}
                Err(e) => self.log.push(e),
            }
        }
        self.serial = self.serial.wrapping_add(num_updated);
        num_updated
    }
    pub fn load_all(&mut self) -> Result<(), String> {
        for f in self.files.iter_mut() {
            // Abweichung vom Original (w31): TopographyStore::LoadAll ist dort noexcept, ein Lesefehler (kaputte
            // Formdatei) beendet das Programm (std::terminate); hier geht er an den Aufrufer.
            f.load_all()?;
        }
        Ok(())
    }
    /// Load(reader, directory, zdir): lines liefert ReadLine() bis None
    pub fn load<I: Iterator<Item = Vec<u8>>>(&mut self, lines: I, directory: Option<&[u8]>, zdir: Option<Rc<ZipDir>>) {
        self.reset();
        let mut prefix: Vec<u8> = Vec::new();
        if let Some(d) = directory {
            prefix.extend_from_slice(d);
            prefix.push(b'/');
        }
        for line in lines {
            let entry = match parse_topography_index_line(&line, false) {
                Some(e) => e,
                None => continue,
            };
            let remaining = MAX_PATH - prefix.len();
            if entry.name.len() + 5 > remaining {
                continue;
            }
            let mut fname = prefix.clone();
            fname.extend_from_slice(&entry.name);
            fname.extend_from_slice(b".shp");
            match TopographyFile::new(
                zdir.clone(),
                &fname,
                entry.shape_range,
                entry.label_range,
                entry.important_label_range,
                entry.color(),
                entry.shape_field as i32,
                entry.icon,
                entry.big_icon,
                entry.ultra_icon,
                entry.pen_width,
            ) {
                Ok(f) => self.files.push(f),
                Err(e) => self.log.push(e),
            }
        }
    }
    pub fn reset(&mut self) {
        self.files.clear();
    }
}
