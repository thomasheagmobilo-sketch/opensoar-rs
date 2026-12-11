// SPDX-License-Identifier: GPL-2.0-or-later
// Übersetzt aus OpenSoar/XCSoar (Copyright The XCSoar Project)
// Topography/TopographyFile.cpp (nicht-OpenGL-Teile; GetThinningLevel/GetMinimumPointDistance/ToGeoPoint(ShapePoint) nur im OpenGL-Zweig)
use crate::convert::{convert_rect, import_rect};
use crate::index::{Bgra8Color, ResourceId};
use crate::mapshape::{MS_DONE, MS_FAILURE};
use crate::bits::ms_get_bit;
use crate::shape_file::ShapeFile;
use crate::xshape::XShape;
use crate::zipdir::ZipDir;
use geo_core::geo_bounds::GeoBounds;
use geo_core::GeoPoint;
use std::rc::Rc;

/// WindowProjection::GetMapScale(): double(min(w,h)/8) / scale (ganzzahlige Division wie im Original)
pub fn window_map_scale(width: u32, height: u32, scale: f64) -> f64 {
    let f = (std::cmp::min(width, height) / 8) as i32;
    (f as f64) / scale
}

/// Je Satz nur ein Zeiger (Original: `ShapeEnvelope`, 16 Byte): Die Satzzahl kommt aus dem SHX-Kopf (bis 16 Mio.),
/// auch wenn die Datei winzig ist. Mit der Form direkt im Feld wären das über 2 GB statt 128 MB.
type Eintrag = Option<Box<XShape>>;

pub struct TopographyFile {
    serial: u32,
    dir: Option<Rc<ZipDir>>,
    file: ShapeFile,
    center: GeoPoint,
    shapes: Vec<Eintrag>,
    label_field: i32,
    icon: ResourceId,
    big_icon: ResourceId,
    ultra_icon: ResourceId,
    pen_width: u32,
    color: Bgra8Color,
    scale_threshold: f64,
    label_threshold: f64,
    important_label_threshold: f64,
    cache_bounds: GeoBounds,
}

fn load_shape(file: &mut ShapeFile, center: &GeoPoint, i: usize, label_field: i32) -> Result<XShape, String> {
    let shape = file.read_shape(i)?;
    let label = if label_field >= 0 { file.read_label(i, label_field as u32) } else { None };
    XShape::new(&shape, center, label.as_deref())
}

impl TopographyFile {
    #[allow(clippy::too_many_arguments)]
    pub fn new(
        dir: Option<Rc<ZipDir>>,
        filename: &[u8],
        threshold: f64,
        label_threshold: f64,
        important_label_threshold: f64,
        color: Bgra8Color,
        label_field: i32,
        icon: ResourceId,
        big_icon: ResourceId,
        ultra_icon: ResourceId,
        pen_width: u32,
    ) -> Result<TopographyFile, String> {
        let file = ShapeFile::new(dir.as_deref(), filename)?;
        let n_shapes = file.size();
        const MAX_SHAPES: usize = 16 * 1024 * 1024;
        if n_shapes == 0 {
            return Err("Empty shapefile".to_string());
        }
        if n_shapes > MAX_SHAPES {
            return Err("Too many shapes in shapefile".to_string());
        }
        let file_bounds = import_rect(file.get_bounds());
        if !file_bounds.check() {
            return Err("Malformed shapefile bounds".to_string());
        }
        let center = file_bounds.get_center();
        let mut shapes = Vec::with_capacity(n_shapes);
        shapes.resize_with(n_shapes, || None);
        // Ohne Verzeichnis scheitert jedes Oeffnen (zzip_open_rb liefert null), also ist dir hier immer Some
        let d = dir.as_ref().expect("Verzeichnis");
        d.refcount.set(d.refcount.get() + 1);
        Ok(TopographyFile {
            serial: 1,
            dir,
            file,
            center,
            shapes,
            label_field,
            icon,
            big_icon,
            ultra_icon,
            pen_width,
            color,
            scale_threshold: threshold,
            label_threshold,
            important_label_threshold,
            cache_bounds: GeoBounds::invalid(),
        })
    }

    pub fn scale_threshold(&self) -> f64 {
        self.scale_threshold
    }
    pub fn label_threshold(&self) -> f64 {
        self.label_threshold
    }
    pub fn important_label_threshold(&self) -> f64 {
        self.important_label_threshold
    }
    /// file.size() (Anzahl Shapes der Datei)
    pub fn file_size(&self) -> usize {
        self.file.size()
    }
    pub fn get_serial(&self) -> u32 {
        self.serial
    }
    pub fn get_center(&self) -> &GeoPoint {
        &self.center
    }
    pub fn is_visible(&self, map_scale: f64) -> bool {
        map_scale <= self.scale_threshold
    }
    pub fn is_label_visible(&self, map_scale: f64) -> bool {
        map_scale <= self.label_threshold
    }
    pub fn get_next_scale_threshold(&self, map_scale: f64) -> f64 {
        if map_scale <= self.scale_threshold {
            if map_scale <= self.label_threshold {
                -1.0
            } else {
                self.label_threshold
            }
        } else if map_scale <= self.label_threshold {
            self.scale_threshold
        } else {
            // std::max(a, b): a < b ? b : a
            if self.scale_threshold < self.label_threshold {
                self.label_threshold
            } else {
                self.scale_threshold
            }
        }
    }
    pub fn is_label_important(&self, map_scale: f64) -> bool {
        map_scale <= self.important_label_threshold
    }
    pub fn get_icon(&self) -> ResourceId {
        self.icon
    }
    pub fn get_big_icon(&self) -> ResourceId {
        self.big_icon
    }
    pub fn get_ultra_icon(&self) -> ResourceId {
        self.ultra_icon
    }
    pub fn get_color(&self) -> &Bgra8Color {
        &self.color
    }
    pub fn get_pen_width(&self) -> u32 {
        self.pen_width
    }
    pub fn get_label_field(&self) -> i32 {
        self.label_field
    }
    /// Iteration über die zwischengespeicherten Shapes (verkettete Liste = aufsteigender Index)
    pub fn iter(&self) -> impl Iterator<Item = &XShape> {
        self.shapes.iter().filter_map(|s| s.as_deref())
    }

    pub fn get_skip_steps(&self, map_scale: f64) -> u32 {
        if map_scale > self.scale_threshold * 0.75 {
            return 4;
        }
        if 2.0 * map_scale > self.scale_threshold {
            return 3;
        }
        if 4.0 * map_scale > self.scale_threshold {
            return 2;
        }
        1
    }

    fn clear_cache(&mut self) {
        self.serial = self.serial.wrapping_add(1);
        for s in self.shapes.iter_mut() {
            *s = None;
        }
    }

    /// Update(map_projection): map_scale = GetMapScale(), screen_bounds = GetScreenBounds()
    pub fn update(&mut self, map_scale: f64, screen_bounds: &GeoBounds) -> Result<bool, String> {
        if map_scale > self.scale_threshold {
            return Ok(false);
        }
        if self.cache_bounds.is_valid() && self.cache_bounds.is_inside_bounds(screen_bounds) {
            return Ok(false);
        }
        self.cache_bounds = screen_bounds.scale(2.0);
        match self.file.which_shapes(self.dir.as_deref(), &convert_rect(&self.cache_bounds)) {
            MS_FAILURE => {
                self.clear_cache();
                return Err("Failed to update shapefile".to_string());
            }
            MS_DONE => return Ok(false),
            _ => {} // MS_SUCCESS; which_shapes liefert nur FAILURE, DONE oder SUCCESS
        }
        for i in 0..self.file.size() {
            // bei MS_SUCCESS ist status immer gesetzt (Original: GetStatus() ohne Nullpruefung)
            let inside = ms_get_bit(self.file.get_status().expect("Status"), i as i32);
            if !inside {
                if self.shapes[i].is_some() {
                    self.serial = self.serial.wrapping_add(1);
                    self.shapes[i] = None;
                }
            } else if self.shapes[i].is_none() {
                let s = load_shape(&mut self.file, &self.center, i, self.label_field)?;
                self.shapes[i] = Some(Box::new(s));
                self.serial = self.serial.wrapping_add(1);
            }
        }
        Ok(true)
    }

    /// LoadAll
    pub fn load_all(&mut self) -> Result<(), String> {
        for i in 0..self.file.size() {
            if self.shapes[i].is_none() {
                let s = load_shape(&mut self.file, &self.center, i, self.label_field)?;
                self.shapes[i] = Some(Box::new(s));
            }
        }
        self.serial = self.serial.wrapping_add(1);
        Ok(())
    }
}

impl Drop for TopographyFile {
    fn drop(&mut self) {
        let d = self.dir.as_ref().expect("Verzeichnis");
        d.refcount.set(d.refcount.get() - 1);
        d.dir_free();
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn w32_leerer_eintrag_kostet_nur_einen_zeiger() {
        assert_eq!(std::mem::size_of::<Eintrag>(), std::mem::size_of::<usize>());
        println!("XShape: {} Byte", std::mem::size_of::<XShape>());
    }
}
