// SPDX-License-Identifier: GPL-2.0-or-later
// Übersetzt aus OpenSoar/XCSoar (Copyright The XCSoar Project)

//! Übersetzung von `Task/XCTrackTaskDecoder.cpp` und `Task/XCTrackTaskFile.cpp` (XCTrack-Aufgabe als JSON).
//! Ein QR-/Kurzformat (`XCTSK:`-Text) gibt es im Original nicht.

use crate::fehler::Fehler;
use crate::json::{self, lookup, Members, Value};
use crate::polyline::{read_polyline_int, read_polyline_lon_lat};
use engine_task::observation_zones::CylinderZone;
use engine_task::ordered::abstract_task_factory::TaskFactory;
use engine_task::ordered::ordered_task::OrderedTask;
use engine_task::ordered::task_factory_type::TaskFactoryType;
use engine_task::task_behaviour::TaskBehaviour;
use engine_task::waypoint::Waypoint;
use geo_core::GeoPoint;
use std::rc::Rc;

struct XcTrackZ {
    location: GeoPoint,
    #[allow(dead_code)]
    altitude: i64,
    radius: i64,
}

fn decode_xctrack_z(mut src: &[u8]) -> Result<XcTrackZ, Fehler> {
    let location = read_polyline_lon_lat(&mut src).map_err(Fehler::UngueltigesArgument)?;
    let altitude = read_polyline_int(&mut src).map_err(Fehler::UngueltigesArgument)?;
    // int_least32_t: auf Android arm64 und Mac 32 Bit; ReadPolylineInt liefert hoechstens 35 Bit.
    // Das Original schneidet beim Zuweisen auf 32 Bit ab (implementierungsdefiniert, modulo 2^32).
    let altitude = altitude as i32 as i64;
    if !(-1000..=9000).contains(&altitude) {
        return Err(Fehler::ungueltig("Invalid altitude"));
    }
    let radius = read_polyline_int(&mut src).map_err(Fehler::UngueltigesArgument)?;
    let radius = radius as i32 as i64;
    if radius <= 0 || radius > 500000 {
        return Err(Fehler::ungueltig("Invalid radius"));
    }
    if !src.is_empty() {
        return Err(Fehler::ungueltig("Garbage after XCTrac 'z'"));
    }
    Ok(XcTrackZ { location, altitude, radius })
}

fn at<'a>(o: &'a Members, key: &[u8]) -> Result<&'a Value, Fehler> {
    lookup(o, key).ok_or(Fehler::SchluesselFehlt)
}

fn as_object(v: &Value) -> Result<&Members, Fehler> {
    match v {
        Value::Object(m) => Ok(m),
        _ => Err(Fehler::Wertart),
    }
}

fn as_string(v: &Value) -> Result<&[u8], Fehler> {
    match v {
        Value::Str(s) => Ok(s),
        _ => Err(Fehler::Wertart),
    }
}

fn as_int64(v: &Value) -> Result<i64, Fehler> {
    match v {
        Value::Int64(i) => Ok(*i),
        _ => Err(Fehler::Wertart),
    }
}

/// `DecodeXCTrackTask`
pub fn decode_xctrack_task(j: &Value, task_behaviour: &TaskBehaviour) -> Result<OrderedTask, Fehler> {
    let j = as_object(j)?;
    if as_string(at(j, b"taskType")?)? != b"CLASSIC" {
        return Err(Fehler::ungueltig("Unrecognized XCTrack taskType"));
    }
    if as_int64(at(j, b"version")?)? != 2 {
        return Err(Fehler::ungueltig("Unsupported XCTrack task format version"));
    }
    if let Some(e) = lookup(j, b"e")
        && as_int64(e)? != 0
    {
        return Err(Fehler::ungueltig("Unsupported XCTrack earthModel"));
    }
    let t = match at(j, b"t")? {
        Value::Array(a) => a,
        _ => return Err(Fehler::Wertart),
    };

    let mut task = OrderedTask::new(task_behaviour);
    task.set_factory(TaskFactoryType::RACING);
    let mut fact = TaskFactory::new(&mut task);

    let n = t.len();
    for (i, el) in t.iter().enumerate() {
        let j = as_object(el)?;
        let z = decode_xctrack_z(as_string(at(j, b"z")?)?)?;
        let name = as_string(at(j, b"n")?)?;
        if name.is_empty() {
            return Err(Fehler::ungueltig("Name is empty"));
        }
        let oz = Box::new(CylinderZone::new(z.location, z.radius as f64));
        // `name.c_str()`: der Name endet am ersten NUL-Byte
        let cname: &[u8] = match name.iter().position(|&c| c == 0) {
            Some(p) => &name[..p],
            None => name,
        };
        let mut wp = Waypoint::new(z.location);
        wp.name = String::from_utf8_lossy(cname).into_owned();
        let wp = Rc::new(wp);
        let tp = if i == 0 {
            fact.create_start_oz(oz, wp)
        } else if i == n - 1 {
            fact.create_finish_oz(oz, wp)
        } else {
            fact.create_ast_oz(oz, wp)
        };
        fact.append(&tp, true);
    }
    Ok(task)
}

/// `XCTrackTaskFile::GetTask`: Datei lesen, als JSON parsen, dekodieren (Ausnahmen werden nicht gefangen)
pub fn xctrack_get_task(bytes: &[u8], task_behaviour: &TaskBehaviour) -> Result<OrderedTask, Fehler> {
    let v = json::parse(bytes).map_err(|_| Fehler::JsonParse)?;
    decode_xctrack_task(&v, task_behaviour)
}
