// SPDX-License-Identifier: GPL-2.0-or-later
// Übersetzt aus OpenSoar/XCSoar (Copyright The XCSoar Project)
// Topography/ShapeFile.cpp
use crate::bits::BitArray;
use crate::mapprimitive::{RectObj, ShapeObj, MS_SHAPE_NULL};
use crate::mapshape::{ms_shapefile_open, ShapefileObj};
use crate::zipdir::ZipDir;

pub struct ShapeFile {
    obj: ShapefileObj,
}

impl ShapeFile {
    pub fn new(dir: Option<&ZipDir>, filename: &[u8]) -> Result<ShapeFile, String> {
        match ms_shapefile_open(dir, filename) {
            Some(obj) => Ok(ShapeFile { obj }),
            None => Err("Failed to open shapefile".to_string()),
        }
    }
    /// Zugriff auf das shapelib-Objekt (Pruefung: Dateityp, msSHPReadBounds)
    pub fn obj_mut(&mut self) -> &mut ShapefileObj {
        &mut self.obj
    }
    pub fn size(&self) -> usize {
        self.obj.numshapes as usize
    }
    pub fn get_bounds(&self) -> &RectObj {
        &self.obj.bounds
    }
    pub fn which_shapes(&mut self, dir: Option<&ZipDir>, rect: &RectObj) -> i32 {
        self.obj.which_shapes(dir, rect)
    }
    pub fn get_status(&self) -> Option<&BitArray> {
        self.obj.status.as_ref()
    }
    pub fn read_shape(&mut self, i: usize) -> Result<ShapeObj, String> {
        let shape = self.obj.hshp.read_shape(i as i32);
        if shape.type_ == MS_SHAPE_NULL {
            return Err("Failed to read shape".to_string());
        }
        Ok(shape)
    }
    pub fn read_label(&mut self, i: usize, field: u32) -> Option<Vec<u8>> {
        self.obj.hdbf.read_string_attribute(i as i32, field as i32)
    }
}

impl Drop for ShapeFile {
    fn drop(&mut self) {
        self.obj.close();
    }
}
