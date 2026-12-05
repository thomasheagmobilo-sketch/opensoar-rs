// SPDX-License-Identifier: GPL-2.0-or-later
// Übersetzt aus OpenSoar/XCSoar (Copyright The XCSoar Project)

//! Übersetzung von `Task/TaskFileSeeYou.cpp` (.cup, Abschnitt "Related Tasks"),
//! `Waypoint/CupParser.cpp` (`CupNextColumn`, `CupSplitColumns`) und
//! `Waypoint/WaypointReaderSeeYou.cpp` (`ParseSeeYou`, soweit TaskFileSeeYou es benutzt).
//! Alle Texte sind Bytes; Wegpunktnamen werden nach der Umwandlung (`StringConverter`) als
//! gültiges UTF-8 in `String` gehalten.

use crate::csv::{read_csv_record, StringConverter};
use basis_core::units::system::to_sys_unit;
use basis_core::units::unit::Unit;
use engine_task::observation_zones::{
    AnnularSectorZone, CylinderZone, KeyholeZone, LineSectorZone, ObservationZonePoint, SectorZone,
    SymmetricSectorZone,
};
use engine_task::ordered::abstract_task_factory::TaskFactory;
use engine_task::ordered::ordered_task::OrderedTask;
use engine_task::ordered::task_factory_type::TaskFactoryType;
use engine_task::ordered::OrderedTaskPoint;
use engine_task::task_behaviour::TaskBehaviour;
use engine_task::waypoint::WaypointPtr;
use engine_trace_wp::util::string_util::parse_decimal;
use engine_trace_wp::waypoint::origin::WaypointOrigin;
use engine_trace_wp::waypoint::radio_frequency::RadioFrequency;
use engine_trace_wp::waypoint::task_adapter::WaypointsAdapter;
use engine_trace_wp::waypoint::waypoint::{Waypoint as FileWaypoint, WaypointType};
use engine_trace_wp::waypoint::waypoints::Waypoints;
use geo_core::{AltitudeReference, GeoPoint};
use math_core::util::uround;
use math_core::Angle;
use profile_core::line_reader::BufferedReader;
use std::rc::Rc;

const CUP_MAX_TPS: usize = 30;

/// Bis zum ersten NUL (so sieht C-Code die Zeile).
fn cstr(l: &[u8]) -> &[u8] {
    match l.iter().position(|&c| c == 0) {
        Some(p) => &l[..p],
        None => l,
    }
}

/// `IsWhitespaceOrNull`
fn ws(c: u8) -> bool {
    c <= 0x20
}

fn strip_left(s: &[u8]) -> &[u8] {
    let n = s.iter().take_while(|&&c| ws(c)).count();
    &s[n..]
}

fn strip_right(s: &[u8]) -> &[u8] {
    let mut n = s.len();
    while n > 0 && ws(s[n - 1]) {
        n -= 1;
    }
    &s[..n]
}

/// `std::from_chars` für `unsigned` (nur Ziffern, kein Vorzeichen, Überlauf = Fehler)
fn parse_u32(s: &[u8]) -> Option<u32> {
    if s.is_empty() || !s.iter().all(|c| c.is_ascii_digit()) {
        return None;
    }
    let mut v: u32 = 0;
    for &c in s {
        v = v.checked_mul(10)?.checked_add(u32::from(c - b'0'))?;
    }
    Some(v)
}

/// `std::from_chars` für `std::size_t`
fn parse_usize(s: &[u8]) -> Option<usize> {
    if s.is_empty() || !s.iter().all(|c| c.is_ascii_digit()) {
        return None;
    }
    let mut v: usize = 0;
    for &c in s {
        v = v.checked_mul(10)?.checked_add(usize::from(c - b'0'))?;
    }
    Some(v)
}

fn parse_decimal_bytes(s: &[u8]) -> Option<f64> {
    parse_decimal(std::str::from_utf8(s).ok()?)
}

/// `Split(haystack, ch)`: Teil vor und nach dem ersten `ch`; ohne `ch` ist der Rest leer.
fn split(s: &[u8], ch: u8) -> (&[u8], &[u8]) {
    match s.iter().position(|&c| c == ch) {
        Some(i) => (&s[..i], &s[i + 1..]),
        None => (s, &[]),
    }
}

/// `SkipPrefix`
fn skip_prefix(s: &mut &[u8], prefix: &[u8]) -> bool {
    if s.starts_with(prefix) {
        *s = &s[prefix.len()..];
        true
    } else {
        false
    }
}

/// `RemoveSuffix`
fn remove_suffix(s: &mut &[u8], suffix: &[u8]) -> bool {
    if s.ends_with(suffix) {
        *s = &s[..s.len() - suffix.len()];
        true
    } else {
        false
    }
}

/// `StringIsEqualIgnoreCase` (strcasecmp im C-Gebietsschema: nur ASCII)
fn eq_ignore_case(a: &[u8], b: &[u8]) -> bool {
    a.len() == b.len() && a.iter().zip(b).all(|(x, y)| x.eq_ignore_ascii_case(y))
}

/// `CupNextColumn`
pub fn cup_next_column<'a>(line: &mut &'a [u8]) -> &'a [u8] {
    let l = strip_left(line);
    if l.first() == Some(&b'"') {
        // in Anführungszeichen: der Wert endet beim schließenden Anführungszeichen
        let l = &l[1..];
        let (mut value, rest1) = split(l, b'"');
        let (more, rest2) = split(rest1, b',');
        // ... außer es folgt noch ein Anführungszeichen (Syntaxfehler, den XCSoar duldete)
        if let Some(aq) = more.iter().rposition(|&c| c == b'"') {
            // `more` beginnt hinter value und dem schließenden Anführungszeichen
            let more_off = value.len() + 1;
            value = &l[..more_off + aq];
        }
        *line = rest2;
        value
    } else {
        let (value, rest) = split(l, b',');
        *line = rest;
        strip_right(value)
    }
}

/// `CupSplitColumns`
pub fn cup_split_columns<'a>(mut line: &'a [u8], columns: &mut [&'a [u8]]) {
    for c in columns.iter_mut() {
        *c = cup_next_column(&mut line);
    }
}

fn parse_angle_wp(src: &[u8], lat: bool) -> Option<Angle> {
    let mut src = src;
    let negative;
    if src.ends_with(if lat { b"S" } else { b"W" }) {
        negative = true;
    } else if src.ends_with(if lat { b"N" } else { b"E" }) {
        negative = false;
    } else {
        return None;
    }
    src = &src[..src.len() - 1];
    let (degrees_minutes_string, fraction_string) = split(src, b'.');
    if fraction_string.len() != 3 {
        return None;
    }
    let degrees_minutes = parse_u32(degrees_minutes_string)?;
    let degrees = (degrees_minutes / 100).min(if lat { 90 } else { 180 });
    let minutes = degrees_minutes % 100;
    let fraction = parse_u32(fraction_string)?;
    let mut value = f64::from(degrees) + f64::from(minutes) / 60. + f64::from(fraction) / 60000.;
    if negative {
        value = -value;
    }
    Some(Angle::degrees(value))
}

fn parse_altitude(src: &[u8]) -> Option<f64> {
    let mut src = src;
    let unit;
    if remove_suffix(&mut src, b"ft") || remove_suffix(&mut src, b"FT") {
        unit = Unit::Feet;
    } else if !remove_suffix(&mut src, b"m") && !remove_suffix(&mut src, b"M") {
        return None;
    } else {
        unit = Unit::Meter;
    }
    let value = parse_decimal_bytes(src)?;
    Some(to_sys_unit(value, unit))
}

fn parse_distance(src: &[u8]) -> Option<f64> {
    let mut src = src;
    let unit;
    if remove_suffix(&mut src, b"ml") || remove_suffix(&mut src, b"ML") {
        unit = Unit::StatuteMiles;
    } else if remove_suffix(&mut src, b"nm") || remove_suffix(&mut src, b"NM") {
        unit = Unit::NauticalMiles;
    } else if remove_suffix(&mut src, b"ft") || remove_suffix(&mut src, b"FT") {
        unit = Unit::Feet;
    } else if !remove_suffix(&mut src, b"m") && !remove_suffix(&mut src, b"M") {
        return None;
    } else {
        unit = Unit::Meter;
    }
    let value = parse_decimal_bytes(src)?;
    Some(to_sys_unit(value, unit))
}

fn parse_style_wp(src: &[u8], ty: &mut WaypointType) -> bool {
    let Some(style) = parse_u32(src) else { return false };
    match style {
        3 => *ty = WaypointType::Outlanding,
        2 | 4 | 5 => *ty = WaypointType::Airfield,
        6 => *ty = WaypointType::MountainPass,
        7 => *ty = WaypointType::MountainTop,
        8 => *ty = WaypointType::Obstacle,
        9 => *ty = WaypointType::Vor,
        10 => *ty = WaypointType::Ndb,
        11 => *ty = WaypointType::Tower,
        12 => *ty = WaypointType::Dam,
        13 => *ty = WaypointType::Tunnel,
        14 => *ty = WaypointType::Bridge,
        15 => *ty = WaypointType::Powerplant,
        16 => *ty = WaypointType::Castle,
        17 => *ty = WaypointType::Intersection,
        18 => *ty = WaypointType::Marker,
        19 => *ty = WaypointType::ReportingPoint,
        20 => *ty = WaypointType::PgTakeoff,
        21 => *ty = WaypointType::PgLanding,
        _ => {}
    }
    true
}

fn utf8(b: Vec<u8>) -> String {
    // `Convert` liefert immer gültiges UTF-8 (Latin-1 umgewandelt, sonst geprüft): verlustfrei, nie ein Fehlerfall
    String::from_utf8_lossy(&b).into_owned()
}

/// `ParseSeeYou(factory, waypoints, reader)`; `Ok(true)` = "Related Tasks" gefunden,
/// `Err` = Ausnahme (CSV-/Umwandlungsfehler).
pub fn parse_seeyou(waypoints: &mut Waypoints, reader: &mut BufferedReader) -> Result<bool, String> {
    let mut sc = StringConverter::new();

    const I_NAME: usize = 0;
    const I_SHORTNAME: usize = 1;
    const I_LATITUDE: usize = 3;
    const I_LONGITUDE: usize = 4;
    const I_ELEVATION: usize = 5;
    const I_STYLE: usize = 6;
    const I_RWDIR: usize = 7;
    const I_RWLEN: usize = 8;
    const I_RWWIDTH: usize = 9;
    const I_USERDATA: usize = 12;
    const I_PICS: usize = 13;

    let mut i_frequency = 9usize;
    let mut i_description = 10usize;
    let mut tasks;
    let mut first_line = true;

    loop {
        let (params_num, params) = read_csv_record::<14>(reader)?;

        // erste Zeile der Datei
        if first_line {
            first_line = false;
            if params_num == 0 {
                return Ok(false);
            }
            // Kopfzeile (nur Feldnamen)?
            if eq_ignore_case(&params[I_LATITUDE], b"lat") {
                if params_num > I_RWWIDTH && params[I_RWWIDTH] == b"rwwidth" {
                    i_frequency = 10;
                    i_description = 11;
                }
                continue;
            }
        }

        // Abschnitt der Aufgaben
        tasks = params_num == 1 && eq_ignore_case(&params[0], b"-----Related Tasks-----");

        // Dateiende oder Beginn des Aufgabenabschnitts
        if params_num == 0 || tasks {
            break;
        }

        // Leerzeilen und Kommentare überspringen
        if (params_num == 1 && params[0].is_empty()) || params[0].starts_with(b"*") {
            continue;
        }

        let mut location = GeoPoint::invalid();
        if params_num <= I_LATITUDE {
            continue;
        }
        match parse_angle_wp(&params[I_LATITUDE], true) {
            Some(a) => location.latitude = a,
            None => continue,
        }
        if params_num <= I_LONGITUDE {
            continue;
        }
        match parse_angle_wp(&params[I_LONGITUDE], false) {
            Some(a) => location.longitude = a,
            None => continue,
        }
        location.normalize();

        // WaypointFactory::Create
        let mut new_waypoint = FileWaypoint::new(location);
        new_waypoint.origin = WaypointOrigin::None;
        new_waypoint.original_id = 0;

        // Name
        // I_NAME == 0: `params_num <= I_NAME` heisst `params_num == 0`
        if params_num == I_NAME || params[I_NAME].is_empty() {
            continue;
        }
        new_waypoint.name = utf8(sc.convert(&params[I_NAME])?);

        // Höhe (FallbackElevation ohne Gelände: nichts)
        if params_num > I_ELEVATION
            && !params[I_ELEVATION].is_empty()
            && let Some(e) = parse_altitude(&params[I_ELEVATION])
        {
            new_waypoint.elevation = e;
            new_waypoint.has_elevation = true;
        }

        // Stil
        if params_num > I_STYLE && !params[I_STYLE].is_empty() {
            parse_style_wp(&params[I_STYLE], &mut new_waypoint.type_);
        }

        new_waypoint.flags.turn_point = true;

        // Kurzname: `params_num <= I_SHORTNAME` (1) kann hier nie gelten, params_num > I_LONGITUDE (4) ist oben erzwungen
        new_waypoint.shortname = utf8(sc.convert(&params[I_SHORTNAME])?);

        // Funk, Bahn (nur Landeplätze)
        if new_waypoint.is_landable() {
            if params_num > i_frequency && !params[i_frequency].is_empty() {
                new_waypoint.radio_frequency =
                    RadioFrequency::parse(&String::from_utf8_lossy(&params[i_frequency]));
            }
            let mut rwlen = -1.0;
            if params_num > I_RWLEN
                && !params[I_RWLEN].is_empty()
                && let Some(d) = parse_distance(&params[I_RWLEN])
            {
                rwlen = d;
                if rwlen > 0. && rwlen <= 30000. {
                    new_waypoint.runway.set_length(uround(rwlen));
                }
            }
            let _ = rwlen;
            if params_num > I_RWDIR
                && !params[I_RWDIR].is_empty()
                && let Some(mut direction) = parse_u32(&params[I_RWDIR])
                && direction <= 360
            {
                if direction == 360 {
                    direction = 0;
                }
                new_waypoint.runway.set_direction_degrees(direction);
            }
        }

        // Thermik-Hotspot (OpenAIP-Konvention)
        if params_num > i_description && params[i_description].starts_with(b"Hotspot") {
            new_waypoint.type_ = WaypointType::ThermalHotspot;
        }
        if params_num > i_description {
            new_waypoint.comment = utf8(sc.convert(&params[i_description])?);
        }
        if params_num > I_USERDATA {
            new_waypoint.details = utf8(sc.convert(&params[I_USERDATA])?);
        }
        if params_num > I_PICS && !params[I_PICS].is_empty() {
            for i in params[I_PICS].split(|&c| c == b';') {
                // std::forward_list::emplace_front
                let s = utf8(sc.convert(i)?);
                new_waypoint.files_embed.insert(0, s);
            }
        }

        waypoints.append_new(new_waypoint);
    }

    Ok(tasks)
}

/// `SeeYouTaskInformation`
struct SeeYouTaskInformation {
    wp_dis: bool,
    /// ganze Sekunden (`std::chrono::duration<unsigned>`)
    task_time: u32,
    max_start_altitude: f64,
}

#[derive(Clone, Copy)]
struct SeeYouTurnpointInformation {
    valid: bool,
    /// 0 FIXED, 1 SYMMETRICAL, 2 TO_NEXT_POINT, 3 TO_PREVIOUS_POINT, 4 TO_START_POINT
    style: u32,
    is_line: bool,
    reduce: bool,
    radius1: f64,
    radius2: f64,
    max_altitude: f64,
    angle1: Angle,
    angle2: Angle,
    angle12: Angle,
}

impl SeeYouTurnpointInformation {
    fn new() -> Self {
        Self {
            valid: false,
            style: 1,
            is_line: false,
            reduce: false,
            radius1: 500.0,
            radius2: 200.0,
            max_altitude: 0.0,
            angle1: Angle::zero(),
            angle2: Angle::zero(),
            angle12: Angle::zero(),
        }
    }
}

const STYLE_FIXED: u32 = 0;
const STYLE_SYMMETRICAL: u32 = 1;
const STYLE_TO_NEXT_POINT: u32 = 2;
const STYLE_TO_PREVIOUS_POINT: u32 = 3;
const STYLE_TO_START_POINT: u32 = 4;

fn parse_task_time(src: &[u8]) -> u32 {
    if src.len() < 2 {
        return 0;
    }
    let Some(hh) = parse_u32(&src[0..2]) else { return 0 };
    let mut mm = 0;
    let mut ss = 0;
    if src.len() > 2 {
        if src[2] != b':' || src.len() < 5 {
            return 0;
        }
        match parse_u32(&src[3..5]) {
            Some(v) => mm = v,
            None => return 0,
        }
        if src.len() > 5 {
            if src[5] != b':' || src.len() != 8 {
                return 0;
            }
            match parse_u32(&src[6..8]) {
                Some(v) => ss = v,
                None => return 0,
            }
        }
    }
    hh * 3600 + mm * 60 + ss
}

fn parse_style(src: &[u8]) -> u32 {
    match parse_u32(src) {
        Some(v) => v,
        None => STYLE_SYMMETRICAL,
    }
}

fn parse_angle(src: &[u8]) -> Angle {
    match parse_u32(src) {
        Some(v) => Angle::degrees(f64::from(v)),
        None => Angle::zero(),
    }
}

fn parse_radius(src: &[u8]) -> f64 {
    let mut src = src;
    if src.ends_with(b"m") {
        src = &src[..src.len() - 1];
    }
    match parse_u32(src) {
        Some(v) => f64::from(v),
        None => 500.0,
    }
}

fn parse_max_alt(src: &[u8]) -> f64 {
    let mut src = src;
    let mut unit = Unit::Meter;
    if remove_suffix(&mut src, b"ft") {
        unit = Unit::Feet;
    } else {
        remove_suffix(&mut src, b"m");
    }
    match parse_decimal_bytes(src) {
        Some(v) => to_sys_unit(v, unit),
        None => 0.0,
    }
}

fn parse_options(task_info: &mut SeeYouTaskInformation, src: &[u8]) {
    for mut i in src.split(|&c| c == b',') {
        if skip_prefix(&mut i, b"WpDis=") {
            if i == b"False" {
                task_info.wp_dis = false;
            }
        } else if skip_prefix(&mut i, b"TaskTime=") {
            task_info.task_time = parse_task_time(i);
        }
    }
}

fn parse_ozs(tp_info: &mut SeeYouTurnpointInformation, src: &[u8]) {
    tp_info.valid = true;
    for mut i in src.split(|&c| c == b',') {
        if skip_prefix(&mut i, b"Style=") {
            tp_info.style = parse_style(i);
        } else if skip_prefix(&mut i, b"R1=") {
            tp_info.radius1 = parse_radius(i);
        } else if skip_prefix(&mut i, b"A1=") {
            tp_info.angle1 = parse_angle(i);
        } else if skip_prefix(&mut i, b"R2=") {
            tp_info.radius2 = parse_radius(i);
        } else if skip_prefix(&mut i, b"A2=") {
            tp_info.angle2 = parse_angle(i);
        } else if skip_prefix(&mut i, b"A12=") {
            tp_info.angle12 = parse_angle(i);
        } else if skip_prefix(&mut i, b"MaxAlt=") {
            tp_info.max_altitude = parse_max_alt(i);
        } else if skip_prefix(&mut i, b"Line=") {
            tp_info.is_line = i.starts_with(b"1");
        } else if skip_prefix(&mut i, b"Reduce=") {
            tp_info.reduce = i.starts_with(b"1");
        }
    }
}

/// `ParseCUTaskDetails`: liest bis zur nächsten Aufgabenzeile.
fn parse_cu_task_details(
    reader: &mut BufferedReader,
    task_info: &mut SeeYouTaskInformation,
    turnpoint_infos: &mut [SeeYouTurnpointInformation; CUP_MAX_TPS],
) {
    while let Some(raw) = reader.read_line() {
        let line = cstr(&raw);
        let c0 = line.first().copied().unwrap_or(0);
        if c0 == b'"' || c0 == b',' {
            break;
        }
        let mut src = line;
        if skip_prefix(&mut src, b"Options,") {
            parse_options(task_info, src);
        } else if skip_prefix(&mut src, b"ObsZone=") {
            let (index_string, rest) = split(src, b',');
            let Some(index) = parse_usize(index_string) else { continue };
            if index >= CUP_MAX_TPS {
                continue;
            }
            parse_ozs(&mut turnpoint_infos[index], rest);
            if index == 0 {
                task_info.max_start_altitude = turnpoint_infos[index].max_altitude;
            }
        }
    }
}

fn is_keyhole(t: &SeeYouTurnpointInformation) -> bool {
    (t.angle1.degrees_value() - 45.0).abs() < 2.0
        && (t.radius1 - 10000.0).abs() < 2.0
        && (t.angle2.degrees_value() - 180.0).abs() < 2.0
        && (t.radius2 - 500.0).abs() < 2.0
}

fn is_bga_fixed_course_zone(t: &SeeYouTurnpointInformation) -> bool {
    (t.angle1.degrees_value() - 45.0).abs() < 2.0
        && (t.radius1 - 20000.0).abs() < 2.0
        && (t.angle2.degrees_value() - 180.0).abs() < 2.0
        && (t.radius2 - 500.0).abs() < 2.0
}

fn is_bga_enhanced_option_zone(t: &SeeYouTurnpointInformation) -> bool {
    (t.angle1.degrees_value() - 90.0).abs() < 2.0
        && (t.radius1 - 10000.0).abs() < 2.0
        && (t.angle2.degrees_value() - 180.0).abs() < 2.0
        && (t.radius2 - 500.0).abs() < 2.0
}

fn calc_intermediate_angle(
    t: &SeeYouTurnpointInformation,
    location: &GeoPoint,
    start: &GeoPoint,
    previous: &GeoPoint,
    next: &GeoPoint,
) -> Angle {
    match t.style {
        STYLE_FIXED => return t.angle12.reciprocal(),
        STYLE_TO_NEXT_POINT => return next.bearing(location),
        STYLE_TO_PREVIOUS_POINT => return previous.bearing(location),
        STYLE_TO_START_POINT => return start.bearing(location),
        _ => {}
    }
    // SYMMETRICAL ist der Ersatz bei ungültigem/unbekanntem Stil
    let ap = previous.bearing(location);
    let an = next.bearing(location);
    ap.half_angle(an).reciprocal()
}

fn create_oz(
    t: &SeeYouTurnpointInformation,
    pos: usize,
    size: usize,
    wps: &[Option<WaypointPtr>; CUP_MAX_TPS],
    fact_type: TaskFactoryType,
) -> Option<Box<dyn ObservationZonePoint>> {
    let is_intermediate = pos > 0 && pos < size - 1;
    let wp = wps[pos].as_ref().expect("Wegpunkt");
    if !t.valid {
        return None;
    }
    let loc = wp.location;
    if fact_type == TaskFactoryType::RACING && is_intermediate && is_keyhole(t) {
        let mut oz = KeyholeZone::create_custom_keyhole_zone(loc, t.radius1, t.angle1);
        oz.set_inner_radius(t.radius2);
        Some(oz)
    } else if fact_type == TaskFactoryType::RACING && is_intermediate && is_bga_enhanced_option_zone(t) {
        Some(KeyholeZone::create_bga_enhanced_option_zone(loc))
    } else if fact_type == TaskFactoryType::RACING && is_intermediate && is_bga_fixed_course_zone(t) {
        Some(KeyholeZone::create_bga_fixed_course_zone(loc))
    } else if !is_intermediate && t.is_line {
        Some(Box::new(LineSectorZone::new(loc, t.radius1)))
    } else if (t.angle1.degrees_value() - 180.0).abs() < 1.0 {
        Some(Box::new(CylinderZone::new(loc, t.radius1)))
    } else if fact_type == TaskFactoryType::RACING {
        // XCSoar kennt keine festen Sektoren für RT
        if t.style == STYLE_FIXED {
            Some(Box::new(CylinderZone::new(loc, t.radius1)))
        } else {
            Some(SymmetricSectorZone::create_fai_sector_zone(loc, is_intermediate))
        }
    } else if is_intermediate {
        // AAT-Zwischenpunkt
        let a12adj = calc_intermediate_angle(
            t,
            &loc,
            &wps[pos - 1].as_ref().expect("Wegpunkt").location,
            &wps[pos + 1].as_ref().expect("Wegpunkt").location,
            &wps[0].as_ref().expect("Wegpunkt").location,
        );
        let radial_start = (a12adj - t.angle1).as_bearing();
        let radial_end = (a12adj + t.angle1).as_bearing();
        if t.radius2 > 0. && t.angle2.as_bearing().degrees_value() < 1.0 {
            Some(Box::new(AnnularSectorZone::new(loc, t.radius1, radial_start, radial_end, t.radius2)))
        } else {
            Some(Box::new(SectorZone::new(loc, t.radius1, radial_start, radial_end)))
        }
    } else {
        // Auffangfall
        Some(Box::new(CylinderZone::new(loc, t.radius1)))
    }
}

fn create_point(
    pos: usize,
    n_waypoints: usize,
    wp: WaypointPtr,
    fact: &TaskFactory,
    oz: Option<Box<dyn ObservationZonePoint>>,
    fact_type: TaskFactoryType,
) -> Option<Rc<OrderedTaskPoint>> {
    if pos == 0 {
        match oz {
            Some(oz) => Some(fact.create_start_oz(oz, wp)),
            None => fact.create_start(wp),
        }
    } else if pos == n_waypoints - 1 {
        match oz {
            Some(oz) => Some(fact.create_finish_oz(oz, wp)),
            None => fact.create_finish(wp),
        }
    } else if fact_type == TaskFactoryType::RACING {
        match oz {
            Some(oz) => Some(fact.create_ast_oz(oz, wp)),
            None => fact.create_intermediate(wp),
        }
    } else {
        match oz {
            Some(oz) => Some(fact.create_aat_oz(oz, wp)),
            None => fact.create_intermediate(wp),
        }
    }
}

/// `AdvanceReaderToTask`: Zeile der n-ten Aufgabe
fn advance_reader_to_task(reader: &mut BufferedReader, index: u32) -> Option<Vec<u8>> {
    let mut count = 0u32;
    while let Some(raw) = reader.read_line() {
        let line = cstr(&raw);
        let c0 = line.first().copied().unwrap_or(0);
        if c0 == b'"' || c0 == b',' {
            if count == index {
                return Some(line.to_vec());
            }
            count += 1;
        }
    }
    None
}

/// `TaskFileSeeYou::GetTask`; `None` = nullptr (auch bei Ausnahme).
pub fn seeyou_get_task(
    bytes: &[u8],
    task_behaviour: &TaskBehaviour,
    waypoints: Option<&WaypointsAdapter>,
    index: u32,
) -> Option<OrderedTask> {
    seeyou_get_task_inner(bytes, task_behaviour, waypoints, index).ok().flatten()
}

fn seeyou_get_task_inner(
    bytes: &[u8],
    task_behaviour: &TaskBehaviour,
    waypoints: Option<&WaypointsAdapter>,
    index: u32,
) -> Result<Option<OrderedTask>, String> {
    let mut reader = BufferedReader::new(bytes);
    let mut sc = StringConverter::new();

    // Wegpunkte der CUP-Datei
    let mut fw = Waypoints::new();
    if !parse_seeyou(&mut fw, &mut reader)? {
        return Ok(None);
    }
    fw.optimise();
    let file_waypoints = WaypointsAdapter::new(fw);

    let Some(line) = advance_reader_to_task(&mut reader, index) else { return Ok(None) };

    let mut wps: [&[u8]; CUP_MAX_TPS] = [&[]; CUP_MAX_TPS];
    cup_split_columns(&line, &mut wps);
    let mut n_waypoints = 0usize;
    for (i, w) in wps.iter().enumerate() {
        if !w.is_empty() {
            n_waypoints = i + 1;
        }
    }

    // mindestens Name, Start, Ziel und Landeplatz
    if n_waypoints < 5 {
        return Ok(None);
    }
    // Name, Start- und Landepunkt abziehen
    n_waypoints -= 3;

    let mut task_info = SeeYouTaskInformation { wp_dis: true, task_time: 0, max_start_altitude: 0.0 };
    let mut turnpoint_infos = [SeeYouTurnpointInformation::new(); CUP_MAX_TPS];
    let mut waypoints_in_task: [Option<WaypointPtr>; CUP_MAX_TPS] = std::array::from_fn(|_| None);

    parse_cu_task_details(&mut reader, &mut task_info, &mut turnpoint_infos);

    let mut task = OrderedTask::new(task_behaviour);
    task.set_factory(if task_info.wp_dis { TaskFactoryType::RACING } else { TaskFactoryType::AAT });
    let fact_type = task.get_factory_type();
    let mut beh = task.get_ordered_task_settings().clone();
    if fact_type == TaskFactoryType::AAT {
        beh.aat_min_time = f64::from(task_info.task_time);
    }
    // Original: `if (fact_type == AAT || fact_type == RACING)`; die Fabrik ist oben auf genau eins von beiden
    // gesetzt, die Bedingung gilt also immer (kein toter Zweig in der Übersetzung).
    {
        // (unsigned) eines double: Rust sättigt, arm64 ebenso
        beh.start_constraints.max_height = task_info.max_start_altitude as u32;
        beh.start_constraints.max_height_ref = AltitudeReference::MSL;
    }
    task.set_ordered_task_settings(&beh);

    // Wegpunkte der Aufgabe (Start- und Landepunkt ausgelassen)
    for i in 0..n_waypoints {
        let name = sc.convert(wps[i + 2])?;
        let name = utf8(name);
        let Some(file_wp) = file_waypoints.waypoints().lookup_name(&name) else { return Ok(None) };
        let (fname, floc) = {
            let b = file_wp.0.borrow();
            (b.name.clone(), b.location)
        };
        if let Some(wpl) = waypoints {
            // Wegpunkt über den Namen suchen
            let found = wpl.waypoints().lookup_name(&fname);
            if let Some(p) = found {
                let d = p.0.borrow().location.distance_s(&floc);
                if d <= 10.0 {
                    waypoints_in_task[i] = Some(wpl.to_task_ptr(&p));
                    continue;
                }
            }
            // den nächsten Wegpunkt suchen
            let found = wpl.waypoints().get_nearest(&floc, 10.0);
            if let Some(p) = found {
                let d = p.0.borrow().location.distance_s(&floc);
                if d <= 10.0 {
                    waypoints_in_task[i] = Some(wpl.to_task_ptr(&p));
                    continue;
                }
            }
        }
        // den ursprünglichen Wegpunkt verwenden
        waypoints_in_task[i] = Some(file_waypoints.to_task_ptr(&file_wp));
    }

    // Wendepunkte und Beobachtungszonen
    let mut fact = TaskFactory::new(&mut task);
    for i in 0..n_waypoints {
        let oz = create_oz(&turnpoint_infos[i], i, n_waypoints, &waypoints_in_task, fact_type);
        let wp = waypoints_in_task[i].clone().expect("Wegpunkt");
        let pt = create_point(i, n_waypoints, wp, &fact, oz, fact_type);
        // create_* liefert nie None: Standardtyp liegt immer in der nichtleeren Typmenge von RACING/AAT
        pt.into_iter().for_each(|pt| {
            fact.append(&pt, false);
        });
    }
    Ok(Some(task))
}

/// `TaskFileSeeYou::GetList`; `Err` = Ausnahme (Umwandlung des Namens)
pub fn seeyou_get_list(bytes: &[u8]) -> Result<Vec<Vec<u8>>, String> {
    let mut result: Vec<Vec<u8>> = Vec::new();
    let mut reader = BufferedReader::new(bytes);
    let mut sc = StringConverter::new();
    let mut in_task_section = false;
    while let Some(raw) = reader.read_line() {
        let line = cstr(&raw);
        if in_task_section {
            let c0 = line.first().copied().unwrap_or(0);
            if c0 == b'"' || c0 == b',' {
                if c0 == b',' {
                    result.push(Vec::new());
                } else {
                    let mut rest = line;
                    let task_name = cup_next_column(&mut rest);
                    result.push(sc.convert(task_name)?);
                }
            }
        } else if eq_ignore_case(line, b"-----Related Tasks-----") {
            in_task_section = true;
        }
    }
    Ok(result)
}
