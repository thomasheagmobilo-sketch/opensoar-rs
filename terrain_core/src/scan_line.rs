// SPDX-License-Identifier: GPL-2.0-or-later
// Übersetzt aus OpenSoar/XCSoar (Copyright The XCSoar Project)
//! ScanLine.cpp: Strahl über das Kachelraster.

use crate::tile_cache::RasterTileCache;
use crate::types::{OVERVIEW_BITS, RasterLocation, TerrainHeight};

/// `RasterLocation` mit vorberechneten Kachelwerten.
#[derive(Clone, Copy, Debug)]
pub struct GridLocation {
    pub x: u32,
    pub y: u32,
    pub tile_x: u16,
    pub tile_y: u16,
    pub rem_x: u32,
    pub rem_y: u32,
    pub index: u32,
}

impl GridLocation {
    pub fn new(loc: RasterLocation, ts: RasterLocation, index: u32) -> Self {
        GridLocation {
            x: loc.x,
            y: loc.y,
            tile_x: (loc.x / ts.x) as u16,
            tile_y: (loc.y / ts.y) as u16,
            rem_x: loc.x % ts.x,
            rem_y: loc.y % ts.y,
            index,
        }
    }
    fn loc(&self) -> RasterLocation {
        RasterLocation::new(self.x, self.y)
    }
}

#[derive(Clone, Copy, Debug)]
pub struct GridRay {
    pub tile_size: RasterLocation,
    pub start: GridLocation,
    pub end: GridLocation,
    pub delta_x: i32,
    pub delta_y: i32,
    pub size: u32,
}

impl GridRay {
    pub fn new(tile_size: RasterLocation, start: RasterLocation, end: RasterLocation, size: u32) -> Self {
        let s = GridLocation::new(start, tile_size, 0);
        let e = GridLocation::new(end, tile_size, size);
        GridRay {
            tile_size,
            start: s,
            end: e,
            delta_x: e.x.wrapping_sub(s.x) as i32,
            delta_y: e.y.wrapping_sub(s.y) as i32,
            size,
        }
    }
}

fn scale_x(ray: &GridRay, x: i32, range: i32) -> i32 {
    assert!(ray.delta_x != 0);
    ((x.wrapping_sub(ray.start.x as i32) as i64).wrapping_mul(range as i64) / ray.delta_x as i64) as i32
}
fn y_at_x(ray: &GridRay, x: i32) -> i32 {
    assert!(ray.delta_x != 0);
    (ray.start.y as i32).wrapping_add(scale_x(ray, x, ray.delta_y))
}
fn index_at_x(ray: &GridRay, x: i32) -> u32 {
    assert!(ray.delta_x != 0);
    scale_x(ray, x, ray.size as i32) as u32
}

fn next_right(ray: &GridRay, cur: &GridLocation) -> GridLocation {
    assert!(ray.delta_x > 0);
    if cur.tile_x == ray.end.tile_x {
        return ray.end;
    }
    assert!(cur.tile_x < ray.end.tile_x);
    assert!(cur.x < ray.end.x);
    let x = ((cur.tile_x as i32 + 1) as u32).wrapping_mul(ray.tile_size.x) as i32;
    let y = y_at_x(ray, x);
    assert!(y >= 0);
    GridLocation::new(RasterLocation::new(x as u32, y as u32), ray.tile_size, index_at_x(ray, x))
}

fn next_left(ray: &GridRay, cur: &GridLocation) -> GridLocation {
    assert!(ray.delta_x < 0);
    if cur.tile_x == ray.end.tile_x {
        return ray.end;
    }
    assert!(cur.tile_x > ray.end.tile_x);
    assert!(cur.x > ray.end.x);
    let mut tile_x = cur.tile_x as u32;
    if cur.rem_x == 0 {
        tile_x = tile_x.wrapping_sub(1);
        if tile_x == ray.end.tile_x as u32 {
            return ray.end;
        }
    }
    let x = tile_x.wrapping_mul(ray.tile_size.x) as i32;
    let y = y_at_x(ray, x);
    assert!(y >= 0);
    GridLocation::new(RasterLocation::new(x as u32, y as u32), ray.tile_size, index_at_x(ray, x))
}

fn next_horizontal(ray: &GridRay, cur: &GridLocation) -> GridLocation {
    if ray.delta_x > 0 {
        next_right(ray, cur)
    } else if ray.delta_x < 0 {
        next_left(ray, cur)
    } else {
        ray.end
    }
}

fn scale_y(ray: &GridRay, y: i32, range: i32) -> i32 {
    assert!(ray.delta_y != 0);
    ((y.wrapping_sub(ray.start.y as i32) as i64).wrapping_mul(range as i64) / ray.delta_y as i64) as i32
}
fn x_at_y(ray: &GridRay, y: i32) -> i32 {
    assert!(ray.delta_y != 0);
    (ray.start.x as i32).wrapping_add(scale_y(ray, y, ray.delta_x))
}
fn index_at_y(ray: &GridRay, y: i32) -> u32 {
    assert!(ray.delta_y != 0);
    scale_y(ray, y, ray.size as i32) as u32
}

fn next_bottom(ray: &GridRay, cur: &GridLocation) -> GridLocation {
    assert!(ray.delta_y > 0);
    if cur.tile_y == ray.end.tile_y {
        return ray.end;
    }
    assert!(cur.tile_y < ray.end.tile_y);
    assert!(cur.y < ray.end.y);
    let y = ((cur.tile_y as i32 + 1) as u32).wrapping_mul(ray.tile_size.y) as i32;
    let x = x_at_y(ray, y);
    assert!(x >= 0);
    GridLocation::new(RasterLocation::new(x as u32, y as u32), ray.tile_size, index_at_y(ray, y))
}

fn next_top(ray: &GridRay, cur: &GridLocation) -> GridLocation {
    assert!(ray.delta_y < 0);
    if cur.tile_y == ray.end.tile_y {
        return ray.end;
    }
    assert!(cur.tile_y > ray.end.tile_y);
    assert!(cur.y > ray.end.y);
    let mut tile_y = cur.tile_y as u32;
    if cur.rem_y == 0 {
        tile_y = tile_y.wrapping_sub(1);
        if tile_y == ray.end.tile_y as u32 {
            return ray.end;
        }
    }
    let y = tile_y.wrapping_mul(ray.tile_size.y) as i32;
    let x = x_at_y(ray, y);
    assert!(x >= 0);
    GridLocation::new(RasterLocation::new(x as u32, y as u32), ray.tile_size, index_at_y(ray, y))
}

fn next_vertical(ray: &GridRay, cur: &GridLocation) -> GridLocation {
    assert!(ray.start.index == 0);
    assert!(ray.end.index == ray.size);
    if ray.delta_y > 0 {
        next_bottom(ray, cur)
    } else if ray.delta_y < 0 {
        next_top(ray, cur)
    } else {
        ray.end
    }
}

pub fn next_grid_intersection(ray: &GridRay, cur: &GridLocation) -> GridLocation {
    assert!(ray.start.index == 0);
    assert!(ray.end.index > 0);
    let h = next_horizontal(ray, cur);
    let v = next_vertical(ray, cur);
    if h.loc().manhattan_distance(ray.start.loc()) < v.loc().manhattan_distance(ray.start.loc()) {
        h
    } else {
        v
    }
}

impl RasterTileCache {
    fn scan_tile_line(
        &self,
        mut start: GridLocation,
        mut end: GridLocation,
        buffer: &mut [TerrainHeight],
        size: u32,
        interpolate: bool,
    ) {
        assert!(end.index >= start.index);
        assert!(end.index <= size);
        if start.index == end.index {
            return;
        }
        if start.tile_x < end.tile_x {
            assert!(end.tile_x == start.tile_x + 1);
            assert!(end.rem_x == 0);
            end.x = end.x.wrapping_sub(1);
        } else if start.tile_x > end.tile_x {
            assert!(start.tile_x == end.tile_x + 1);
            assert!(start.rem_x == 0);
            start.x = start.x.wrapping_sub(1);
            start.tile_x = start.tile_x.wrapping_sub(1);
        }
        if start.tile_y < end.tile_y {
            assert!(end.tile_y == start.tile_y + 1);
            assert!(end.rem_y == 0);
            end.y = end.y.wrapping_sub(1);
        } else if start.tile_y > end.tile_y {
            assert!(start.tile_y == end.tile_y + 1);
            assert!(start.rem_y == 0);
            start.y = start.y.wrapping_sub(1);
            start.tile_y = start.tile_y.wrapping_sub(1);
        }
        let tile = self.tile_at(start.tile_x as u32, start.tile_y as u32).filter(|t| t.is_loaded());
        let dest = &mut buffer[start.index as usize..];
        let n = end.index - start.index;
        if let Some(tile) = tile {
            tile.scan_line(start.loc(), end.loc(), dest, n, interpolate);
        } else {
            self.overview.scan_line_checked(
                start.loc().shr(OVERVIEW_BITS),
                end.loc().shr(OVERVIEW_BITS),
                dest,
                n,
                interpolate,
            );
        }
    }

    pub fn scan_line(
        &self,
        start: RasterLocation,
        end: RasterLocation,
        buffer: &mut [TerrainHeight],
        size: u32,
        interpolate: bool,
    ) {
        let fine = self.get_fine_size();
        assert!(start.x < fine.x);
        assert!(start.y < fine.y);
        assert!(end.x < fine.x);
        assert!(end.y < fine.y);
        assert!(size >= 2);
        let ray = GridRay::new(self.get_fine_tile_size(), start, end, size);
        assert!(ray.start.index == 0);
        assert!(ray.end.index == size);
        let mut current = ray.start;
        while current.index < size {
            let next = next_grid_intersection(&ray, &current);
            self.scan_tile_line(current, next, buffer, size, interpolate);
            current = next;
        }
    }
}
