// SPDX-License-Identifier: GPL-2.0-or-later
// Übersetzt aus OpenSoar/XCSoar (Copyright The XCSoar Project)
// maptree.c: Suche im Quadtree-Index auf der Platte (.qix), Teil außerhalb von SHAPELIB_DISABLED.
use crate::bits::{BitArray, ms_alloc_bit_array, ms_get_next_bit, ms_set_bit};
use crate::mapprimitive::RectObj;
use crate::mapsearch::{MS_TRUE, ms_rect_overlap};
use crate::zipdir::{ZFile, ZipDir, zzip_open_rb};

pub const MS_INDEX_EXTENSION: &[u8] = b".qix";
const MS_NEW_MSB_ORDER: u8 = 2;
const MS_NEW_LSB_ORDER: u8 = 1;

pub struct ShpTreeHandle {
    fp: ZFile,
    pub signature: [u8; 3],
    pub n_shapes: i32,
    pub n_depth: i32,
    pub needswap: bool,
    pub lsb_order: bool,
    pub version: u8,
    pub flags: [u8; 3],
}

fn i32_of(b: &[u8], swap: bool) -> i32 {
    let a = [b[0], b[1], b[2], b[3]];
    if swap { i32::from_be_bytes(a) } else { i32::from_le_bytes(a) }
}

fn f64_of(b: &[u8], swap: bool) -> f64 {
    let mut a = [0u8; 8];
    a.copy_from_slice(&b[..8]);
    if swap { f64::from_be_bytes(a) } else { f64::from_le_bytes(a) }
}

/// msSHPDiskTreeOpen (bBigEndian = 0)
pub fn ms_shp_disk_tree_open(zdir: Option<&ZipDir>, tree: &[u8]) -> Option<ShpTreeHandle> {
    let mut base = tree.to_vec();
    let mut i = base.len() as isize - 1;
    while i > 0 && base[i as usize] != b'.' && base[i as usize] != b'/' && base[i as usize] != b'\\' {
        i -= 1;
    }
    // tree endet immer auf MS_INDEX_EXTENSION (".qix", einziger Aufrufer haengt sie an): die Suche stoppt also am letzten '.'
    base.truncate(i as usize);
    let mut full = base.clone();
    full.extend_from_slice(MS_INDEX_EXTENSION);
    let mut fp = zzip_open_rb(zdir, &full);
    if fp.is_none() {
        let mut full = base.clone();
        full.extend_from_slice(b".QIX");
        fp = zzip_open_rb(zdir, &full);
    }
    let mut fp = fp?;
    let mut buf = [0u8; 16];
    if fp.fread(&mut buf, 8, 1) != 1 {
        return None;
    }
    let signature = [buf[0], buf[1], buf[2]];
    let needswap;
    let lsb_order;
    let mut version = 0u8;
    let mut flags = [0u8; 3];
    if signature != *b"SQT" {
        if buf[4] == 0 && buf[5] == 0 && buf[6] == 0 && buf[7] == 0 {
            lsb_order = !(buf[0] == 0 && buf[1] == 0);
        } else {
            lsb_order = !(buf[4] == 0 && buf[5] == 0);
        }
        needswap = !lsb_order; // (LSB_order) != (!bBigEndian)
    } else {
        needswap = buf[3] == MS_NEW_MSB_ORDER;
        lsb_order = buf[3] == MS_NEW_LSB_ORDER;
        version = buf[4];
        flags = [buf[5], buf[6], buf[7]];
        if fp.fread(&mut buf, 8, 1) != 1 {
            return None;
        }
    }
    let n_shapes = i32_of(&buf[0..4], needswap);
    let n_depth = i32_of(&buf[4..8], needswap);
    Some(ShpTreeHandle { fp, signature, n_shapes, n_depth, needswap, lsb_order, version, flags })
}

/// searchDiskTreeNode
#[allow(clippy::manual_range_contains)] // bitgleich zu C++: NaN-Verhalten von x<a||x>b
///
/// Abweichung vom Original (w32): Ein negativer Verweis springt in der Datei zurück. Führt er in einen
/// Elternknoten, steigt das Original endlos ab (Stapelüberlauf); führt er auf den Knoten selbst, dreht es sich bis
/// zu 536 Mio. Mal. Deshalb ist die Tiefe begrenzt und die Zahl der Knoten insgesamt (`budget`: Dateilänge, mehr
/// verschiedene Knoten gibt es nicht).
fn search_disk_tree_node(
    tree: &mut ShpTreeHandle,
    aoi: &RectObj,
    status: &mut BitArray,
    depth: u32,
    budget: &mut usize,
) {
    if depth >= 1024 || *budget == 0 {
        return;
    }
    *budget -= 1;
    let swap = tree.needswap;
    let mut b4 = [0u8; 4];
    if tree.fp.fread(&mut b4, 4, 1) != 1 {
        return;
    }
    let mut offset = i32_of(&b4, swap);
    let mut b32 = [0u8; 32];
    if tree.fp.fread(&mut b32, 32, 1) != 1 {
        return;
    }
    let rect = RectObj {
        minx: f64_of(&b32[0..8], swap),
        miny: f64_of(&b32[8..16], swap),
        maxx: f64_of(&b32[16..24], swap),
        maxy: f64_of(&b32[24..32], swap),
    };
    if tree.fp.fread(&mut b4, 4, 1) != 1 {
        return;
    }
    let numshapes = i32_of(&b4, swap);
    if numshapes < 0 || numshapes > i32::MAX / 4 {
        return;
    }
    if ms_rect_overlap(&rect, aoi) != MS_TRUE {
        // offset += numshapes*sizeof(int32) + sizeof(int32) in size_t-Arithmetik, zurück auf int
        let add = (numshapes as u64) * 4 + 4;
        offset = (offset as i64 as u64).wrapping_add(add) as i32;
        tree.fp.seek(offset as i64, 1);
        return;
    }
    if numshapes > 0 {
        let mut ids = vec![0u8; numshapes as usize * 4];
        let want = numshapes as usize * 4;
        if tree.fp.fread(&mut ids, want, 1) != 1 {
            return;
        }
        for k in 0..numshapes as usize {
            let id = i32_of(&ids[k * 4..k * 4 + 4], swap);
            if id >= 0 && id < tree.n_shapes {
                ms_set_bit(status, id, true);
            }
        }
    }
    if tree.fp.fread(&mut b4, 4, 1) != 1 {
        return;
    }
    let numsubnodes = i32_of(&b4, swap);
    if numsubnodes < 0 || numsubnodes > i32::MAX / 4 {
        return;
    }
    for _ in 0..numsubnodes {
        // w31: am Dateiende kehrt jeder weitere Aufruf ohne Wirkung zurueck. Das Original dreht die Schleife bis zu
        // 536 Millionen Mal leer; hier bricht sie ab (gleiches Ergebnis).
        if tree.fp.at_end() || *budget == 0 {
            break;
        }
        search_disk_tree_node(tree, aoi, status, depth + 1, budget);
    }
}

/// msSearchDiskTree
pub fn ms_search_disk_tree(
    zdir: Option<&ZipDir>,
    filename: &[u8],
    aoi: &RectObj,
    numshapes: i32,
) -> Option<BitArray> {
    let mut tree = ms_shp_disk_tree_open(zdir, filename)?;
    if tree.n_shapes != numshapes {
        return None;
    }
    let mut status = ms_alloc_bit_array(tree.n_shapes);
    let mut budget = tree.fp.len();
    search_disk_tree_node(&mut tree, aoi, &mut status, 0, &mut budget);
    Some(status)
}

/// msFilterTreeSearch (shp->hSHP und shp->numshapes werden einzeln übergeben)
pub fn ms_filter_tree_search(
    hshp: &mut crate::mapshape::ShpHandle,
    numshapes: i32,
    status: &mut BitArray,
    search_rect: &RectObj,
) {
    let mut i = ms_get_next_bit(status, 0, numshapes);
    while i >= 0 {
        let mut shape_rect = RectObj::default();
        if hshp.read_bounds(i, &mut shape_rect) == crate::mapshape::MS_SUCCESS
            && ms_rect_overlap(&shape_rect, search_rect) != MS_TRUE
        {
            ms_set_bit(status, i, false);
        }
        i = ms_get_next_bit(status, i + 1, numshapes);
    }
}
