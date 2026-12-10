// SPDX-License-Identifier: GPL-2.0-or-later
// Übersetzt aus OpenSoar/XCSoar (Copyright The XCSoar Project)

use crate::{GeoBounds, GeoPoint};
use math_core::Angle;

const CLIP_LEFT_EDGE: u32 = 0x1;
const CLIP_RIGHT_EDGE: u32 = 0x2;
const CLIP_BOTTOM_EDGE: u32 = 0x4;
const CLIP_TOP_EDGE: u32 = 0x8;
const CLIP_LEFT_EQUALS: u32 = 0x10;
const CLIP_RIGHT_EQUALS: u32 = 0x20;
const CLIP_BOTTOM_EQUALS: u32 = 0x40;
const CLIP_TOP_EQUALS: u32 = 0x80;

fn clip_longitude(origin: GeoPoint, pt: GeoPoint, at: Angle) -> GeoPoint {
    let dx = pt.longitude - origin.longitude;
    let dy = pt.latitude - origin.latitude;

    let ex = at - origin.longitude;
    let ey = ex * (dy.native_value() / dx.native_value());

    GeoPoint::new(at, origin.latitude + ey)
}

fn clip_latitude(origin: GeoPoint, pt: GeoPoint, at: Angle) -> GeoPoint {
    let dx = pt.longitude - origin.longitude;
    let dy = pt.latitude - origin.latitude;

    let ey = at - origin.latitude;
    let ex = ey * (dx.native_value() / dy.native_value());

    GeoPoint::new(origin.longitude + ex, at)
}

fn is_equal(a: Angle, b: Angle) -> bool {
    (a.native_value() - b.native_value()).abs() < 1e-15
}

#[derive(Clone, Copy, Debug)]
struct ClipGeoPoint {
    point: GeoPoint,
    clip_code: u32,
}

impl ClipGeoPoint {
    fn new(point: GeoPoint) -> Self {
        Self { point, clip_code: 0 }
    }

    fn encode_x(&mut self, west: Angle, east: Angle) {
        let longitude = self.point.longitude;
        if longitude < west {
            self.clip_code = CLIP_LEFT_EDGE;
        } else if is_equal(longitude, west) {
            self.clip_code = CLIP_LEFT_EQUALS;
        } else if longitude > east {
            self.clip_code = CLIP_RIGHT_EDGE;
        } else if is_equal(longitude, east) {
            self.clip_code = CLIP_RIGHT_EQUALS;
        } else {
            self.clip_code = 0;
        }
    }

    fn encode_y(&mut self, south: Angle, north: Angle) {
        let latitude = self.point.latitude;
        if latitude < south {
            self.clip_code = CLIP_BOTTOM_EDGE;
        } else if is_equal(latitude, south) {
            self.clip_code = CLIP_BOTTOM_EQUALS;
        } else if latitude > north {
            self.clip_code = CLIP_TOP_EDGE;
        } else if is_equal(latitude, north) {
            self.clip_code = CLIP_TOP_EQUALS;
        } else {
            self.clip_code = 0;
        }
    }

    fn set_point(&mut self, point: GeoPoint) {
        self.point = point;
        self.clip_code = 0;
    }
}

fn clip_vertex_longitude(
    west: Angle,
    east: Angle,
    prev: &ClipGeoPoint,
    pt: &mut ClipGeoPoint,
    insert: &mut ClipGeoPoint,
    next: &ClipGeoPoint,
) -> u32 {
    let mut num_insert = 0;

    if pt.clip_code & CLIP_LEFT_EDGE != 0 {
        if prev.clip_code & (CLIP_LEFT_EDGE | CLIP_LEFT_EQUALS) != 0 {
            if next.clip_code & (CLIP_LEFT_EDGE | CLIP_LEFT_EQUALS) != 0 {
                return 0;
            }

            pt.set_point(clip_longitude(next.point, pt.point, west));
            pt.clip_code = CLIP_LEFT_EQUALS;
        } else {
            if next.clip_code & (CLIP_LEFT_EDGE | CLIP_LEFT_EQUALS) == 0 {
                insert.set_point(clip_longitude(next.point, pt.point, west));
                num_insert += 1;
            }

            pt.set_point(clip_longitude(prev.point, pt.point, west));
            pt.clip_code = CLIP_LEFT_EQUALS;
        }
    } else if pt.clip_code & CLIP_RIGHT_EDGE != 0 {
        if prev.clip_code & (CLIP_RIGHT_EDGE | CLIP_RIGHT_EQUALS) != 0 {
            if next.clip_code & (CLIP_RIGHT_EDGE | CLIP_RIGHT_EQUALS) != 0 {
                return 0;
            }

            pt.set_point(clip_longitude(next.point, pt.point, east));
            pt.clip_code = CLIP_RIGHT_EQUALS;
        } else {
            if next.clip_code & (CLIP_RIGHT_EDGE | CLIP_RIGHT_EQUALS) == 0 {
                insert.set_point(clip_longitude(next.point, pt.point, east));
                num_insert += 1;
            }

            pt.set_point(clip_longitude(prev.point, pt.point, east));
            pt.clip_code = CLIP_RIGHT_EQUALS;
        }
    }

    1 + num_insert
}

fn clip_vertex_latitude(
    south: Angle,
    north: Angle,
    prev: &ClipGeoPoint,
    pt: &mut ClipGeoPoint,
    insert: &mut ClipGeoPoint,
    next: &ClipGeoPoint,
) -> u32 {
    let mut num_insert = 0;

    if pt.clip_code & CLIP_BOTTOM_EDGE != 0 {
        if prev.clip_code & (CLIP_BOTTOM_EDGE | CLIP_BOTTOM_EQUALS) != 0 {
            if next.clip_code & (CLIP_BOTTOM_EDGE | CLIP_BOTTOM_EQUALS) != 0 {
                return 0;
            }

            pt.set_point(clip_latitude(next.point, pt.point, south));
            pt.clip_code = CLIP_BOTTOM_EQUALS;
        } else {
            if next.clip_code & (CLIP_BOTTOM_EDGE | CLIP_BOTTOM_EQUALS) == 0 {
                insert.set_point(clip_latitude(next.point, pt.point, south));
                num_insert += 1;
            }

            pt.set_point(clip_latitude(prev.point, pt.point, south));
            pt.clip_code = CLIP_BOTTOM_EQUALS;
        }
    } else if pt.clip_code & CLIP_TOP_EDGE != 0 {
        if prev.clip_code & (CLIP_TOP_EDGE | CLIP_TOP_EQUALS) != 0 {
            if next.clip_code & (CLIP_TOP_EDGE | CLIP_TOP_EQUALS) != 0 {
                return 0;
            }

            pt.set_point(clip_latitude(next.point, pt.point, north));
            pt.clip_code = CLIP_TOP_EQUALS;
        } else {
            if next.clip_code & (CLIP_TOP_EDGE | CLIP_TOP_EQUALS) == 0 {
                insert.set_point(clip_latitude(next.point, pt.point, north));
                num_insert += 1;
            }

            pt.set_point(clip_latitude(prev.point, pt.point, north));
            pt.clip_code = CLIP_TOP_EQUALS;
        }
    }

    1 + num_insert
}

fn clip_polygon_longitude(west: Angle, east: Angle, src: &[GeoPoint]) -> Vec<GeoPoint> {
    let src_length = src.len();

    let mut three = [
        ClipGeoPoint::new(src[src_length - 2]),
        ClipGeoPoint::new(src[src_length - 1]),
        ClipGeoPoint::new(GeoPoint::zero()),
    ];
    three[0].encode_x(west, east);
    three[1].encode_x(west, east);

    let mut dest = Vec::with_capacity(src_length * 3);
    let mut i = 0;

    while i < src_length {
        if i < src_length - 1 {
            three[2] = ClipGeoPoint::new(src[i]);
            three[2].encode_x(west, east);
        } else {
            if dest.is_empty() {
                return Vec::new();
            }

            three[2] = ClipGeoPoint::new(dest[0]);
            three[2].encode_x(west, east);
        }

        let prev = three[0];
        let next = three[2];
        let mut insert = ClipGeoPoint::new(GeoPoint::zero());
        let n = clip_vertex_longitude(west, east, &prev, &mut three[1], &mut insert, &next);

        if n == 0 {
            three[1] = three[2];
        } else if n == 1 {
            dest.push(three[1].point);
            three[0] = three[1];
            three[1] = three[2];
        } else if n == 2 {
            dest.push(three[1].point);
            three[0] = three[1];
            three[1] = insert;
            continue;
        }

        i += 1;
    }

    dest
}

fn clip_polygon_latitude(south: Angle, north: Angle, src: &[GeoPoint]) -> Vec<GeoPoint> {
    let src_length = src.len();

    let mut three = [
        ClipGeoPoint::new(src[src_length - 2]),
        ClipGeoPoint::new(src[src_length - 1]),
        ClipGeoPoint::new(GeoPoint::zero()),
    ];
    three[0].encode_y(south, north);
    three[1].encode_y(south, north);

    let mut dest = Vec::with_capacity(src_length * 3);
    let mut i = 0;

    while i < src_length {
        if i < src_length - 1 {
            three[2] = ClipGeoPoint::new(src[i]);
            three[2].encode_y(south, north);
        } else {
            if dest.is_empty() {
                return Vec::new();
            }

            three[2] = ClipGeoPoint::new(dest[0]);
            three[2].encode_y(south, north);
        }

        let prev = three[0];
        let next = three[2];
        let mut insert = ClipGeoPoint::new(GeoPoint::zero());
        let n = clip_vertex_latitude(south, north, &prev, &mut three[1], &mut insert, &next);

        if n == 0 {
            three[1] = three[2];
        } else if n == 1 {
            dest.push(three[1].point);
            three[0] = three[1];
            three[1] = three[2];
        } else if n == 2 {
            dest.push(three[1].point);
            three[0] = three[1];
            three[1] = insert;
            continue;
        }

        i += 1;
    }

    dest
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct GeoClip {
    bounds: GeoBounds,
    width: Angle,
}

impl GeoClip {
    pub fn new(bounds: GeoBounds) -> Self {
        let width = bounds.get_width();
        Self { bounds, width }
    }

    fn import_longitude(&self, l: Angle) -> Angle {
        (l - self.bounds.get_west()).as_delta()
    }

    fn import_point(&self, pt: GeoPoint) -> GeoPoint {
        GeoPoint::new(self.import_longitude(pt.longitude), pt.latitude)
    }

    fn export_point(&self, pt: GeoPoint) -> GeoPoint {
        GeoPoint::new(pt.longitude + self.bounds.get_west(), pt.latitude)
    }

    fn clip_encode_x(&self, x: Angle) -> u32 {
        if x < Angle::zero() {
            CLIP_LEFT_EDGE
        } else if x > self.width {
            CLIP_RIGHT_EDGE
        } else {
            0
        }
    }

    fn clip_encode_y(&self, y: Angle) -> u32 {
        if y < self.bounds.get_south() {
            CLIP_BOTTOM_EDGE
        } else if y > self.bounds.get_north() {
            CLIP_TOP_EDGE
        } else {
            0
        }
    }

    fn clip_encode(&self, pt: GeoPoint) -> u32 {
        self.clip_encode_x(pt.longitude) | self.clip_encode_y(pt.latitude)
    }

    pub fn clip_line(&self, a: &mut GeoPoint, b: &mut GeoPoint) -> bool {
        let zero = Angle::zero();

        let mut a2 = self.import_point(*a);
        let mut b2 = self.import_point(*b);

        let mut code1 = self.clip_encode(a2);
        let mut code2 = self.clip_encode(b2);

        let mut swapped = false;

        // Abweichung vom Original (w31): bei verdrehten Grenzen (Sued ueber Nord, kaputter Gelaende-Cache) kappt es
        // dort endlos abwechselnd oben und unten. Gueltige Grenzen brauchen hoechstens eine Handvoll Runden.
        for _ in 0..64 {
            if code1 | code2 == 0 {
                if swapped {
                    std::mem::swap(&mut a2, &mut b2);
                }
                *a = self.export_point(a2);
                *b = self.export_point(b2);
                return true;
            }

            if code1 & code2 != 0 {
                return false;
            }

            if code1 == 0 {
                swapped = !swapped;
                std::mem::swap(&mut a2, &mut b2);
                std::mem::swap(&mut code1, &mut code2);
            }

            if code1 & CLIP_LEFT_EDGE != 0 {
                a2 = clip_longitude(b2, a2, zero);
                code1 = self.clip_encode_y(a2.latitude);
            } else if code1 & CLIP_RIGHT_EDGE != 0 {
                a2 = clip_longitude(b2, a2, self.width);
                code1 = self.clip_encode_y(a2.latitude);
            } else if code1 & CLIP_BOTTOM_EDGE != 0 {
                a2 = clip_latitude(b2, a2, self.bounds.get_south());
                code1 = self.clip_encode_x(a2.longitude);
            } else if code1 & CLIP_TOP_EDGE != 0 {
                a2 = clip_latitude(b2, a2, self.bounds.get_north());
                code1 = self.clip_encode_x(a2.longitude);
            }
        }
        false
    }

    pub fn clip_polygon(&self, src: &[GeoPoint]) -> Vec<GeoPoint> {
        if src.len() < 3 {
            return Vec::new();
        }

        let imported: Vec<GeoPoint> = src.iter().map(|pt| self.import_point(*pt)).collect();

        let first_stage = clip_polygon_longitude(Angle::zero(), self.width, &imported);
        if first_stage.len() < 3 {
            return Vec::new();
        }

        let clipped = clip_polygon_latitude(
            self.bounds.get_south(),
            self.bounds.get_north(),
            &first_stage,
        );
        if clipped.len() < 3 {
            return Vec::new();
        }

        clipped
            .into_iter()
            .map(|pt| self.export_point(pt))
            .collect()
    }
}
