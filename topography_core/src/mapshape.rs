// SPDX-License-Identifier: GPL-2.0-or-later
// Übersetzt aus OpenSoar/XCSoar (Copyright The XCSoar Project)
// mapshape.c: .shp/.shx lesen (Teil außerhalb von SHAPELIB_DISABLED), bBigEndian = 0 (Little-Endian-Rechner).
// Der Rechner ist Little-Endian: Inhalte werden LE gelesen, der Kopf der .shx/.shp Big-Endian.
use crate::bits::{BitArray, ms_alloc_bit_array, ms_get_bit, ms_set_all_bits, ms_set_bit};
use crate::mapprimitive::*;
use crate::mapsearch::{MS_TRUE, ms_rect_contained, ms_rect_overlap};
use crate::mapxbase::{DbfHandle, ms_dbf_open, ms_dbf_open_virtual_file};
use crate::maptree::{MS_INDEX_EXTENSION, ms_filter_tree_search, ms_search_disk_tree};
use crate::zipdir::{ZFile, ZipDir, zzip_open_rb};

pub const MS_SUCCESS: i32 = 0;
pub const MS_FAILURE: i32 = 1;
pub const MS_DONE: i32 = 2;

pub const SHX_BUFFER_PAGE: i32 = 1024;

pub const SHP_POINT: i32 = 1;
pub const SHP_ARC: i32 = 3;
pub const SHP_POLYGON: i32 = 5;
pub const SHP_MULTIPOINT: i32 = 8;
pub const SHP_POINTZ: i32 = 11;
pub const SHP_ARCZ: i32 = 13;
pub const SHP_POLYGONZ: i32 = 15;
pub const SHP_MULTIPOINTZ: i32 = 18;
pub const SHP_POINTM: i32 = 21;
pub const SHP_ARCM: i32 = 23;
pub const SHP_POLYGONM: i32 = 25;
pub const SHP_MULTIPOINTM: i32 = 28;

pub struct ShpHandle {
    fp_shp: ZFile,
    fp_shx: ZFile,
    pub n_shape_type: i32,
    pub n_records: i32,
    pub ad_bounds_min: [f64; 4],
    pub ad_bounds_max: [f64; 4],
    pan_rec_offset: Vec<i32>,
    pan_rec_size: Vec<i32>,
    pan_rec_loaded: BitArray,
    pan_rec_all_loaded: i32,
    /// panParts (nPartMax Einträge); None = nie belegt (NULL)
    pan_parts: Option<Vec<i32>>,
    n_part_max: i32,
}

fn be_i32(b: &[u8]) -> i32 {
    i32::from_be_bytes([b[0], b[1], b[2], b[3]])
}
fn le_i32(b: &[u8]) -> i32 {
    i32::from_le_bytes([b[0], b[1], b[2], b[3]])
}
fn le_f64(b: &[u8]) -> f64 {
    let mut a = [0u8; 8];
    a.copy_from_slice(&b[..8]);
    f64::from_le_bytes(a)
}

/// msSHPOpenVirtualFile
#[allow(clippy::manual_range_contains)] // bitgleich zu C++: NaN-Verhalten von x<a||x>b
pub fn ms_shp_open_virtual_file(mut fp_shp: ZFile, mut fp_shx: ZFile) -> Option<ShpHandle> {
    let mut buf = [0u8; 100];
    if fp_shp.fread(&mut buf, 100, 1) != 1 {
        return None;
    }
    // nFileSize wird gelesen, aber nicht weiter verwendet
    if fp_shx.fread(&mut buf, 100, 1) != 1 {
        return None;
    }
    if buf[0] != 0 || buf[1] != 0 || buf[2] != 0x27 || (buf[3] != 0x0a && buf[3] != 0x0d) {
        return None;
    }
    let half = be_i32(&buf[24..28]);
    let n_records = if half >= 50 { (half - 50) / 4 } else { -1 };
    if n_records < 0 || n_records > 256000000 {
        return None;
    }
    let n_shape_type = buf[32] as i32;
    let mut mn = [0f64; 4];
    let mut mx = [0f64; 4];
    mn[0] = le_f64(&buf[36..]);
    mn[1] = le_f64(&buf[44..]);
    mx[0] = le_f64(&buf[52..]);
    mx[1] = le_f64(&buf[60..]);
    mn[2] = le_f64(&buf[68..]);
    mx[2] = le_f64(&buf[76..]);
    mn[3] = le_f64(&buf[84..]);
    mx[3] = le_f64(&buf[92..]);
    Some(ShpHandle {
        fp_shp,
        fp_shx,
        n_shape_type,
        n_records,
        ad_bounds_min: mn,
        ad_bounds_max: mx,
        pan_rec_offset: vec![0; n_records as usize],
        pan_rec_size: vec![0; n_records as usize],
        pan_rec_loaded: ms_alloc_bit_array(1 + n_records / SHX_BUFFER_PAGE),
        pan_rec_all_loaded: 0,
        pan_parts: None,
        n_part_max: 0,
    })
}

fn strip_ext_basename(name: &[u8]) -> Vec<u8> {
    let mut base = name.to_vec();
    let mut i = base.len() as isize - 1;
    while i > 0 && base[i as usize] != b'.' && base[i as usize] != b'/' && base[i as usize] != b'\\' {
        i -= 1;
    }
    if i >= 0 && (i as usize) < base.len() && base[i as usize] == b'.' {
        base.truncate(i as usize);
    }
    base
}

/// msSHPOpen(zdir, layer, "rb")
pub fn ms_shp_open(zdir: Option<&ZipDir>, layer: &[u8]) -> Option<ShpHandle> {
    let base = strip_ext_basename(layer);
    let mut n = base.clone();
    n.extend_from_slice(b".shp");
    let mut fp_shp = zzip_open_rb(zdir, &n);
    if fp_shp.is_none() {
        let mut n = base.clone();
        n.extend_from_slice(b".SHP");
        fp_shp = zzip_open_rb(zdir, &n);
    }
    let fp_shp = fp_shp?;
    let mut n = base.clone();
    n.extend_from_slice(b".shx");
    let mut fp_shx = zzip_open_rb(zdir, &n);
    if fp_shx.is_none() {
        let mut n = base.clone();
        n.extend_from_slice(b".SHX");
        fp_shx = zzip_open_rb(zdir, &n);
    }
    let fp_shx = fp_shx?;
    ms_shp_open_virtual_file(fp_shp, fp_shx)
}

impl ShpHandle {
    /// msSHXLoadPage
    fn shx_load_page(&mut self, page: i32) -> i32 {
        if page < 0 {
            return MS_FAILURE;
        }
        let n = if page < self.n_records / SHX_BUFFER_PAGE {
            SHX_BUFFER_PAGE
        } else {
            self.n_records - page * SHX_BUFFER_PAGE
        };
        let nbytes = n as usize * 8;
        let mut buf = vec![0u8; nbytes];
        let off = 100i64 + page as i64 * SHX_BUFFER_PAGE as i64 * 8;
        let got = self.fp_shx.pread(&mut buf, nbytes, off);
        let base = (page * SHX_BUFFER_PAGE) as usize;
        if got != nbytes {
            for i in 0..n as usize {
                self.pan_rec_offset[base + i] = 0;
                self.pan_rec_size[base + i] = 0;
            }
            ms_set_bit(&mut self.pan_rec_loaded, page, true);
            return MS_FAILURE;
        }
        for i in 0..n as usize {
            let o = be_i32(&buf[i * 8..i * 8 + 4]);
            let s = be_i32(&buf[i * 8 + 4..i * 8 + 8]);
            self.pan_rec_offset[base + i] = if o > 0 && o < i32::MAX / 2 { o * 2 } else { 0 };
            self.pan_rec_size[base + i] = if s > 0 && s < i32::MAX / 2 { s * 2 } else { 0 };
        }
        ms_set_bit(&mut self.pan_rec_loaded, page, true);
        MS_SUCCESS
    }

    /// msSHXReadOffset
    pub fn shx_read_offset(&mut self, h_entity: i32) -> i32 {
        if h_entity < 0 || h_entity >= self.n_records {
            return 0;
        }
        let page = h_entity / SHX_BUFFER_PAGE;
        if self.pan_rec_all_loaded == 0 && !ms_get_bit(&self.pan_rec_loaded, page) {
            self.shx_load_page(page);
        }
        self.pan_rec_offset[h_entity as usize]
    }

    /// msSHXReadSize
    pub fn shx_read_size(&mut self, h_entity: i32) -> i32 {
        if h_entity < 0 || h_entity >= self.n_records {
            return 0;
        }
        let page = h_entity / SHX_BUFFER_PAGE;
        if self.pan_rec_all_loaded == 0 && !ms_get_bit(&self.pan_rec_loaded, page) {
            self.shx_load_page(page);
        }
        self.pan_rec_size[h_entity as usize]
    }

    /// msSHPGetInfo: (nEntities, nShapeType)
    pub fn get_info(&self) -> (i32, i32) {
        (self.n_records, self.n_shape_type)
    }

    /// msSHPReadBounds
    pub fn read_bounds(&mut self, h_entity: i32, bounds: &mut RectObj) -> i32 {
        if self.n_records <= 0 || h_entity < -1 || h_entity >= self.n_records {
            *bounds = RectObj::default();
            return MS_FAILURE;
        }
        if h_entity == -1 {
            bounds.minx = self.ad_bounds_min[0];
            bounds.miny = self.ad_bounds_min[1];
            bounds.maxx = self.ad_bounds_max[0];
            bounds.maxy = self.ad_bounds_max[1];
        } else {
            if self.shx_read_size(h_entity) <= 4 {
                *bounds = RectObj::default();
                return MS_FAILURE;
            }
            let offset = self.shx_read_offset(h_entity);
            if offset <= 0 || offset >= i32::MAX - 12 {
                return MS_FAILURE;
            }
            let t = self.n_shape_type;
            if t != SHP_POINT && t != SHP_POINTZ && t != SHP_POINTM {
                let mut b = [0u8; 32];
                let got = self.fp_shp.pread(&mut b, 32, offset as i64 + 12);
                // Die Prüfstütze kopiert die verfügbaren Teilbytes in padBounds
                copy_partial_rect(bounds, &b, got);
                if got != 32 {
                    return MS_FAILURE;
                }
                if bounds.minx.is_nan() {
                    *bounds = RectObj::default();
                    return MS_FAILURE;
                }
            } else {
                let mut b = [0u8; 16];
                let got = self.fp_shp.pread(&mut b, 16, offset as i64 + 12);
                copy_partial_rect(bounds, &b, got.min(16));
                if got != 16 {
                    return MS_FAILURE;
                }
                bounds.maxx = bounds.minx;
                bounds.maxy = bounds.miny;
            }
        }
        MS_SUCCESS
    }

    /// msSHPReadShape
    #[allow(clippy::manual_range_contains)] // bitgleich zu C++: NaN-Verhalten von x<a||x>b
    pub fn read_shape(&mut self, h_entity: i32) -> ShapeObj {
        let mut shape = ms_init_shape();
        if h_entity < 0 || h_entity >= self.n_records {
            return shape;
        }
        let mut n_entity_size = self.shx_read_size(h_entity);
        if n_entity_size < 4 || n_entity_size > i32::MAX - 8 {
            shape.type_ = MS_SHAPE_NULL;
            return shape;
        }
        n_entity_size += 8;
        if n_entity_size == 12 {
            shape.type_ = MS_SHAPE_NULL;
            return shape;
        }
        // msSHPReadAllocateBuffer: ReadSize <= 0 -> NULL (hier ausgeschlossen, da >= 12)
        let mut rec = vec![0u8; n_entity_size as usize];
        let offset = self.shx_read_offset(h_entity);
        let got = self.fp_shp.pread(&mut rec, n_entity_size as usize, offset as i64);
        if got != n_entity_size as usize {
            shape.type_ = MS_SHAPE_NULL;
            return shape;
        }
        let t = self.n_shape_type;
        if t == SHP_POLYGON || t == SHP_ARC || t == SHP_POLYGONM || t == SHP_ARCM || t == SHP_POLYGONZ || t == SHP_ARCZ {
            if n_entity_size < 40 + 8 + 4 {
                shape.type_ = MS_SHAPE_NULL;
                return shape;
            }
            read_rect(&mut shape.bounds, &rec[12..]);
            let n_points = le_i32(&rec[48..]);
            let n_parts = le_i32(&rec[44..]);
            if n_points < 0 || n_parts < 0 || n_points > 50 * 1000 * 1000 || n_parts > 10 * 1000 * 1000 {
                shape.type_ = MS_SHAPE_NULL;
                return shape;
            }
            if self.n_part_max < n_parts {
                // SfRealloc(panParts, nParts*sizeof(int))
                match self.pan_parts.as_mut() {
                    Some(v) => v.resize(n_parts as usize, 0),
                    None => self.pan_parts = Some(vec![0; n_parts as usize]),
                }
                self.n_part_max = n_parts;
            }
            if self.pan_parts.is_none() {
                shape.type_ = MS_SHAPE_NULL;
                return shape;
            }
            if 44 + 8 + 4 * n_parts + 16 * n_points > n_entity_size {
                shape.type_ = MS_SHAPE_NULL;
                return shape;
            }
            let parts = self.pan_parts.as_mut().unwrap();
            for i in 0..n_parts as usize {
                parts[i] = le_i32(&rec[44 + 8 + i * 4..]);
            }
            let mut lines: Vec<LineObj> = Vec::new();
            let mut k: i32 = 0;
            for i in 0..n_parts as usize {
                let end = if i == n_parts as usize - 1 { n_points } else { parts[i + 1] };
                if parts[i] < 0 || end < 0 || end > n_points || parts[i] >= end {
                    shape.line = Vec::new();
                    shape.type_ = MS_SHAPE_NULL;
                    return shape;
                }
                let numpoints = end - parts[i];
                let mut pts: Vec<PointObj> = Vec::with_capacity(numpoints as usize);
                for _ in 0..numpoints {
                    let base = (44 + 4 * n_parts + 8 + k * 16) as usize;
                    let x = le_f64(&rec[base..]);
                    let y = le_f64(&rec[base + 8..]);
                    let mut z = 0.0;
                    if t == SHP_POLYGONZ || t == SHP_ARCZ {
                        let n_offset = 44 + 8 + 4 * n_parts + 16 * n_points;
                        if n_entity_size >= n_offset + 16 + 8 * n_points {
                            z = le_f64(&rec[(n_offset + 16 + k * 8) as usize..]);
                        }
                    }
                    let mut m = 0.0;
                    if t == SHP_POLYGONM || t == SHP_ARCM {
                        let n_offset = 44 + 8 + 4 * n_parts + 16 * n_points;
                        if n_entity_size >= n_offset + 16 + 8 * n_points {
                            m = le_f64(&rec[(n_offset + 16 + k * 8) as usize..]);
                        }
                    }
                    pts.push(PointObj { x, y, z, m });
                    k += 1;
                }
                lines.push(LineObj { point: pts });
            }
            shape.line = lines;
            shape.type_ = if t == SHP_POLYGON || t == SHP_POLYGONZ || t == SHP_POLYGONM {
                MS_SHAPE_POLYGON
            } else {
                MS_SHAPE_LINE
            };
        } else if t == SHP_MULTIPOINT || t == SHP_MULTIPOINTM || t == SHP_MULTIPOINTZ {
            if n_entity_size < 44 + 4 {
                shape.type_ = MS_SHAPE_NULL;
                return shape;
            }
            read_rect(&mut shape.bounds, &rec[12..]);
            let n_points = le_i32(&rec[44..]);
            if n_points < 0 || n_points > 50 * 1000 * 1000 {
                shape.type_ = MS_SHAPE_NULL;
                return shape;
            }
            let mut n_required = 48 + n_points * 16;
            if t == SHP_MULTIPOINTZ || t == SHP_MULTIPOINTM {
                n_required += 16 + n_points * 8;
            }
            if n_required > n_entity_size {
                shape.type_ = MS_SHAPE_NULL;
                return shape;
            }
            let mut pts: Vec<PointObj> = Vec::with_capacity(n_points as usize);
            for i in 0..n_points {
                let x = le_f64(&rec[(48 + 16 * i) as usize..]);
                let y = le_f64(&rec[(48 + 16 * i + 8) as usize..]);
                let n_offset = 48 + 16 * n_points;
                let mut z = 0.0;
                if t == SHP_MULTIPOINTZ {
                    z = le_f64(&rec[(n_offset + 16 + i * 8) as usize..]);
                }
                let mut m = 0.0;
                if t == SHP_MULTIPOINTM {
                    m = le_f64(&rec[(n_offset + 16 + i * 8) as usize..]);
                }
                pts.push(PointObj { x, y, z, m });
            }
            shape.line = vec![LineObj { point: pts }];
            shape.type_ = MS_SHAPE_POINT;
        } else if t == SHP_POINT || t == SHP_POINTM || t == SHP_POINTZ {
            if n_entity_size < 20 + 8 {
                shape.type_ = MS_SHAPE_NULL;
                return shape;
            }
            let x = le_f64(&rec[12..]);
            let y = le_f64(&rec[20..]);
            let mut z = 0.0;
            if t == SHP_POINTZ && n_entity_size >= 28 + 8 {
                z = le_f64(&rec[28..]);
            }
            let mut m = 0.0;
            if t == SHP_POINTM && n_entity_size >= 28 + 8 {
                m = le_f64(&rec[28..]);
            }
            shape.line = vec![LineObj { point: vec![PointObj { x, y, z, m }] }];
            shape.bounds.minx = x;
            shape.bounds.maxx = x;
            shape.bounds.miny = y;
            shape.bounds.maxy = y;
            shape.type_ = MS_SHAPE_POINT;
        }
        shape.index = h_entity;
        shape
    }
}

fn read_rect(r: &mut RectObj, src: &[u8]) {
    r.minx = le_f64(&src[0..]);
    r.miny = le_f64(&src[8..]);
    r.maxx = le_f64(&src[16..]);
    r.maxy = le_f64(&src[24..]);
}

/// Kopiert die ersten got Bytes von b in die vier Doubles von r (wie pread in den Speicher von padBounds)
fn copy_partial_rect(r: &mut RectObj, b: &[u8], got: usize) {
    let mut cur = [0u8; 32];
    cur[0..8].copy_from_slice(&r.minx.to_le_bytes());
    cur[8..16].copy_from_slice(&r.miny.to_le_bytes());
    cur[16..24].copy_from_slice(&r.maxx.to_le_bytes());
    cur[24..32].copy_from_slice(&r.maxy.to_le_bytes());
    let n = got.min(32).min(b.len());
    cur[..n].copy_from_slice(&b[..n]);
    r.minx = le_f64(&cur[0..]);
    r.miny = le_f64(&cur[8..]);
    r.maxx = le_f64(&cur[16..]);
    r.maxy = le_f64(&cur[24..]);
}

pub struct ShapefileObj {
    pub source: Vec<u8>,
    pub type_: i32,
    pub numshapes: i32,
    pub bounds: RectObj,
    pub status: Option<BitArray>,
    pub lastshape: i32,
    pub isopen: bool,
    pub hshp: ShpHandle,
    pub hdbf: DbfHandle,
}

/// msShapefileOpenHandle (hier ohne Fehlerpfad; numshapes > 256000000 ist durch msSHPOpen ausgeschlossen)
#[allow(clippy::manual_range_contains)] // bitgleich zu C++: NaN-Verhalten von x<a||x>b
pub fn ms_shapefile_open_handle(filename: &[u8], mut hshp: ShpHandle, hdbf: DbfHandle) -> Option<ShapefileObj> {
    let mut source = filename.to_vec();
    source.truncate(1023); // strlcpy(source, filename, sizeof(source)=1024)
    let (numshapes, type_) = hshp.get_info();
    if numshapes < 0 || numshapes > 256000000 {
        return None;
    }
    let mut bounds = RectObj::default();
    hshp.read_bounds(-1, &mut bounds);
    Some(ShapefileObj {
        source,
        type_,
        numshapes,
        bounds,
        status: None,
        lastshape: -1,
        isopen: true,
        hshp,
        hdbf,
    })
}

/// msShapefileOpen(shpfile, "rb", zdir, filename, ...): None entspricht -1
pub fn ms_shapefile_open(zdir: Option<&ZipDir>, filename: &[u8]) -> Option<ShapefileObj> {
    let hshp = ms_shp_open(zdir, filename)?;
    let mut dbf_name = strip_ext_basename(filename);
    dbf_name.extend_from_slice(b".dbf");
    let hdbf = ms_dbf_open(zdir, &dbf_name)?;
    ms_shapefile_open_handle(filename, hshp, hdbf)
}

/// msShapefileOpenVirtualFile
pub fn ms_shapefile_open_virtual_file(
    filename: &[u8],
    fp_shp: ZFile,
    fp_shx: ZFile,
    fp_dbf: ZFile,
) -> Option<ShapefileObj> {
    let hshp = ms_shp_open_virtual_file(fp_shp, fp_shx)?;
    let hdbf = ms_dbf_open_virtual_file(fp_dbf)?;
    ms_shapefile_open_handle(filename, hshp, hdbf)
}

impl ShapefileObj {
    /// msShapefileClose
    pub fn close(&mut self) {
        if self.isopen {
            self.isopen = false;
        }
    }

    /// msShapefileWhichShapes(shpfile, zdir, rect, 0)
    pub fn which_shapes(&mut self, zdir: Option<&ZipDir>, rect: &RectObj) -> i32 {
        self.status = None;
        if ms_rect_overlap(&self.bounds, rect) != MS_TRUE {
            return MS_DONE;
        }
        if ms_rect_contained(&self.bounds, rect) == MS_TRUE {
            let mut st = ms_alloc_bit_array(self.numshapes);
            ms_set_all_bits(&mut st, self.numshapes, true);
            self.status = Some(st);
        } else {
            let mut sourcename = self.source.clone();
            if let Some(p) = find_sub(&sourcename, b".shp") {
                sourcename.truncate(p);
            } else if let Some(p) = find_sub(&sourcename, b".SHP") {
                sourcename.truncate(p);
            }
            let mut filename = sourcename;
            filename.extend_from_slice(MS_INDEX_EXTENSION);
            self.status = ms_search_disk_tree(zdir, &filename, rect, self.numshapes);
            if self.status.is_some() {
                let mut st = self.status.take().unwrap();
                ms_filter_tree_search(&mut self.hshp, self.numshapes, &mut st, rect);
                self.status = Some(st);
            } else {
                self.status = Some(ms_alloc_bit_array(self.numshapes));
                for i in 0..self.numshapes {
                    let mut shaperect = RectObj::default();
                    if self.hshp.read_bounds(i, &mut shaperect) != MS_SUCCESS {
                        if self.hshp.shx_read_size(i) == 4 {
                            continue;
                        }
                        return MS_FAILURE;
                    }
                    if ms_rect_overlap(&shaperect, rect) == MS_TRUE {
                        ms_set_bit(self.status.as_mut().unwrap(), i, true);
                    }
                }
            }
        }
        self.lastshape = -1;
        MS_SUCCESS
    }
}

fn find_sub(h: &[u8], n: &[u8]) -> Option<usize> {
    if n.is_empty() || h.len() < n.len() {
        return None;
    }
    (0..=h.len() - n.len()).find(|&i| &h[i..i + n.len()] == n)
}
