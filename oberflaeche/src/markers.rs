// SPDX-License-Identifier: GPL-2.0-or-later
// Übersetzt aus OpenSoar/XCSoar (Copyright The XCSoar Project)

//! Markers/Markers.cpp: eine Zeile je Markierung in `xcsoar-marks.txt`. Die Zeile wird getrennt von der
//! Datei erzeugt (`format_mark`); `mark_location` hängt sie an die Datei im angegebenen Datenordner an
//! (Fehler wie im Original verschluckt, dort geht der Fehler nur in LogError).

use basis_core::time::BrokenDateTime;
use geo_core::GeoPoint;
use std::io::Write;
use std::path::Path;

pub fn format_mark(loc: &GeoPoint, time: &BrokenDateTime) -> String {
    format!(
        "{:02}.{:02}.{:04}\t{:02}:{:02}:{:02}\tLon:{:.6}\tLat:{:.6}\n",
        time.date.day,
        time.date.month,
        time.date.year,
        time.time.hour,
        time.time.minute,
        time.time.second,
        loc.longitude.degrees_value(),
        loc.latitude.degrees_value()
    )
}

/// Hängt die Zeile an `<data_dir>/xcsoar-marks.txt` an (anlegen, falls nötig).
pub fn mark_location(data_dir: &Path, loc: &GeoPoint, time: &BrokenDateTime) {
    let _ = (|| -> std::io::Result<()> {
        let mut f = std::fs::OpenOptions::new().append(true).create(true).open(data_dir.join("xcsoar-marks.txt"))?;
        f.write_all(format_mark(loc, time).as_bytes())
    })();
}

#[cfg(test)]
mod tests {
    use super::*;
    use math_core::Angle;

    #[test]
    fn zeilenformat() {
        let t = BrokenDateTime::from_parts(2026, 12, 8, 5, 6, 7, -1);
        let p = GeoPoint::new(Angle::degrees(10.5), Angle::degrees(-50.25));
        assert_eq!(format_mark(&p, &t), "08.12.2026\t05:06:07\tLon:10.500000\tLat:-50.250000\n");
        let t = BrokenDateTime::from_parts(7, 1, 2, 23, 59, 0, -1);
        let p = GeoPoint::new(Angle::degrees(0.0), Angle::degrees(123.4567894));
        assert_eq!(format_mark(&p, &t), "02.01.0007\t23:59:00\tLon:0.000000\tLat:123.456789\n");
    }

    #[test]
    fn haengt_an_und_legt_an() {
        let d = std::env::temp_dir().join(format!("k24_marks_{}", std::process::id()));
        std::fs::create_dir_all(&d).unwrap();
        let f = d.join("xcsoar-marks.txt");
        let _ = std::fs::remove_file(&f);
        let t = BrokenDateTime::from_parts(2026, 12, 8, 5, 6, 7, -1);
        let p = GeoPoint::new(Angle::degrees(1.0), Angle::degrees(2.0));
        mark_location(&d, &p, &t);
        mark_location(&d, &p, &t);
        let s = std::fs::read_to_string(&f).unwrap();
        assert_eq!(s, format_mark(&p, &t).repeat(2));
        let _ = std::fs::remove_file(&f);
        let _ = std::fs::remove_dir(&d);
        mark_location(&d.join("fehlt"), &p, &t); // Ordner fehlt: kein Absturz, nichts geschrieben
    }
}
