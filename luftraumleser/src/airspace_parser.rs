// SPDX-License-Identifier: GPL-2.0-or-later
// Übersetzt aus OpenSoar/XCSoar (Copyright The XCSoar Project)

//! Airspace/AirspaceParser.cpp: OpenAir- und TNP-Dateileser.
//!
//! Abweichung der Darstellung (nicht des Verhaltens): `AbstractAirspace::name` ist in Rust ein `String`,
//! das Original hält Bytes (std::string; der Konverter akzeptiert z. B. Überlängen-UTF-8, das `String` nicht).
//! Darum merkt sich `parse_airspace_file_collect` jeden angelegten Luftraum zusätzlich als `ParsedAirspace`
//! mit dem Namen als Bytes; in den `AbstractAirspace` geht der Name über `String::from_utf8_lossy`.

use crate::radio_parse::radio_frequency_parse;
use crate::string_converter::{Charset, StringConverter};
use crate::string_parser::{StringParser, starts_with_ignore_case, string_is_equal_ignore_case};
use basis_core::units::Unit;
use basis_core::units::system::{to_sys_unit, to_user_unit};
use engine_airspace::{AirspaceActivity, AirspacePtr};
use engine_airspace::abstract_airspace::AbstractAirspace;
use engine_airspace::airspaces::Airspaces;
use engine_airspace::altitude::AirspaceAltitude;
use engine_airspace::class::AirspaceClass;
use engine_airspace::radio_frequency::RadioFrequency;
use geo_core::earth_math::find_latitude_longitude;
use geo_core::{AltitudeReference, GeoPoint};
use math_core::Angle;
use profile_core::line_reader::BufferedReader;
use std::cell::RefCell;
use std::rc::Rc;

use AirspaceClass::*;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum AirspaceFileType {
    Unknown,
    OpenAir,
    Tnp,
}

static AIRSPACE_CLASS_STRINGS: [(&str, AirspaceClass); 49] = [
    ("R", RESTRICTED),
    ("Q", DANGER),
    ("P", PROHIBITED),
    ("CTR", CTR),
    ("A", CLASSA),
    ("B", CLASSB),
    ("C", CLASSC),
    ("D", CLASSD),
    ("GP", NOGLIDER),
    ("W", WAVE),
    ("E", CLASSE),
    ("F", CLASSF),
    ("TMZ", TMZ),
    ("G", CLASSG),
    ("RMZ", RMZ),
    ("MATZ", MATZ),
    ("GSEC", WAVE),
    ("UNCLASSIFIED", UNCLASSIFIED),
    ("RESTRICTED", RESTRICTED),
    ("TMA", TMA),
    ("TRA", TRA),
    ("TSA", TSA),
    ("FIR", FIR),
    ("UIR", UIR),
    ("ADIZ", ADIZ),
    ("ATZ", ATZ),
    ("AWY", AWY),
    ("MTR", MTR),
    ("ALERT", ALERT),
    ("WARNING", WARNING),
    ("DANGER", DANGER),
    ("PROHIBITED", PROHIBITED),
    ("PROTECTED", PROTECTED),
    ("HTZ", HTZ),
    ("GLIDING_SECTOR", GLIDING_SECTOR),
    ("TRP", TRP),
    ("TIZ", TIZ),
    ("TIA", TIA),
    ("MTA", MTA),
    ("CTA", CTA),
    ("ACC_SECTOR", ACC_SECTOR),
    ("AERIAL_SPORTING_RECREATIONAL", AERIAL_SPORTING_RECREATIONAL),
    ("OVERFLIGHT_RESTRICTION", OVERFLIGHT_RESTRICTION),
    ("MRT", MRT),
    ("TFR", TFR),
    ("VFR_SECTOR", VFR_SECTOR),
    ("FIS_SECTOR", FIS_SECTOR),
    ("LTA", LTA),
    ("UTA", UTA),
];

// Das Original hat zusätzlich { "AIRSPACECLASSCOUNT", AIRSPACECLASSCOUNT } als 49. Eintrag.
const AIRSPACE_CLASS_STRING_COUNT_ENTRY: (&str, AirspaceClass) = ("AIRSPACECLASSCOUNT", AIRSPACECLASSCOUNT);

static AIRSPACE_TNP_CLASS_CHARS: [(u8, AirspaceClass); 7] = [
    (b'A', CLASSA),
    (b'B', CLASSB),
    (b'C', CLASSC),
    (b'D', CLASSD),
    (b'E', CLASSE),
    (b'F', CLASSF),
    (b'G', CLASSG),
];

static AIRSPACE_TNP_TYPE_STRINGS: [(&str, AirspaceClass); 20] = [
    ("C", CTR),
    ("CTA", CTR),
    ("CTR", CTR),
    ("CTA/CTR", CTR),
    ("CTR/CTA", CTR),
    ("R", RESTRICTED),
    ("RESTRICTED", RESTRICTED),
    ("P", PROHIBITED),
    ("PROHIBITED", PROHIBITED),
    ("D", DANGER),
    ("DANGER", DANGER),
    ("G", WAVE),
    ("GSEC", WAVE),
    ("T", TMZ),
    ("TMZ", TMZ),
    ("CYR", RESTRICTED),
    ("CYD", DANGER),
    ("CYA", CLASSF),
    ("MATZ", MATZ),
    ("RMZ", RMZ),
];

static AIRSPACE_ICAO_AND_UNCLASSIFIED: [AirspaceClass; 8] = [CLASSA, CLASSB, CLASSC, CLASSD, CLASSE, CLASSF, CLASSG, UNCLASSIFIED];

/// Fehler von ParseAirspaceFile (im Original Exceptions).
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum ParseError {
    /// FmtRuntimeError("Error in airspace at line {}: {}", first_line_number, msg)
    Commit { first_line_number: u32, msg: &'static str },
    /// FmtRuntimeError("Error in line {} ('{}')", n, line) mit verschachtelter std::runtime_error(cause)
    Line { line_number: u32, line: Vec<u8>, cause: &'static str },
    /// std::runtime_error("Unknown airspace filetype")
    UnknownFileType,
    /// CommitError aus dem abschließenden `temp_area.Commit(airspaces)` (im Original keine std::exception)
    FinalCommit(&'static str),
}

impl ParseError {
    /// what() der äußersten Exception (bei FinalCommit: die Meldung des CommitError)
    pub fn what(&self) -> Vec<u8> {
        let mut v = self.what_untruncated();
        // VFmtRuntimeError formatiert in einen StringBuffer<512>: höchstens 511 Bytes (vformat_to_n, capacity - 1)
        v.truncate(511);
        v
    }

    fn what_untruncated(&self) -> Vec<u8> {
        match self {
            ParseError::Commit { first_line_number, msg } => format!("Error in airspace at line {}: {}", first_line_number, msg).into_bytes(),
            ParseError::Line { line_number, line, .. } => {
                let mut v = format!("Error in line {} ('", line_number).into_bytes();
                v.extend_from_slice(line);
                v.extend_from_slice(b"')");
                v
            }
            ParseError::UnknownFileType => b"Unknown airspace filetype".to_vec(),
            ParseError::FinalCommit(m) => m.as_bytes().to_vec(),
        }
    }

    /// what() der verschachtelten Exception (nur bei Line)
    pub fn nested(&self) -> Option<&'static str> {
        match self {
            ParseError::Line { cause, .. } => Some(cause),
            _ => None,
        }
    }
}

/// Intern: was ParseLine wirft
#[derive(Clone, Copy, Debug)]
enum LineError {
    Commit(&'static str),
    Runtime(&'static str),
}

type LResult<T> = Result<T, LineError>;

/// Ein angelegter Luftraum mit dem Namen als Bytes (siehe Moduldoku).
#[derive(Clone)]
pub struct ParsedAirspace {
    pub name: Vec<u8>,
    pub asclass: AirspaceClass,
    pub astype: AirspaceClass,
    pub base: AirspaceAltitude,
    pub top: AirspaceAltitude,
    pub radio_frequency: RadioFrequency,
    pub days_of_operation: AirspaceActivity,
    pub airspace: AirspacePtr,
}

struct TempAirspace {
    name: Vec<u8>,
    radio_frequency: RadioFrequency,
    asclass: AirspaceClass,
    astype: AirspaceClass,
    base: Option<AirspaceAltitude>,
    top: Option<AirspaceAltitude>,
    days_of_operation: AirspaceActivity,
    points: Vec<GeoPoint>,
    center: GeoPoint,
    radius: f64,
    rotation: i32,
    first_line_number: u32,
}

struct Output<'a> {
    airspaces: &'a mut Airspaces,
    collected: &'a mut Vec<ParsedAirspace>,
}

impl TempAirspace {
    fn new() -> Self {
        let mut t = TempAirspace {
            name: Vec::new(),
            radio_frequency: RadioFrequency::null(),
            asclass: OTHER,
            astype: OTHER,
            base: None,
            top: None,
            days_of_operation: AirspaceActivity::new(),
            points: Vec::with_capacity(256),
            center: GeoPoint::invalid(),
            radius: -1.0,
            rotation: 1,
            first_line_number: 0,
        };
        t.reset(0);
        t
    }

    fn reset(&mut self, line_number: u32) {
        self.days_of_operation.set_all();
        self.name.clear();
        self.radio_frequency = RadioFrequency::null();
        self.asclass = OTHER;
        self.astype = OTHER;
        self.base = None;
        self.top = None;
        self.points.clear();
        self.center = GeoPoint::invalid();
        self.radius = -1.0;
        self.rotation = 1;
        self.first_line_number = line_number;
    }

    fn reset_tnp(&mut self, line_number: u32) {
        // asclass, radio und days_of_operation (und base/top/astype) bleiben für den nächsten Block
        self.name.clear();
        self.points.clear();
        self.center = GeoPoint::invalid();
        self.radius = -1.0;
        self.rotation = 1;
        self.first_line_number = line_number;
    }

    fn commit(&mut self, out: &mut Output) -> LResult<bool> {
        if !self.points.is_empty() {
            self.add_polygon(out)?;
            Ok(true)
        } else {
            Ok(false)
        }
    }

    fn check(&self) -> LResult<()> {
        if self.asclass == OTHER && self.name.is_empty() {
            return Err(LineError::Commit("Airspace has no name"));
        }
        Ok(())
    }

    fn finish(&mut self, mut a: AbstractAirspace, out: &mut Output, base: AirspaceAltitude, top: AirspaceAltitude) {
        let name = std::mem::take(&mut self.name);
        a.set_properties(String::from_utf8_lossy(&name).into_owned(), self.asclass, self.astype, base, top);
        a.set_radio_frequency(self.radio_frequency);
        a.set_days(self.days_of_operation);
        let ptr: AirspacePtr = Rc::new(RefCell::new(a));
        out.collected.push(ParsedAirspace {
            name,
            asclass: self.asclass,
            astype: self.astype,
            base,
            top,
            radio_frequency: self.radio_frequency,
            days_of_operation: self.days_of_operation,
            airspace: ptr.clone(),
        });
        out.airspaces.add(ptr);
    }

    fn add_polygon(&mut self, out: &mut Output) -> LResult<()> {
        self.check()?;
        if self.points.len() < 3 {
            return Err(LineError::Commit("Not enough polygon points"));
        }
        let base = self.base.ok_or(LineError::Commit("No base altitude"))?;
        let top = self.top.ok_or(LineError::Commit("No top altitude"))?;
        let a = AbstractAirspace::new_polygon(&self.points);
        self.finish(a, out, base, top);
        Ok(())
    }

    fn require_center(&self) -> LResult<GeoPoint> {
        if !self.center.is_valid() {
            return Err(LineError::Commit("No center"));
        }
        Ok(self.center)
    }

    fn require_radius(&self) -> LResult<f64> {
        if self.radius < 0.0 {
            return Err(LineError::Commit("No radius"));
        }
        Ok(self.radius)
    }

    fn add_circle(&mut self, out: &mut Output) -> LResult<()> {
        self.check()?;
        if !self.points.is_empty() {
            return Err(LineError::Commit("Airspace is a mix of polygon and circle"));
        }
        let base = self.base.ok_or(LineError::Commit("No base altitude"))?;
        let top = self.top.ok_or(LineError::Commit("No top altitude"))?;
        let center = self.require_center()?;
        let radius = self.require_radius()?;
        let a = AbstractAirspace::new_circle(center, radius);
        self.finish(a, out, base, top);
        Ok(())
    }

    fn arc_step_width(radius: f64) -> i32 {
        if radius > 50000.0 {
            return 1;
        }
        if radius > 25000.0 {
            return 2;
        }
        if radius > 10000.0 {
            return 3;
        }
        5
    }

    /// AppendArc(const GeoPoint start, const GeoPoint end)
    fn append_arc_points(&mut self, start: GeoPoint, end: GeoPoint) -> LResult<()> {
        let center = self.require_center()?;

        // Startpeilung und Radius bestimmen
        let v = center.distance_bearing(&start);
        let mut start_bearing = v.bearing;
        let radius = v.distance;

        // 5 oder -5, je nach Richtung
        let step_i = Self::arc_step_width(radius);
        let step = Angle::degrees((self.rotation * step_i) as f64);
        let threshold = Angle::degrees(step_i as f64 * 1.5);

        // Endpeilung
        let mut end_bearing = center.bearing(&end);

        if self.rotation > 0 {
            while end_bearing < start_bearing {
                end_bearing += Angle::full_circle();
            }
        } else if self.rotation < 0 {
            while end_bearing > start_bearing {
                end_bearing -= Angle::full_circle();
            }
        }

        // ersten Polygonpunkt anhängen
        self.points.push(start);

        // Zwischenpunkte
        while (end_bearing - start_bearing).absolute() > threshold {
            start_bearing += step;
            self.points.push(find_latitude_longitude(&center, start_bearing, radius));
        }

        // letzten Punkt anhängen
        self.points.push(end);
        Ok(())
    }

    /// AppendArc(Angle start, Angle end): Radius aus `self.radius`
    fn append_arc_angles(&mut self, mut start: Angle, mut end: Angle) -> LResult<()> {
        let center = self.require_center()?;
        let radius = self.radius;

        let step_i = Self::arc_step_width(radius);
        let step = Angle::degrees((self.rotation * step_i) as f64);
        let threshold = Angle::degrees(step_i as f64 * 1.5);

        if self.rotation > 0 {
            while end < start {
                end += Angle::full_circle();
            }
        } else if self.rotation < 0 {
            while end > start {
                end -= Angle::full_circle();
            }
        }

        self.points.push(find_latitude_longitude(&center, start, radius));

        while (end - start).absolute() > threshold {
            start += step;
            self.points.push(find_latitude_longitude(&center, start, radius));
        }

        self.points.push(find_latitude_longitude(&center, end, radius));
        Ok(())
    }
}

/// ReadAltitude
fn read_altitude(input: &mut StringParser) -> AirspaceAltitude {
    #[derive(PartialEq, Clone, Copy)]
    enum T {
        Msl,
        Agl,
        Sfc,
        Fl,
        Std,
        Unlimited,
    }
    let mut unit = Unit::Feet;
    let mut ty = T::Msl;
    let mut value = 0.0f64;

    loop {
        input.strip();

        if input.front().is_ascii_digit() {
            if let Some(x) = input.read_double() {
                value = x;
            }
        } else if input.skip_match_ignore_case(b"GND") || input.skip_match_ignore_case(b"AGL") {
            ty = T::Agl;
        } else if input.skip_match_ignore_case(b"SFC") {
            ty = T::Sfc;
        } else if input.skip_match_ignore_case(b"FL") {
            ty = T::Fl;
        } else if input.skip_match_ignore_case(b"FT") {
            unit = Unit::Feet;
        } else if input.skip_match_ignore_case(b"MSL") {
            ty = T::Msl;
        } else if input.front() == b'M' || input.front() == b'm' {
            unit = Unit::Meter;
            input.skip(1);
        } else if input.skip_match_ignore_case(b"STD") {
            ty = T::Std;
        } else if input.skip_match_ignore_case(b"UNL") {
            ty = T::Unlimited;
        } else if input.is_empty() {
            break;
        } else {
            input.skip(1);
        }
    }

    // Im Original unbelegte Felder sind dort (Bau mit -ftrivial-auto-var-init=zero) 0; AGL ist Enum-Wert 0.
    let mut altitude = AirspaceAltitude { altitude: 0.0, flight_level: 0.0, altitude_above_terrain: 0.0, reference: AltitudeReference::AGL };

    match ty {
        T::Fl => {
            altitude.reference = AltitudeReference::STD;
            altitude.flight_level = value;
            // Ersatzwert ohne Gelände
            altitude.altitude = to_sys_unit(value, Unit::FlightLevel);
            return altitude;
        }
        T::Unlimited => {
            altitude.reference = AltitudeReference::MSL;
            altitude.altitude = 50000.0;
            return altitude;
        }
        T::Sfc => {
            altitude.reference = AltitudeReference::AGL;
            altitude.altitude_above_terrain = -1.0;
            altitude.altitude = 0.0;
            return altitude;
        }
        _ => {}
    }

    // Für MSL, AGL und STD nach Metern umrechnen
    value = to_sys_unit(value, unit);
    match ty {
        T::Msl => {
            altitude.reference = AltitudeReference::MSL;
            altitude.altitude = value;
        }
        T::Agl => {
            altitude.reference = AltitudeReference::AGL;
            altitude.altitude_above_terrain = value;
            altitude.altitude = value;
        }
        T::Std => {
            altitude.reference = AltitudeReference::STD;
            altitude.flight_level = to_user_unit(value, Unit::FlightLevel);
            altitude.altitude = value;
        }
        _ => unreachable!(),
    }
    altitude
}

fn bad(msg: &'static str) -> LineError {
    LineError::Runtime(msg)
}

/// ReadNonNegativeAngle
#[allow(clippy::manual_range_contains)] // bitgleich zu C++: NaN-Verhalten von x<a||x>b
fn read_non_negative_angle(input: &mut StringParser, max_degrees: f64) -> LResult<Angle> {
    let mut degrees = match input.read_double() {
        Some(x) if x >= 0.0 && x <= max_degrees => x,
        _ => return Err(bad("Bad angle")),
    };

    if input.skip_match(b':') {
        match input.read_double() {
            Some(m) if m >= 0.0 && m <= 60.0 => degrees += m / 60.0,
            _ => return Err(bad("Bad angle")),
        }

        if input.skip_match(b':') {
            match input.read_double() {
                Some(s) if s >= 0.0 && s <= 60.0 => degrees += s / 3600.0,
                _ => return Err(bad("Bad angle")),
            }
        }
    }

    Ok(Angle::degrees(degrees))
}

/// ReadCoords: "53:20:41 N 010:24:41 E" oder "53:20.68 N 010:24.68 E"
fn read_coords(input: &mut StringParser) -> LResult<GeoPoint> {
    let mut latitude = read_non_negative_angle(input, 91.0)?;

    input.strip();
    if input.skip_match(b'S') || input.skip_match(b's') {
        latitude.flip();
    } else if !input.skip_match(b'N') && !input.skip_match(b'n') {
        return Err(bad("N or S expected"));
    }

    let mut longitude = read_non_negative_angle(input, 181.0)?;

    input.strip();
    if input.skip_match(b'W') || input.skip_match(b'w') {
        longitude.flip();
    } else if !input.skip_match(b'E') && !input.skip_match(b'e') {
        return Err(bad("W or E expected"));
    }

    let mut point = GeoPoint::new(longitude, latitude);
    point.normalize(); // Länge in -180:180
    Ok(point)
}

#[allow(clippy::manual_range_contains)] // bitgleich zu C++: NaN-Verhalten von x<a||x>b
fn parse_bearing_degrees(input: &mut StringParser) -> LResult<Angle> {
    match input.read_double() {
        Some(v) if v >= 0.0 && v <= 361.0 => Ok(Angle::degrees(v).as_bearing()),
        _ => Err(bad("Bad angle")),
    }
}

fn parse_radius_nm(input: &mut StringParser) -> LResult<f64> {
    match input.read_double() {
        Some(r) if r > 0.0 && r <= 1000.0 => Ok(to_sys_unit(r, Unit::NauticalMiles)),
        _ => Err(bad("Bad radius")),
    }
}

fn parse_arc_bearings(input: &mut StringParser, temp_area: &mut TempAirspace) -> LResult<()> {
    temp_area.radius = parse_radius_nm(input)?;

    input.strip();
    if !input.skip_match(b',') {
        return Err(bad("',' expected"));
    }

    let start_bearing = parse_bearing_degrees(input)?;

    input.strip();
    if !input.skip_match(b',') {
        return Err(bad("',' expected"));
    }

    let end_bearing = parse_bearing_degrees(input)?;

    temp_area.append_arc_angles(start_bearing, end_bearing)
}

fn parse_arc_points(input: &mut StringParser, temp_area: &mut TempAirspace) -> LResult<()> {
    let start = read_coords(input)?;

    input.strip();
    if !input.skip_match(b',') {
        return Err(bad("',' expected"));
    }

    let end = read_coords(input)?;

    temp_area.append_arc_points(start, end)
}

fn parse_class(buffer: &[u8]) -> AirspaceClass {
    for (s, c) in AIRSPACE_CLASS_STRINGS.iter() {
        if string_is_equal_ignore_case(buffer, s.as_bytes()) {
            return *c;
        }
    }
    if string_is_equal_ignore_case(buffer, AIRSPACE_CLASS_STRING_COUNT_ENTRY.0.as_bytes()) {
        return AIRSPACE_CLASS_STRING_COUNT_ENTRY.1;
    }
    OTHER
}

fn parse_type(buffer: &[u8]) -> AirspaceClass {
    for (s, c) in AIRSPACE_CLASS_STRINGS.iter() {
        if string_is_equal_ignore_case(buffer, s.as_bytes()) {
            if string_is_equal_ignore_case(buffer, b"UNCLASSIFIED") {
                return OTHER;
            } else {
                return *c;
            }
        }
    }
    if string_is_equal_ignore_case(buffer, AIRSPACE_CLASS_STRING_COUNT_ENTRY.0.as_bytes()) {
        return AIRSPACE_CLASS_STRING_COUNT_ENTRY.1;
    }
    OTHER
}

fn is_icao_class_or_unclassified(asclass: AirspaceClass) -> bool {
    AIRSPACE_ICAO_AND_UNCLASSIFIED.contains(&asclass)
}

/// ReadRadioFrequency: Split(line, ' ').first
fn read_radio_frequency(line: &[u8]) -> &[u8] {
    match line.iter().position(|&c| c == b' ') {
        Some(i) => &line[..i],
        None => line,
    }
}

/// ParseLine(..., StringParser<> &&input, ...)
fn parse_line_input(
    out: &mut Output,
    line_number: u32,
    mut input: StringParser,
    string_converter: &mut StringConverter,
    temp_area: &mut TempAirspace,
) -> LResult<()> {
    match input.pop_front() {
        b'D' | b'd' => match input.pop_front() {
            b'P' | b'p' => {
                if !input.skip_whitespace() {
                    return Ok(());
                }
                let p = read_coords(&mut input)?;
                temp_area.points.push(p);
            }
            b'C' | b'c' => {
                temp_area.radius = parse_radius_nm(&mut input)?;
                temp_area.add_circle(out)?;
                temp_area.reset(line_number);
            }
            b'A' | b'a' => parse_arc_bearings(&mut input, temp_area)?,
            b'B' | b'b' => parse_arc_points(&mut input, temp_area)?,
            _ => {}
        },

        b'V' | b'v' => {
            input.strip();
            if input.skip_match_ignore_case(b"X=") {
                temp_area.center = read_coords(&mut input)?;
            } else if input.skip_match_ignore_case(b"D=-") {
                temp_area.rotation = -1;
            } else if input.skip_match_ignore_case(b"D=+") {
                temp_area.rotation = 1;
            }
        }

        b'A' | b'a' => match input.pop_front() {
            b'C' | b'c' => {
                if !input.skip_whitespace() {
                    return Ok(());
                }
                if temp_area.commit(out)? {
                    temp_area.reset(line_number);
                }
                temp_area.asclass = parse_class(input.c_str());
            }
            b'N' | b'n' => {
                if input.skip_whitespace() {
                    temp_area.name = string_converter.convert(input.c_str()).map_err(LineError::Runtime)?;
                }
            }
            b'L' | b'l' => {
                if input.skip_whitespace() {
                    temp_area.base = Some(read_altitude(&mut input));
                }
            }
            b'H' | b'h' => {
                if input.skip_whitespace() {
                    temp_area.top = Some(read_altitude(&mut input));
                }
            }
            b'Y' | b'y' => {
                if input.skip_whitespace() && is_icao_class_or_unclassified(temp_area.asclass) {
                    temp_area.astype = parse_type(input.c_str());
                }
            }
            // 'AR 999.999' bzw. 'AF 999.999' (Naviter-Erweiterung 2018)
            b'R' | b'r' | b'F' | b'f'
                if input.skip_whitespace() => {
                    temp_area.radio_frequency = radio_frequency_parse(read_radio_frequency(input.c_str()));
                }
            _ => {}
        },
        _ => {}
    }
    Ok(())
}

/// ParseLine(..., char *line, ...): Kommentar ab '*' abschneiden. `line` wird dabei gekürzt (wie im Original,
/// wo die Fehlermeldung die gekürzte Zeile zeigt).
fn parse_line_openair(
    out: &mut Output,
    line_number: u32,
    line: &mut Vec<u8>,
    string_converter: &mut StringConverter,
    temp_area: &mut TempAirspace,
) -> LResult<()> {
    if let Some(i) = line.iter().position(|&c| c == b'*') {
        line.truncate(i);
    }
    parse_line_input(out, line_number, StringParser::new(line), string_converter, temp_area)
}

fn parse_class_tnp(buffer: &[u8]) -> AirspaceClass {
    let b0 = buffer.first().copied().unwrap_or(0);
    for (c, k) in AIRSPACE_TNP_CLASS_CHARS.iter() {
        if b0 == *c {
            return *k;
        }
    }
    OTHER
}

fn parse_type_tnp(buffer: &[u8]) -> AirspaceClass {
    // "CLASS=CLASS C" richtig behandeln
    let asclass: &[u8];
    if starts_with_ignore_case(buffer, b"CLASS ") {
        asclass = &buffer[6..];
        let c = parse_class_tnp(asclass);
        if c != OTHER {
            return c;
        }
    } else {
        asclass = buffer;
    }

    for (s, c) in AIRSPACE_TNP_TYPE_STRINGS.iter() {
        if string_is_equal_ignore_case(asclass, s.as_bytes()) {
            return *c;
        }
    }
    OTHER
}

fn read_non_negative_angle_tnp(input: &mut StringParser, max_degrees: u32) -> LResult<Angle> {
    let mut sec = match input.read_unsigned() {
        Some(s) => s,
        None => return Err(bad("Bad angle")),
    };

    let deg = sec / 10000;
    let min = (sec - deg * 10000) / 100;
    sec = sec - min * 100 - deg * 10000;

    if deg > max_degrees || min >= 60 || sec >= 60 {
        return Err(bad("Bad angle"));
    }

    Ok(Angle::from_dms(deg, min, sec, false))
}

/// ParseCoordsTNP: "N542500 E0105000"
fn parse_coords_tnp(input: &mut StringParser) -> LResult<GeoPoint> {
    let mut negative;

    if input.skip_match(b'S') || input.skip_match(b's') {
        negative = true;
    } else if input.skip_match(b'N') || input.skip_match(b'n') {
        negative = false;
    } else {
        return Err(bad("N or S expected"));
    }

    let mut latitude = read_non_negative_angle_tnp(input, 91)?;
    if negative {
        latitude.flip();
    }

    input.strip();

    if input.skip_match(b'W') || input.skip_match(b'w') {
        negative = true;
    } else if input.skip_match(b'E') || input.skip_match(b'e') {
        negative = false;
    } else {
        return Err(bad("W or E expected"));
    }

    let mut longitude = read_non_negative_angle_tnp(input, 181)?;
    if negative {
        longitude.flip();
    }

    let mut point = GeoPoint::new(longitude, latitude);
    point.normalize();
    Ok(point)
}

fn parse_arc_tnp(input: &mut StringParser, temp_area: &mut TempAirspace) -> LResult<()> {
    if temp_area.points.is_empty() {
        return Err(bad("Arc on empty airspace"));
    }

    // (ANTI-)CLOCKWISE RADIUS=34.95 CENTRE=N523333 E0131603 TO=N522052 E0122236
    let from = *temp_area.points.last().unwrap();

    // "RADIUS=... " überspringen
    if !input.skip_word() {
        return Err(bad("Arc syntax error"));
    }

    if !input.skip_match_ignore_case(b"CENTRE=") {
        return Err(bad("CENTRE=... expected"));
    }

    temp_area.center = parse_coords_tnp(input)?;

    if !input.skip_match_ignore_case(b" TO=") {
        return Err(bad("TO=... expected"));
    }

    let to = parse_coords_tnp(input)?;

    temp_area.append_arc_points(from, to)
}

fn parse_circle_tnp(input: &mut StringParser, temp_area: &mut TempAirspace) -> LResult<()> {
    // CIRCLE RADIUS=17.00 CENTRE=N533813 E0095943
    if !input.skip_match_ignore_case(b"RADIUS=") {
        return Err(bad("RADIUS=... expected"));
    }

    temp_area.radius = parse_radius_nm(input)?;

    if !input.skip_match_ignore_case(b" CENTRE=") {
        return Err(bad("CENTRE=... expected"));
    }

    temp_area.center = parse_coords_tnp(input)?;
    Ok(())
}

fn parse_line_tnp(
    out: &mut Output,
    line_number: u32,
    input: &mut StringParser,
    string_converter: &mut StringConverter,
    temp_area: &mut TempAirspace,
    ignore: &mut bool,
) -> LResult<()> {
    if input.match_char(b'#') {
        return Ok(());
    }

    if input.skip_match_ignore_case(b"INCLUDE=") {
        if input.match_ignore_case(b"YES") {
            *ignore = false;
        } else if input.match_ignore_case(b"NO") {
            *ignore = true;
        }
        return Ok(());
    }

    if *ignore {
        return Ok(());
    }

    if input.skip_match_ignore_case(b"POINT=") {
        let p = parse_coords_tnp(input)?;
        temp_area.points.push(p);
    } else if input.skip_match_ignore_case(b"CIRCLE ") {
        parse_circle_tnp(input, temp_area)?;

        temp_area.add_circle(out)?;
        temp_area.reset_tnp(line_number);
    } else if input.skip_match_ignore_case(b"CLOCKWISE ") {
        temp_area.rotation = 1;
        parse_arc_tnp(input, temp_area)?;
    } else if input.skip_match_ignore_case(b"ANTI-CLOCKWISE ") {
        temp_area.rotation = -1;
        parse_arc_tnp(input, temp_area)?;
    } else if input.skip_match_ignore_case(b"TITLE=") {
        if temp_area.commit(out)? {
            temp_area.reset_tnp(line_number);
        }
        temp_area.name = string_converter.convert(input.c_str()).map_err(LineError::Runtime)?;
    } else if input.skip_match_ignore_case(b"TYPE=") {
        if temp_area.commit(out)? {
            temp_area.reset_tnp(line_number);
        }
        temp_area.asclass = parse_type_tnp(input.c_str());
    } else if input.skip_match_ignore_case(b"CLASS=") {
        temp_area.asclass = parse_class_tnp(input.c_str());
    } else if input.skip_match_ignore_case(b"TOPS=") {
        temp_area.top = Some(read_altitude(input));
    } else if input.skip_match_ignore_case(b"BASE=") {
        temp_area.base = Some(read_altitude(input));
    } else if input.skip_match_ignore_case(b"RADIO=") {
        temp_area.radio_frequency = radio_frequency_parse(read_radio_frequency(input.c_str()));
    } else if input.skip_match_ignore_case(b"ACTIVE=") {
        if input.match_all_ignore_case(b"WEEKEND") {
            temp_area.days_of_operation.set_weekend();
        } else if input.match_all_ignore_case(b"WEEKDAY") {
            temp_area.days_of_operation.set_weekdays();
        } else if input.match_all_ignore_case(b"EVERYDAY") {
            temp_area.days_of_operation.set_all();
        }
    }
    Ok(())
}

/// DetectFileType (line ohne NUL)
fn detect_file_type(line: &[u8]) -> AirspaceFileType {
    if starts_with_ignore_case(line, b"INCLUDE=") || starts_with_ignore_case(line, b"TYPE=") || starts_with_ignore_case(line, b"TITLE=") {
        return AirspaceFileType::Tnp;
    }

    if starts_with_ignore_case(line, b"AC") {
        // p = Rest nach "AC": leer oder Leerzeichen
        if line.len() == 2 || line[2] == b' ' {
            return AirspaceFileType::OpenAir;
        }
    }

    AirspaceFileType::Unknown
}

/// ParseAirspaceFile
pub fn parse_airspace_file(airspaces: &mut Airspaces, reader: &mut BufferedReader) -> Result<(), ParseError> {
    let mut collected = Vec::new();
    parse_airspace_file_collect(airspaces, reader, &mut collected)
}

/// Wie `parse_airspace_file`; `collected` erhält jeden angelegten Luftraum in Einfügereihenfolge
/// (auch bei einem Fehler die bis dahin angelegten).
pub fn parse_airspace_file_collect(
    airspaces: &mut Airspaces,
    reader: &mut BufferedReader,
    collected: &mut Vec<ParsedAirspace>,
) -> Result<(), ParseError> {
    let mut string_converter = StringConverter::new(Charset::Auto);
    let mut ignore = false;
    let mut temp_area = TempAirspace::new();
    let mut filetype = AirspaceFileType::Unknown;
    let mut out = Output { airspaces, collected };

    while let Some(raw) = reader.read_line() {
        // C-String: bis zum ersten NUL
        let n = raw.iter().position(|&c| c == 0).unwrap_or(raw.len());
        let mut line: Vec<u8> = raw[..n].to_vec();
        // StripRight
        while let Some(&c) = line.last() {
            if c <= 0x20 {
                line.pop();
            } else {
                break;
            }
        }

        // leere Zeile
        if line.is_empty() {
            continue;
        }

        if filetype == AirspaceFileType::Unknown {
            filetype = detect_file_type(&line);
            if filetype == AirspaceFileType::Unknown {
                continue;
            }
        }

        let line_number = reader.line_number();
        let mut result: LResult<()> = Ok(());
        if filetype == AirspaceFileType::OpenAir {
            result = parse_line_openair(&mut out, line_number, &mut line, &mut string_converter, &mut temp_area);
        }
        if filetype == AirspaceFileType::Tnp && result.is_ok() {
            let mut input = StringParser::new(&line);
            result = parse_line_tnp(&mut out, line_number, &mut input, &mut string_converter, &mut temp_area, &mut ignore);
        }
        match result {
            Ok(()) => {}
            Err(LineError::Commit(msg)) => {
                return Err(ParseError::Commit { first_line_number: temp_area.first_line_number, msg });
            }
            Err(LineError::Runtime(cause)) => {
                return Err(ParseError::Line { line_number, line, cause });
            }
        }
    }

    if filetype == AirspaceFileType::Unknown {
        return Err(ParseError::UnknownFileType);
    }

    // letzte Fläche (falls vorhanden)
    match temp_area.commit(&mut out) {
        Ok(_) => Ok(()),
        Err(LineError::Commit(m)) | Err(LineError::Runtime(m)) => Err(ParseError::FinalCommit(m)),
    }
}
