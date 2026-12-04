// SPDX-License-Identifier: GPL-2.0-or-later
// Übersetzt aus OpenSoar/XCSoar (Copyright The XCSoar Project)

use geo_core::{
    convex_hull, double_distance, find_latitude_longitude, projected_distance, GeoBounds, GeoClip,
    GeoEllipse, GeoPoint, GeoQuadrilateral, GeoVector, SearchPoint, SearchPointVector, SpeedVector,
    UTM, FAISphere,
};
use geo_core::flat::{
    AFlatGeoPoint, FlatBoundingBox, FlatEllipse, FlatGeoPoint, FlatLine, FlatPoint, FlatProjection,
    FlatRay, TaskProjection,
};
use geo_core::geoid::egm96;
use geo_core::memento::{DistanceMemento, GeoVectorMemento};
use math_core::Angle;
use std::io::{self, BufRead};

fn double_to_hex(x: f64) -> String {
    format!("{:016x}", x.to_bits())
}

fn hex_to_double(s: &str) -> f64 {
    f64::from_bits(u64::from_str_radix(s, 16).unwrap())
}

struct Args<'a> {
    it: std::str::SplitWhitespace<'a>,
}

impl<'a> Args<'a> {
    fn new(line: &'a str) -> Self {
        Self { it: line.split_whitespace() }
    }

    fn n(&mut self) -> f64 {
        hex_to_double(self.it.next().unwrap())
    }

    fn a(&mut self) -> Angle {
        Angle::native(self.n())
    }

    fn i(&mut self) -> i32 {
        self.it.next().unwrap().parse().unwrap()
    }

    fn u(&mut self) -> u32 {
        self.it.next().unwrap().parse().unwrap()
    }

    fn di(&mut self) -> f64 {
        self.it.next().unwrap().parse::<i64>().unwrap() as f64
    }

    fn gp(&mut self) -> GeoPoint {
        GeoPoint::new(self.a(), self.a())
    }

    fn fgp(&mut self) -> FlatGeoPoint {
        FlatGeoPoint::new(self.i(), self.i())
    }

    fn bounds(&mut self) -> GeoBounds {
        GeoBounds::from_angles(self.a(), self.a(), self.a(), self.a())
    }
}

fn d(out: &mut Vec<String>, x: f64) {
    out.push(double_to_hex(x));
}

fn i(out: &mut Vec<String>, x: i32) {
    out.push(x.to_string());
}

fn u(out: &mut Vec<String>, x: u32) {
    out.push(x.to_string());
}

fn b(out: &mut Vec<String>, x: bool) {
    out.push((x as u8).to_string());
}

fn g(out: &mut Vec<String>, p: GeoPoint) {
    d(out, p.longitude.native_value());
    d(out, p.latitude.native_value());
}

fn f(out: &mut Vec<String>, p: FlatPoint) {
    d(out, p.x);
    d(out, p.y);
}

fn fi(out: &mut Vec<String>, p: FlatGeoPoint) {
    i(out, p.x);
    i(out, p.y);
}

fn bounds(out: &mut Vec<String>, bb: GeoBounds) {
    d(out, bb.get_west().native_value());
    d(out, bb.get_east().native_value());
    d(out, bb.get_south().native_value());
    d(out, bb.get_north().native_value());
}

fn fbb(out: &mut Vec<String>, bb: &FlatBoundingBox) {
    fi(out, bb.get_lower_left());
    fi(out, bb.get_upper_right());
}

fn point_pair(out: &mut Vec<String>, pair: Option<(FlatPoint, FlatPoint)>) {
    match pair {
        Some((p1, p2)) => {
            u(out, 2);
            f(out, p1);
            f(out, p2);
        }
        None => u(out, 0),
    }
}

fn main() {
    let stdin = io::stdin();

    for line in stdin.lock().lines() {
        let line = line.unwrap();
        let mut a = Args::new(&line);
        let cmd = match a.it.next() {
            Some(c) => c,
            None => continue,
        };
        let mut o: Vec<String> = Vec::new();

        match cmd {
            "distance" => {
                let p1 = a.gp();
                let p2 = a.gp();
                d(&mut o, p1.distance(&p2));
            }
            "bearing" => {
                let p1 = a.gp();
                let p2 = a.gp();
                d(&mut o, p1.bearing(&p2).native_value());
            }
            "distancebearing" => {
                let p1 = a.gp();
                let p2 = a.gp();
                let v = p1.distance_bearing(&p2);
                d(&mut o, v.distance);
                d(&mut o, v.bearing.native_value());
            }
            "distances" => {
                let p1 = a.gp();
                let p2 = a.gp();
                d(&mut o, p1.distance_s(&p2));
            }
            "bearings" => {
                let p1 = a.gp();
                let p2 = a.gp();
                d(&mut o, p1.bearing_s(&p2).native_value());
            }
            "intermediatepoint" => {
                let p1 = a.gp();
                let p2 = a.gp();
                let dist = a.n();
                g(&mut o, p1.intermediate_point(&p2, dist));
            }
            "middle" => {
                let p1 = a.gp();
                let p2 = a.gp();
                g(&mut o, p1.middle(&p2));
            }
            "findlatlong" => {
                let p1 = a.gp();
                let bearing = a.a();
                let dist = a.n();
                g(&mut o, find_latitude_longitude(&p1, bearing, dist));
            }
            "projecteddistance" => {
                let p1 = a.gp();
                let p2 = a.gp();
                let p3 = a.gp();
                d(&mut o, projected_distance(&p1, &p2, &p3));
            }
            "doubledistance" => {
                let p1 = a.gp();
                let p2 = a.gp();
                let p3 = a.gp();
                d(&mut o, double_distance(&p1, &p2, &p3));
            }
            "faisphere_dist_to_angle" => {
                d(&mut o, FAISphere::earth_distance_to_angle(a.n()).native_value());
            }
            "faisphere_angle_to_dist" => {
                d(&mut o, FAISphere::angle_to_earth_distance(a.a()));
            }
            "geoid" => {
                d(&mut o, egm96::lookup_separation(&a.gp()));
            }
            "utmfromgeo" => {
                let utm = UTM::from_geo_point(a.gp());
                i(&mut o, utm.zone_number as i32);
                i(&mut o, utm.zone_letter as i32);
                d(&mut o, utm.easting);
                d(&mut o, utm.northing);
            }
            "utmto" => {
                let zone = a.i() as u8;
                let letter = char::from(a.i() as u8);
                let easting = a.n();
                let northing = a.n();
                g(&mut o, UTM::new(zone, letter, easting, northing).to_geo_point());
            }
            "geovector" => {
                let p1 = a.gp();
                let p2 = a.gp();
                let v = GeoVector::from_points(&p1, &p2);
                d(&mut o, v.distance);
                d(&mut o, v.bearing.native_value());
                g(&mut o, v.end_point(&p1));
                g(&mut o, v.mid_point(&p1));
                b(&mut o, v.is_valid());
            }
            "speedvector" | "speedvectorbn" => {
                let (x, y) = if cmd == "speedvector" {
                    (a.n(), a.n())
                } else {
                    let bearing = a.a();
                    let norm = a.n();
                    (norm * bearing.sin(), norm * bearing.cos())
                };
                let v = SpeedVector::from_xy(x, y);
                d(&mut o, v.bearing.native_value());
                d(&mut o, v.norm);
                d(&mut o, v.reciprocal().bearing.native_value());
                b(&mut o, v.is_zero());
                b(&mut o, v.is_non_zero());
            }
            "geobounds" => {
                let bb = a.bounds();
                bounds(&mut o, bb);
                d(&mut o, bb.get_width().native_value());
                d(&mut o, bb.get_height().native_value());
                b(&mut o, bb.is_valid());
                b(&mut o, bb.check());
                b(&mut o, bb.is_empty());
                d(&mut o, bb.get_geo_width());
                d(&mut o, bb.get_geo_height());
                g(&mut o, bb.get_center());
                d(&mut o, bb.scale(2.0).get_west().native_value());
                d(&mut o, bb.scale(2.0).get_east().native_value());
            }
            "geoboundsextend" => {
                let mut bb = a.bounds();
                let p = a.gp();
                let inner = a.bounds();
                b(&mut o, bb.extend(p));
                bounds(&mut o, bb);
                b(&mut o, bb.is_inside_angle(p.longitude, p.latitude));
                b(&mut o, bb.is_inside_point(p));
                b(&mut o, bb.overlaps(&inner));
                b(&mut o, bb.intersect_with(&inner));
                d(&mut o, bb.get_west().native_value());
                d(&mut o, bb.get_east().native_value());
            }
            "quadbounds" => {
                let q = GeoQuadrilateral {
                    top_left: a.gp(),
                    top_right: a.gp(),
                    bottom_left: a.gp(),
                    bottom_right: a.gp(),
                };
                bounds(&mut o, q.get_bounds());
                b(&mut o, q.is_defined());
                b(&mut o, q.check());
            }
            "geoclipline" => {
                let bb = a.bounds();
                let mut p1 = a.gp();
                let mut p2 = a.gp();
                let clip = GeoClip::new(bb);
                b(&mut o, clip.clip_line(&mut p1, &mut p2));
                g(&mut o, p1);
                g(&mut o, p2);
            }
            "geoclippoly" => {
                let bb = a.bounds();
                let n = a.u() as usize;
                let mut src = Vec::with_capacity(n);
                for _ in 0..n {
                    src.push(a.gp());
                }
                let clipped = GeoClip::new(bb).clip_polygon(&src);
                u(&mut o, clipped.len() as u32);
                for point in clipped {
                    g(&mut o, point);
                }
            }
            "geoellipse" => {
                let f1 = a.gp();
                let f2 = a.gp();
                let p = a.gp();
                let t = a.n();
                let p2 = a.gp();
                let mut proj = FlatProjection::default();
                proj.set_center(f1);
                let ell = GeoEllipse::new(&f1, &f2, &p, &proj);
                g(&mut o, ell.parametric(t));
                match ell.intersect_extended(&p2) {
                    Some((p1, p2)) => {
                        u(&mut o, 2);
                        g(&mut o, p1);
                        g(&mut o, p2);
                    }
                    None => u(&mut o, 0),
                }
            }
            "flatgeopoint" => {
                let p1 = a.fgp();
                let p2 = a.fgp();
                let t = a.n();
                u(&mut o, p1.distance(&p2));
                u(&mut o, p1.distance_squared(&p2));
                i(&mut o, p1.cross_product(p2));
                i(&mut o, p1.dot_product(p2));
                fi(&mut o, p1.scaled(t));
                b(&mut o, p1.sort(&p2));
            }
            "aflatgeopoint" => {
                let mut p1 = AFlatGeoPoint::new(a.i(), a.i(), a.i());
                let mut p2 = AFlatGeoPoint::new(a.i(), a.i(), a.i());
                p1.round_location();
                p2.round_location();
                i(&mut o, p1.point.x);
                i(&mut o, p1.point.y);
                i(&mut o, p1.altitude);
                b(&mut o, p1.sort(&p2));
            }
            "flatpoint" => {
                let p = FlatPoint::new(a.di(), a.di());
                let q = FlatPoint::new(a.di(), a.di());
                let angle = a.a();
                let mut r = p;
                r.rotate(angle);
                f(&mut o, r);
                d(&mut o, p.distance(q));
                d(&mut o, p.magnitude());
                d(&mut o, p.cross_product(q));
                d(&mut o, p.dot_product(q));
                f(&mut o, p.half());
                let mut s = p;
                s.multiply_y(2.0);
                d(&mut o, s.y);
            }
            "flatline" => {
                let line = FlatLine::new(
                    FlatPoint::new(a.di(), a.di()),
                    FlatPoint::new(a.di(), a.di()),
                );
                let r = a.n();
                let center = FlatPoint::new(a.di(), a.di());
                let angle = a.a();
                d(&mut o, line.get_angle().native_value());
                d(&mut o, line.distance());
                d(&mut o, line.cross_product());
                d(&mut o, line.get_squared_distance());
                f(&mut o, line.get_middle());
                point_pair(&mut o, line.intersect_origin_circle(r));
                point_pair(&mut o, line.intersect_circle(r, center));
                let mut rotated = line;
                rotated.rotate(angle);
                f(&mut o, rotated.a);
                f(&mut o, rotated.b);
            }
            "flatray" => {
                let ray = FlatRay::new(a.fgp(), a.fgp());
                let t = a.n();
                let other = FlatRay::new(a.fgp(), a.fgp());
                u(&mut o, ray.magnitude());
                fi(&mut o, ray.parametric(t));
                d(&mut o, ray.intersects(&other));
                b(&mut o, ray.intersects_distinct(&other));
                d(&mut o, ray.distinct_intersection(&other));
            }
            "flatellipse" => {
                let ell = FlatEllipse::new(
                    FlatPoint::new(a.di(), a.di()),
                    FlatPoint::new(a.di(), a.di()),
                    FlatPoint::new(a.di(), a.di()),
                );
                let t = a.n();
                let p = FlatPoint::new(a.di(), a.di());
                f(&mut o, ell.parametric(t));
                point_pair(&mut o, ell.intersect_extended(p));
            }
            "flatbbox" => {
                let mut bb = FlatBoundingBox::new(a.fgp(), a.fgp());
                let p = a.fgp();
                let offset = a.fgp();
                let ray = FlatRay::new(a.fgp(), a.fgp());
                let other = FlatBoundingBox::new(a.fgp(), a.fgp());
                u(&mut o, bb.square_distance_to(p));
                u(&mut o, bb.distance(&other));
                b(&mut o, bb.is_inside(p));
                b(&mut o, bb.overlaps(&other));
                fi(&mut o, bb.get_center());
                u(&mut o, bb.get_width());
                u(&mut o, bb.get_height());
                b(&mut o, bb.intersects(&ray));
                bb.expand(p);
                fi(&mut o, bb.get_lower_left());
                fi(&mut o, bb.get_upper_right());
                bb.grow(2);
                fi(&mut o, bb.get_lower_left());
                fi(&mut o, bb.get_upper_right());
                bb.merge(&other);
                fi(&mut o, bb.get_lower_left());
                fi(&mut o, bb.get_upper_right());
                bb.shift(offset);
                fi(&mut o, bb.get_lower_left());
                fi(&mut o, bb.get_upper_right());
            }
            "flatprojection" => {
                let mut proj = FlatProjection::default();
                proj.set_center(a.gp());
                let p = a.gp();
                let range = a.n();
                let delta_lat = a.a();
                let delta_lon = a.a();
                d(&mut o, proj.get_approximate_scale());
                fi(&mut o, proj.project_integer(&p));
                f(&mut o, proj.project_float(&p));
                g(&mut o, proj.unproject_integer(proj.project_integer(&p)));
                g(&mut o, proj.unproject_float(proj.project_float(&p)));
                d(&mut o, proj.project_range_float(range));
                i(&mut o, proj.project_range_integer(range));
                let center = proj.get_center();
                let bb = GeoBounds::from_angles(
                    center.latitude + delta_lat,
                    center.longitude + delta_lon,
                    center.latitude - delta_lat,
                    center.longitude - delta_lon,
                );
                let projected = proj.project(&bb);
                fbb(&mut o, &projected);
                bounds(&mut o, proj.unproject_bounds(&projected));
                fbb(&mut o, &proj.project_square(p, range));
                b(&mut o, proj.is_valid());
            }
            "taskprojection" => {
                let bb = a.bounds();
                let reference = a.gp();
                let scan = a.gp();
                let mut tp = TaskProjection::new(bb);
                g(&mut o, tp.projection.get_center());
                bounds(&mut o, tp.get_bounds());
                d(&mut o, tp.approx_radius());
                b(&mut o, tp.scan(scan));
                b(&mut o, tp.update());
                g(&mut o, tp.projection.get_center());
                tp.reset(reference);
                b(&mut o, tp.projection.is_valid());
                bounds(&mut o, tp.get_bounds());
                b(&mut o, tp.scan(scan));
                b(&mut o, tp.update());
                g(&mut o, tp.projection.get_center());
            }
            "graham" => {
                let n = a.u() as usize;
                let mut v = SearchPointVector::new();
                for _ in 0..n {
                    v.push(SearchPoint::new(a.gp()));
                }
                let tolerance = a.n();
                b(&mut o, convex_hull::prune_interior(&mut v, tolerance));
                u(&mut o, v.len() as u32);
                for point in &v.points {
                    g(&mut o, point.get_location());
                }
            }
            "polygongeo" => {
                let n = a.u() as usize;
                let mut v = SearchPointVector::new();
                for _ in 0..n {
                    v.push(SearchPoint::new(a.gp()));
                }
                let p = a.gp();
                b(&mut o, convex_hull::polygon_interior_geo(&p, &v.points));
            }
            "polygonflat" => {
                let n = a.u() as usize;
                let mut v = SearchPointVector::new();
                for _ in 0..n {
                    v.push(SearchPoint::new_with_flat(GeoPoint::invalid(), a.fgp()));
                }
                let p = a.fgp();
                b(&mut o, convex_hull::polygon_interior_flat(&p, &v.points));
            }
            "searchpoint" => {
                let mut proj = FlatProjection::default();
                proj.set_center(a.gp());
                let loc = a.gp();
                let flat = a.fgp();
                let projected = SearchPoint::new_projected(loc, &proj);
                let from_flat = SearchPoint::from_flat(flat, &proj);
                let fixed = SearchPoint::new_with_flat(loc, flat);
                fi(&mut o, projected.get_flat_location());
                fi(&mut o, from_flat.get_flat_location());
                u(&mut o, fixed.flat_distance_to(&from_flat));
                u(&mut o, fixed.flat_square_distance_to(&from_flat));
                d(&mut o, fixed.distance_to(&loc));
                b(&mut o, fixed.is_valid());
                b(&mut o, fixed.equals(&projected));
            }
            "searchpointvector" => {
                let mut proj = FlatProjection::default();
                proj.set_center(a.gp());
                let n = a.u() as usize;
                let mut v = SearchPointVector::new();
                for _ in 0..n {
                    v.push(SearchPoint::new_projected(a.gp(), &proj));
                }
                let flat_query = a.fgp();
                let geo_query = a.gp();
                let ray = FlatRay::new(a.fgp(), a.fgp());
                b(&mut o, v.is_inside_geo(&geo_query));
                b(&mut o, v.is_inside_flat(&flat_query));
                fi(&mut o, v.nearest_point(&flat_query));
                i(&mut o, v.nearest_index_convex(&flat_query).map(|x| x as i32).unwrap_or(-1));
                fbb(&mut o, &v.calculate_boundingbox());
                bounds(&mut o, v.calculate_geo_bounds());
                b(&mut o, v.intersects_with(&ray));
                i(&mut o, if n == 0 { 0 } else { v.next_circular(0) as i32 });
                i(&mut o, if n == 0 { 0 } else { v.previous_circular(0) as i32 });
                b(&mut o, v.prune_interior());
                u(&mut o, v.len() as u32);
            }
            "distancememento" => {
                let p1 = a.gp();
                let p2 = a.gp();
                let p3 = a.gp();
                let m = DistanceMemento::new();
                d(&mut o, m.distance(&p1, &p2));
                d(&mut o, m.distance(&p1, &p2));
                d(&mut o, m.distance(&p1, &p3));
            }
            "geovectormemento" => {
                let p1 = a.gp();
                let p2 = a.gp();
                let p3 = a.gp();
                let m = GeoVectorMemento::new();
                let v1 = m.calc(&p1, &p2);
                d(&mut o, v1.distance);
                d(&mut o, v1.bearing.native_value());
                let v2 = m.calc(&p1, &p2);
                d(&mut o, v2.distance);
                d(&mut o, v2.bearing.native_value());
                let v3 = m.calc(&p1, &p3);
                d(&mut o, v3.distance);
                d(&mut o, v3.bearing.native_value());
            }
            "covx" => {
                let sub = a.it.next().unwrap();
                match sub {
                    "gp" => {
                        let p = a.gp(); let q = a.gp(); let t = a.n();
                        g(&mut o, p.parametric(&q, t)); g(&mut o, p.interpolate(&q, t));
                        g(&mut o, p * t); g(&mut o, p + q); g(&mut o, p - q);
                        let mut c3 = p; c3 += q; g(&mut o, c3);
                    }
                    "sm" => {
                        let p = a.gp(); let q = a.gp(); let r = a.gp(); let br = a.a(); let dd = a.n();
                        g(&mut o, geo_core::find_latitude_longitude_s(&p, br, dd));
                        g(&mut o, geo_core::find_latitude_longitude_s(&p, br, 0.0));
                        d(&mut o, geo_core::projected_distance_s(&p, &q, &r));
                        d(&mut o, geo_core::projected_distance_s(&p, &p, &r));
                        d(&mut o, geo_core::projected_distance_s(&p, &q, &p));
                        let v = p.distance_bearing_s(&q); d(&mut o, v.distance); d(&mut o, v.bearing.native_value());
                        let v0 = p.distance_bearing_s(&p); d(&mut o, v0.distance); d(&mut o, v0.bearing.native_value());
                    }
                    "fl" => {
                        let x1 = a.n(); let y1 = a.n(); let x2 = a.n(); let y2 = a.n();
                        let x3 = a.n(); let y3 = a.n(); let x4 = a.n(); let y4 = a.n();
                        let l1 = FlatLine::new(FlatPoint::new(x1, y1), FlatPoint::new(x2, y2));
                        let l2 = FlatLine::new(FlatPoint::new(x3, y3), FlatPoint::new(x4, y4));
                        d(&mut o, l1.locate_point(FlatPoint::new(x3, y3))); d(&mut o, l1.dot_product(l2));
                        let l3 = l1 + FlatPoint::new(x3, y3); d(&mut o, l3.a.x); d(&mut o, l3.b.y);
                        let p = FlatPoint::new(x1, y1); let q = FlatPoint::new(x2, y2);
                        f(&mut o, p.scaled(x3)); f(&mut o, p + q); f(&mut o, p - q); f(&mut o, -p); f(&mut o, p / (x3 + 100.0));
                        let mut r = p; r -= q; f(&mut o, r);
                        let g1 = FlatGeoPoint::new(x1 as i32, y1 as i32);
                        fi(&mut o, -g1); i(&mut o, g1.dot_product(g1));
                    }
                    "bb" => {
                        let ll = a.fgp(); let ur = a.fgp(); let p0 = a.fgp(); let p1 = a.fgp();
                        let bb = FlatBoundingBox::new(FlatGeoPoint::new(ll.x.min(ur.x), ll.y.min(ur.y)),
                                                      FlatGeoPoint::new(ll.x.max(ur.x), ll.y.max(ur.y)));
                        let ray = FlatRay::new(p0, p1);
                        b(&mut o, bb.intersects(&ray));
                    }
                    "thin" => {
                        let mut proj = FlatProjection::default(); proj.set_center(a.gp());
                        let n = a.u(); let mx = a.u(); let tol = a.n();
                        let mut v = SearchPointVector::new();
                        for _ in 0..n { v.push(SearchPoint::new_projected(a.gp(), &proj)); }
                        let mut v2 = v.clone();
                        b(&mut o, v.thin_to_size(mx)); u(&mut o, v.len() as u32);
                        for s in v.iter() { fi(&mut o, s.get_flat_location()); }
                        b(&mut o, geo_core::convex_hull::graham_scan::prune_interior_with_tolerance(&mut v2, tol)); u(&mut o, v2.len() as u32);
                        for s in v2.iter() { fi(&mut o, s.get_flat_location()); }
                        let mut v3 = SearchPointVector::new();
                        v3.push(SearchPoint::new_projected(GeoPoint::new(Angle::native(0.1), Angle::native(0.2)), &proj));
                        fi(&mut o, v3.nearest_point(&FlatGeoPoint::new(5, 5)));
                    }
                    "gb" => {
                        let p = a.gp(); let q = a.gp(); let r = a.gp(); let s = a.gp();
                        let mut g1 = GeoBounds::from_point(p); g1.extend(q);
                        let mut g2 = GeoBounds::from_point(r); g2.extend(s);
                        b(&mut o, g1.is_inside_bounds(&g2)); b(&mut o, g1.is_inside_point(p)); g(&mut o, g1.get_south_east());
                        let mut g3 = GeoBounds::from_point(p); g3.set_invalid(); b(&mut o, g3.is_valid());
                        b(&mut o, GeoBounds::invalid().is_valid());
                    }
                    "deg" => {
                        let p = a.gp(); let q = a.gp(); let t = a.n(); let br = a.a(); let eps = a.n();
                        let near2 = GeoPoint::new(p.longitude + Angle::native(eps), p.latitude + Angle::native(eps));
                        g(&mut o, geo_core::intermediate_point(&p, &p, t)); g(&mut o, geo_core::intermediate_point(&p, &near2, t));
                        g(&mut o, geo_core::intermediate_point(&p, &q, t));
                        g(&mut o, geo_core::intermediate_point(&p, &p, -1.0)); g(&mut o, geo_core::intermediate_point(&p, &near2, -1.0)); d(&mut o, geo_core::double_distance(&p, &p, &q)); d(&mut o, geo_core::double_distance(&p, &q, &q));
                        d(&mut o, geo_core::projected_distance(&p, &q, &p)); d(&mut o, geo_core::projected_distance(&p, &p, &q));
                        g(&mut o, geo_core::find_latitude_longitude(&p, br, 0.0));
                        let mut g1 = GeoBounds::invalid(); b(&mut o, g1.extend(GeoPoint::invalid()));
                        g(&mut o, g1.get_center()); b(&mut o, g1.scale(2.0).is_valid());
                        let ev = SearchPointVector::new();
                        let mut pj = FlatProjection::default(); pj.set_center(p);
                        i(&mut o, 0); fi(&mut o, ev.nearest_point(&FlatGeoPoint::new(3, 4))); fbb(&mut o, &ev.calculate_boundingbox());
                        let mut dup = SearchPointVector::new(); let sp1 = SearchPoint::new_projected(p, &pj);
                        dup.push(sp1.clone()); dup.push(sp1.clone()); dup.push(SearchPoint::new_projected(q, &pj));
                        fi(&mut o, dup.nearest_point(&FlatGeoPoint::new(3, 4)));
                        let mut tie = SearchPointVector::new();
                        let ang = |x: f64| Angle::native(x);
                        tie.push(SearchPoint::new_projected(GeoPoint::new(p.longitude, p.latitude), &pj));
                        tie.push(SearchPoint::new_projected(GeoPoint::new(p.longitude, p.latitude + ang(0.01)), &pj));
                        tie.push(SearchPoint::new_projected(GeoPoint::new(p.longitude, p.latitude - ang(0.01)), &pj));
                        tie.push(SearchPoint::new_projected(GeoPoint::new(p.longitude + ang(0.01), p.latitude), &pj));
                        tie.push(SearchPoint::new_projected(GeoPoint::new(p.longitude - ang(0.01), p.latitude + ang(0.003)), &pj));
                        b(&mut o, tie.prune_interior()); u(&mut o, tie.len() as u32);
                        for s in tie.iter() { g(&mut o, s.get_location()); }
                    }
                    "circ" => {
                        let mut pj = FlatProjection::default(); pj.set_center(a.gp()); let n = a.u();
                        let mut v = SearchPointVector::new(); for _ in 0..n { v.push(SearchPoint::new_projected(a.gp(), &pj)); }
                        for idx in 0..v.len() { i(&mut o, v.next_circular(idx) as i32); i(&mut o, v.previous_circular(idx) as i32); }
                        i(&mut o, 0);
                    }
                    "misc" => {
                        let p = a.gp(); let q = a.gp(); let r = a.gp(); let dd = a.n(); let br = a.a(); let nn = a.n();
                        let al1 = a.i(); let al2 = a.i(); let fp = a.fgp();
                        let mut inv = p; inv.set_invalid(); g(&mut o, inv); b(&mut o, inv.is_valid());
                        d(&mut o, p.projected_distance(&q, &r));
                        let mut gv = geo_core::GeoVector::new(dd, br); gv.set_invalid(); d(&mut o, gv.distance); b(&mut o, gv.is_valid());
                        let mut pj = FlatProjection::default(); pj.set_center(q);
                        let mut sp = SearchPoint::new_projected(p, &pj); let sq = SearchPoint::new_projected(r, &pj);
                        sp.project(&pj); fi(&mut o, sp.get_flat_location());
                        let mut sv = SearchPointVector::new(); sv.push(sp.clone()); sv.push(sq.clone());
                        let mut pj2 = FlatProjection::default(); pj2.set_center(p); sv.project(&pj2);
                        fi(&mut o, sv[0].get_flat_location()); fi(&mut o, sv[1].get_flat_location());
                        sp.set_invalid(); b(&mut o, sp.is_valid());
                        let vv: math_core::Vector = geo_core::SpeedVector::new(br, nn).into(); d(&mut o, vv.x); d(&mut o, vv.y);
                        let ap = AFlatGeoPoint::new(fp.x, fp.y, al1); let aq = AFlatGeoPoint::new(fp.x, fp.y, al2);
                        b(&mut o, ap.sort(&aq)); b(&mut o, aq.sort(&ap));
                    }
                    "ovl" => {
                        let a1 = a.fgp(); let a2 = a.fgp(); let b1 = a.fgp(); let b2 = a.fgp();
                        let x = FlatBoundingBox::new(FlatGeoPoint::new(a1.x.min(a2.x), a1.y.min(a2.y)), FlatGeoPoint::new(a1.x.max(a2.x), a1.y.max(a2.y)));
                        let y = FlatBoundingBox::new(FlatGeoPoint::new(b1.x.min(b2.x), b1.y.min(b2.y)), FlatGeoPoint::new(b1.x.max(b2.x), b1.y.max(b2.y)));
                        b(&mut o, x.overlaps(&y)); b(&mut o, y.overlaps(&x));
                    }
                    _ => o.push("UNBEKANNT2".to_string()),
                }
            }
            "gxs" => {
                let p1 = a.gp();
                let p2 = a.gp();
                let ang = a.a();
                let dist = a.n();
                let p3 = a.gp();
                let (dd, bb) = geo_core::distance_bearing_s_double(&p1, &p2);
                d(&mut o, dd);
                d(&mut o, bb.unwrap().native_value());
                g(&mut o, geo_core::find_latitude_longitude_s(&p1, ang, dist));
                d(&mut o, geo_core::projected_distance_s(&p1, &p2, &p3));
            }
            "gxgp" => {
                let p = a.gp();
                let q = a.gp();
                let t = a.n();
                let r = a.gp();
                let mut n = a.gp();
                g(&mut o, p.parametric(&q, t));
                g(&mut o, p.interpolate(&q, t));
                g(&mut o, p * t);
                g(&mut o, p + q);
                let mut s = p;
                s += q;
                g(&mut o, s);
                g(&mut o, p - q);
                let mut iv = p;
                iv.set_invalid();
                b(&mut o, iv.is_valid());
                b(&mut o, p.is_valid());
                n.normalize();
                g(&mut o, n);
                let gv = p.distance_bearing_s(&q);
                d(&mut o, gv.distance);
                d(&mut o, gv.bearing.native_value());
                d(&mut o, r.projected_distance(&p, &q));
                let ap = geo_core::AGeoPoint::new(p, t);
                g(&mut o, ap.point);
                d(&mut o, ap.altitude);
            }
            "gxflat" => {
                let a1 = FlatPoint::new(a.di(), a.di());
                let a2 = FlatPoint::new(a.di(), a.di());
                let z = a.n();
                f(&mut o, a1.scaled(z));
                f(&mut o, a1 + a2);
                let mut s = a1;
                s -= a2;
                f(&mut o, s);
                f(&mut o, -a1);
                f(&mut o, a1 / z);
                let g1 = a.fgp();
                let g2 = a.fgp();
                o.push((g1.magnitude_squared() as i64).to_string());
                fi(&mut o, -g1);
                let l1 = FlatLine::new(a1, a2);
                let l2a = FlatPoint::new(a.di(), a.di());
                let l2b = FlatPoint::new(a.di(), a.di());
                let l2 = FlatLine::new(l2a, l2b);
                let pp = FlatPoint::new(a.di(), a.di());
                d(&mut o, l1.locate_point(pp));
                d(&mut o, l1.dot_product(l2));
                let ls = l1 + pp;
                f(&mut o, ls.a);
                f(&mut o, ls.b);
                let lm = l1 - pp;
                f(&mut o, lm.a);
                f(&mut o, lm.b);
                let al1 = a.i();
                let al2 = a.i();
                let ag1 = AFlatGeoPoint::from_point(g1, al1);
                let ag2 = AFlatGeoPoint::from_point(g2, al2);
                b(&mut o, ag1.sort(&ag2));
                b(&mut o, ag2.sort(&ag1));
                b(&mut o, ag1.sort(&ag1));
            }
            "gxbbox" => {
                let n = a.u();
                let mut v: Vec<FlatGeoPoint> = Vec::new();
                for _ in 0..n {
                    v.push(a.fgp());
                }
                let bb = FlatBoundingBox::from_points(&v);
                fbb(&mut o, &bb);
                let ray = FlatRay::new(a.fgp(), a.fgp());
                b(&mut o, bb.intersects(&ray));
            }
            "gxproj" => {
                let proj = FlatProjection::new(a.gp());
                let p = a.gp();
                g(&mut o, proj.get_center());
                d(&mut o, proj.get_approximate_scale());
                fi(&mut o, proj.project_integer(&p));
                f(&mut o, proj.project_float(&p));
                b(&mut o, proj.is_valid());
            }
            "gxtp" => {
                let mut tp = TaskProjection::default();
                let reference = a.gp();
                let sc = a.gp();
                tp.reset(reference);
                b(&mut o, tp.projection.is_valid());
                bounds(&mut o, tp.get_bounds());
                b(&mut o, tp.scan(sc));
                b(&mut o, tp.update());
                g(&mut o, tp.projection.get_center());
            }
            "gxspv" => {
                let mut proj = FlatProjection::default();
                proj.set_center(a.gp());
                let n = a.u() as usize;
                let mut pts: Vec<SearchPoint> = Vec::new();
                for _ in 0..n {
                    pts.push(SearchPoint::new(a.gp()));
                }
                let mut v = SearchPointVector::from(pts);
                let q = a.fgp();
                let gq = a.gp();
                let ray = FlatRay::new(a.fgp(), a.fgp());
                let m = a.u();
                let idx = a.u() as usize;
                v.project(&proj);
                for sp in v.iter() {
                    fi(&mut o, sp.flat_location);
                }
                fi(&mut o, v.nearest_point(&q));
                i(&mut o, v.nearest_index_convex(&q).map(|x| x as i32).unwrap_or(-1));
                fbb(&mut o, &v.calculate_boundingbox());
                bounds(&mut o, v.calculate_geo_bounds());
                if n >= 1 {
                    let k = idx % n;
                    i(&mut o, v.next_circular(k) as i32);
                    i(&mut o, v.previous_circular(k) as i32);
                    b(&mut o, v.is_inside_geo(&gq));
                    b(&mut o, v.is_inside_flat(&q));
                    b(&mut o, v.intersects_with(&ray));
                }
                b(&mut o, v.thin_to_size(m));
                u(&mut o, v.len() as u32);
            }
            "gxsp" => {
                let l = a.gp();
                let mut proj = FlatProjection::default();
                proj.set_center(a.gp());
                let sa = SearchPoint::invalid();
                b(&mut o, sa.is_valid());
                let mut sb = SearchPoint::new(l);
                b(&mut o, sb.is_valid());
                g(&mut o, sb.location);
                sb.project(&proj);
                fi(&mut o, sb.flat_location);
                sb.set_invalid();
                b(&mut o, sb.is_valid());
                let sd = SearchPoint::default();
                g(&mut o, sd.location);
            }
            "gxgv" => {
                let mut z = GeoVector::zero();
                d(&mut o, z.distance);
                d(&mut o, z.bearing.native_value());
                b(&mut o, z.is_valid());
                z.set_invalid();
                b(&mut o, z.is_valid());
                d(&mut o, z.distance);
                let ang = a.a();
                let nrm = a.n();
                let sv = SpeedVector::new(ang, nrm);
                d(&mut o, sv.bearing.native_value());
                d(&mut o, sv.norm);
                b(&mut o, sv.is_zero());
                let sz = SpeedVector::zero();
                d(&mut o, sz.norm);
                d(&mut o, sz.bearing.native_value());
                b(&mut o, sz.is_non_zero());
                let vv = math_core::Vector::from(sv);
                d(&mut o, (vv.x as f32) as f64);
                d(&mut o, (vv.y as f32) as f64);
                let u0 = GeoQuadrilateral::undefined();
                b(&mut o, u0.is_defined());
                g(&mut o, u0.top_left);
                g(&mut o, u0.top_right);
                g(&mut o, u0.bottom_left);
                g(&mut o, u0.bottom_right);
            }
            "gxmem" => {
                let p = a.gp();
                let q = a.gp();
                let m = DistanceMemento::default();
                d(&mut o, m.distance(&p, &q));
                let gm = GeoVectorMemento::default();
                let v = gm.calc(&p, &q);
                d(&mut o, v.distance);
                d(&mut o, v.bearing.native_value());
            }
            "gxbounds" => {
                let b1 = a.bounds();
                let b2 = a.bounds();
                let dd = GeoBounds::new_default();
                bounds(&mut o, dd);
                g(&mut o, b1.get_south_east());
                b(&mut o, b1.is_inside_bounds(&b2));
                b(&mut o, b1.is_valid());
                b(&mut o, b1.check());
                g(&mut o, b1.get_center());
                bounds(&mut o, b1.scale(0.5));
                bounds(&mut o, b1.scale(2.0));
                let mut inv = b1;
                inv.set_invalid();
                b(&mut o, inv.is_valid());
                g(&mut o, inv.get_center());
                bounds(&mut o, inv.scale(2.0));
            }
            "gxdb" => {
                let p = a.gp();
                let q = a.gp();
                let mut dd = 12345.5;
                let mut bb = Angle::native(0.5);
                geo_core::distance_bearing(&p, &q, Some(&mut dd), Some(&mut bb));
                d(&mut o, dd);
                d(&mut o, bb.native_value());
                let mut d2 = 12345.5;
                geo_core::distance_bearing(&p, &q, Some(&mut d2), None);
                d(&mut o, d2);
                let mut b2 = Angle::native(0.5);
                geo_core::distance_bearing(&p, &q, None, Some(&mut b2));
                d(&mut o, b2.native_value());
            }
            "gxover" => {
                let n1 = a.u();
                let mut v1: Vec<FlatGeoPoint> = Vec::new();
                for _ in 0..n1 {
                    v1.push(a.fgp());
                }
                let n2 = a.u();
                let mut v2: Vec<FlatGeoPoint> = Vec::new();
                for _ in 0..n2 {
                    v2.push(a.fgp());
                }
                let b1 = FlatBoundingBox::from_points(&v1);
                let b2 = FlatBoundingBox::from_points(&v2);
                b(&mut o, b1.overlaps(&b2));
                b(&mut o, b2.overlaps(&b1));
            }
            "gxext" => {
                let mut bb = a.bounds();
                let p = a.gp();
                let mut iv = GeoBounds::invalid();
                b(&mut o, bb.extend(GeoPoint::invalid()));
                bounds(&mut o, bb);
                b(&mut o, iv.extend(p));
                bounds(&mut o, iv);
                b(&mut o, bb.extend(p));
                bounds(&mut o, bb);
            }
            "gxgraham" => {
                let n = a.u() as usize;
                let mut v1 = SearchPointVector::new();
                let mut v2 = SearchPointVector::new();
                for _ in 0..n {
                    let sp = SearchPoint::new(a.gp());
                    v1.push(sp);
                    v2.push(sp);
                }
                let tolerance = a.n();
                b(&mut o, convex_hull::graham_scan::prune_interior_default(&mut v1));
                u(&mut o, v1.len() as u32);
                for point in &v1.points {
                    g(&mut o, point.get_location());
                }
                b(&mut o, convex_hull::graham_scan::prune_interior_with_tolerance(&mut v2, tolerance));
                u(&mut o, v2.len() as u32);
                for point in &v2.points {
                    g(&mut o, point.get_location());
                }
            }
            "gxsv0" => {
                let v = SearchPointVector::default();
                u(&mut o, v.len() as u32);
                b(&mut o, v.is_empty());
            }
            "gxsn" => {
                let p1 = a.gp();
                let p2 = a.gp();
                let mut dd = Angle::native(0.25);
                let mut bb = Angle::native(0.5);
                geo_core::distance_bearing_s_angle(&p1, &p2, None, Some(&mut bb));
                d(&mut o, bb.native_value());
                geo_core::distance_bearing_s_angle(&p1, &p2, Some(&mut dd), None);
                d(&mut o, dd.native_value());
                let mut d3 = Angle::native(0.25);
                let mut b3 = Angle::native(0.5);
                geo_core::distance_bearing_s_angle(&p1, &p2, Some(&mut d3), Some(&mut b3));
                d(&mut o, d3.native_value());
                d(&mut o, b3.native_value());
            }
            _ => o.push("UNBEKANNT".to_string()),
        }

        println!("{} {}", cmd, o.join(" "));
    }
}
