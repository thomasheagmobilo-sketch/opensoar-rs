// SPDX-License-Identifier: GPL-2.0-or-later
// Übersetzt aus OpenSoar/XCSoar (Copyright The XCSoar Project)

//! InfoBoxes/Data.hpp/.cpp, Format.cpp, Units.cpp: `InfoBoxData` mit drei `StaticString<32>`.
use basis_core::Unit;
use basis_core::units::units::current;
use einheiten::angle_fmt::{format_angle_delta, format_bearing};
use einheiten::cfmt::{Arg, sprintf};
use einheiten::glide_ratio::format_glide_ratio;
use einheiten::time_fmt::format_time_two_lines;
use einheiten::user_units as uu;
use math_core::Angle;
use profile_core::utf8::crop_incomplete_utf8;

pub const CAP: usize = 32;
pub const COLOR_COUNT: u32 = 6;

/// StaticString<32>: Bytes bis zum ersten NUL.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Str32 {
    b: [u8; CAP],
}

impl Default for Str32 {
    fn default() -> Self {
        Self { b: [0; CAP] }
    }
}

impl Str32 {
    pub fn get(&self) -> &[u8] {
        let n = self.b.iter().position(|&c| c == 0).unwrap_or(CAP);
        &self.b[..n]
    }
    pub fn clear(&mut self) {
        self.b[0] = 0;
    }
    /// CopyString(dest, capacity, src): Abschneiden auf capacity-1 Bytes (stoppt an NUL), ohne UTF-8-Kürzung.
    pub fn assign(&mut self, src: &[u8]) {
        let n = src.iter().position(|&c| c == 0).unwrap_or(src.len()).min(CAP - 1);
        self.b[..n].copy_from_slice(&src[..n]);
        self.b[n] = 0;
    }
    pub fn crop_incomplete_utf8(&mut self) {
        crop_incomplete_utf8(&mut self.b);
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct InfoBoxData {
    pub custom: u64,
    pub content_serial: u32,
    pub title: Str32,
    pub value: Str32,
    pub comment: Str32,
    pub value_unit: Unit,
    pub title_color: u8,
    pub value_color: u8,
    pub comment_color: u8,
}

impl Default for InfoBoxData {
    fn default() -> Self {
        Self {
            custom: 0,
            content_serial: 0,
            title: Str32::default(),
            value: Str32::default(),
            comment: Str32::default(),
            value_unit: Unit::Undefined,
            title_color: 0,
            value_color: 0,
            comment_color: 0,
        }
    }
}

/// fmt-Formatierung "{:W.Pf}" (W,P wie angegeben): NaN/Inf wie fmt ("nan"/"-nan"/"inf"/"-inf"), sonst printf-gleich.
pub fn fmt_f(width: usize, prec: usize, v: f64) -> Vec<u8> {
    if v.is_nan() || v.is_infinite() {
        let neg = v.is_sign_negative();
        let s = format!("{}{}", if neg { "-" } else { "" }, if v.is_nan() { "nan" } else { "inf" });
        return format!("{:>w$}", s, w = width).into_bytes();
    }
    sprintf(&format!("%{}.{}f", width, prec), &[Arg::f(v)])
}

/// fmt-Formatierung "{:0Wd}" bzw. "{}" (width 0)
pub fn fmt_i(zero_width: usize, v: i64) -> Vec<u8> {
    if zero_width == 0 {
        v.to_string().into_bytes()
    } else {
        sprintf(&format!("%0{}d", zero_width), &[Arg::i(v)])
    }
}

impl InfoBoxData {
    pub fn clear(&mut self) {
        self.title.clear();
        self.set_invalid();
    }
    pub fn set_custom(&mut self, c: u64) {
        self.custom = c;
        self.value.clear();
    }
    pub fn set_invalid(&mut self) {
        self.custom = 0;
        self.set_all_colors(0);
        self.set_value_invalid();
        self.set_value_unit(Unit::Undefined);
        self.set_comment_invalid();
    }
    pub fn set_value_invalid(&mut self) {
        self.set_value_color(0);
        self.set_value(b"---");
        self.set_value_unit(Unit::Undefined);
    }
    pub fn set_comment_invalid(&mut self) {
        self.comment.clear();
    }
    pub fn set_title(&mut self, s: &[u8]) {
        self.title.assign(s);
        self.title.crop_incomplete_utf8();
    }
    pub fn set_value(&mut self, s: &[u8]) {
        self.value.assign(s);
    }
    pub fn set_comment(&mut self, s: &[u8]) {
        self.comment.assign(s);
        self.comment.crop_incomplete_utf8();
    }
    /// FmtTitle: vformat_to_n(capacity-1) und CropIncompleteUTF8
    pub fn fmt_title(&mut self, s: &[u8]) {
        self.title.assign(s);
        self.title.crop_incomplete_utf8();
    }
    pub fn fmt_value(&mut self, s: &[u8]) {
        self.value.assign(s);
        self.value.crop_incomplete_utf8();
    }
    pub fn fmt_comment(&mut self, s: &[u8]) {
        self.comment.assign(s);
        self.comment.crop_incomplete_utf8();
    }
    pub fn set_value_unit(&mut self, u: Unit) {
        self.value_unit = u;
    }
    pub fn set_title_color(&mut self, c: u32) {
        assert!(c < COLOR_COUNT);
        self.title_color = c as u8;
    }
    pub fn set_value_color(&mut self, c: u32) {
        assert!(c < COLOR_COUNT);
        self.value_color = c as u8;
    }
    pub fn set_comment_color(&mut self, c: u32) {
        assert!(c < COLOR_COUNT);
        self.comment_color = c as u8;
    }
    pub fn set_all_colors(&mut self, c: u32) {
        self.set_title_color(c);
        self.set_value_color(c);
        self.set_comment_color(c);
    }

    // ---- Format.cpp
    pub fn set_value_angle(&mut self, a: Angle, suffix: &[u8]) {
        self.value.assign(&format_bearing(CAP, a, Some(suffix)));
    }
    pub fn set_value_from_bearing_difference(&mut self, d: Angle) {
        self.value.assign(&format_angle_delta(CAP, d));
    }
    pub fn set_value_from_glide_ratio(&mut self, gr: f64) {
        self.value.assign(&format_glide_ratio(CAP, gr));
        self.set_value_unit(Unit::Gradient);
    }
    pub fn set_comment_angle(&mut self, a: Angle, suffix: &[u8]) {
        self.comment.assign(&format_bearing(CAP, a, Some(suffix)));
    }
    pub fn set_comment_from_bearing_difference(&mut self, d: Angle) {
        self.comment.assign(&format_angle_delta(CAP, d));
    }
    pub fn set_value_from_time_two_lines(&mut self, seconds: i64) {
        let (a, b) = format_time_two_lines(seconds);
        self.value.assign(&a);
        self.comment.assign(&b);
    }
    pub fn set_value_from_percent(&mut self, dd: f64) {
        self.fmt_value(&fmt_i(0, dd as i32 as i64));
        self.set_value_unit(Unit::Percent);
    }
    pub fn set_comment_from_percent(&mut self, dd: f64) {
        let mut s = fmt_i(0, dd as i32 as i64);
        s.extend_from_slice(b" %");
        self.fmt_comment(&s);
    }
    pub fn set_value_from_voltage(&mut self, dd: f64) {
        self.fmt_value(&fmt_f(2, 1, dd));
        self.set_value_unit(Unit::Volt);
    }

    // ---- Units.cpp
    pub fn set_value_from_distance(&mut self, v: f64) {
        let (s, u) = uu::format_user_distance_smart_unit(v, false, 0.0, 100.0);
        self.value.assign(&s);
        self.set_value_unit(u);
    }
    pub fn set_value_from_altitude(&mut self, v: f64) {
        self.value.assign(&uu::format_user_altitude(v, false));
        self.set_value_unit(current().altitude_unit);
    }
    pub fn set_value_from_arrival(&mut self, v: f64) {
        self.value.assign(&uu::format_relative_user_altitude(v, false));
        self.set_value_unit(current().altitude_unit);
    }
    pub fn set_value_from_speed(&mut self, v: f64, precision: bool) {
        self.value.assign(&uu::format_user_speed(v, false, precision));
        self.set_value_unit(current().speed_unit);
    }
    pub fn set_value_from_task_speed(&mut self, v: f64, precision: bool) {
        self.value.assign(&uu::format_user_task_speed(v, false, precision));
        self.set_value_unit(current().task_speed_unit);
    }
    pub fn set_comment_from_distance(&mut self, v: f64) {
        let (s, _) = uu::format_user_distance_smart_unit(v, true, 0.0, 100.0);
        self.comment.assign(&s);
    }
    pub fn set_comment_from_alternate_altitude(&mut self, v: f64) {
        self.comment.assign(&uu::format_alternate_user_altitude(v, true));
    }
    pub fn set_comment_from_speed(&mut self, v: f64, precision: bool) {
        self.comment.assign(&uu::format_user_speed(v, true, precision));
    }
    pub fn set_comment_from_task_speed(&mut self, v: f64, precision: bool) {
        self.comment.assign(&uu::format_user_task_speed(v, true, precision));
    }
    pub fn set_comment_from_vertical_speed(&mut self, v: f64, include_sign: bool) {
        self.comment.assign(&uu::format_user_vertical_speed(v, true, include_sign));
    }
}

#[cfg(test)]
mod tests_utf8 {
    use super::*;

    /// fmt_value bekommt im Differenztest nur ASCII aus Zahlformatierern; die UTF-8-Kürzung
    /// (CropIncompleteUTF8 nach vformat_to_n) wird deshalb hier direkt geprüft.
    #[test]
    fn fmt_value_kuerzt_unvollstaendiges_utf8() {
        let mut d = InfoBoxData::default();
        // 30 ASCII-Bytes + "ä" (2 Bytes) -> Abschneiden auf 31 Bytes trennt das "ä".
        let mut s = vec![b'a'; 30];
        s.extend_from_slice("äb".as_bytes());
        d.fmt_value(&s);
        assert_eq!(d.value.get(), &s[..30]);
        assert!(core::str::from_utf8(d.value.get()).is_ok());
    }
}
