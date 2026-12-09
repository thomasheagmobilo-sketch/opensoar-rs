// SPDX-License-Identifier: GPL-2.0-or-later
// Übersetzt aus OpenSoar/XCSoar (Copyright The XCSoar Project)
// Formatter/NMEAFormatter.cpp: Welle k6 hat die Umsetzung vollständig (GPRMC, GPGGA, GPGSA, PGRMZ und Hilfen) in das
// Crate `einheiten` (Modul nmea_fmt, Differenzmodul k6_format) gelegt; hier bleiben nur die beiden lokalen printf-Hilfen
// von CaiLNav und die durchgereichten Namen (Differenzmodul devdrv/CaiLNav bleibt SUMME 0).
pub use einheiten::nmea_fmt::{
    format_date, format_gpgga, format_gpgsa, format_gprmc, format_latitude, format_longitude, format_pgrmz, format_time,
    format_variation,
};

/// snprintf(buffer, size, ...): schneidet auf size-1 Bytes ab (nur ASCII-Ausgaben; size ist stets eine Konstante >= 20).
pub fn snprintf_trunc(mut s: String, size: usize) -> String {
    if s.len() > size - 1 {
        s.truncate(size - 1);
    }
    s
}

/// printf("%0<width>.1f"): nichtendliche Werte werden von printf nie mit Nullen aufgefüllt.
pub fn pf_zero_1(width: usize, v: f64) -> String {
    if v.is_nan() {
        format!("{:>w$}", "nan", w = width)
    } else if v.is_infinite() {
        format!("{:>w$}", if v < 0.0 { "-inf" } else { "inf" }, w = width)
    } else {
        format!("{:0w$.1}", v, w = width)
    }
}
