// SPDX-License-Identifier: GPL-2.0-or-later
// Übersetzt aus OpenSoar/XCSoar (Copyright The XCSoar Project)

//! Formatter/AirspaceFormatter.cpp (ohne Übersetzung, feste englische Texte) und
//! AirspaceUserUnitsFormatter.cpp.
use crate::airspace_names::{CLASS_NAMES, CLASS_SHORT_NAMES};
use crate::cfmt::{Arg, iround_c, sprintf};
use basis_core::Unit;
use basis_core::units::descriptor::get_unit_name;
use basis_core::units::system::to_user_unit;
use basis_core::units::units::{get_altitude_name, get_user_altitude_unit, to_user_altitude};
use engine_airspace::{AbstractAirspace, AirspaceAltitude, AirspaceClass};
use geo_core::AltitudeReference;

/// AirspaceFormatter::GetClass(AirspaceClass), None entspricht NULL.
pub fn get_class(airspace_class: AirspaceClass) -> Option<&'static str> {
    CLASS_NAMES.get(airspace_class as u8 as usize).copied()
}

pub fn get_class_short(airspace_class: AirspaceClass) -> Option<&'static str> {
    CLASS_SHORT_NAMES.get(airspace_class as u8 as usize).copied()
}

pub fn get_class_of(airspace: &AbstractAirspace) -> Option<&'static str> {
    get_class(airspace.get_class())
}

pub fn get_class_short_of(airspace: &AbstractAirspace) -> Option<&'static str> {
    get_class_short(airspace.get_class())
}

pub fn get_type_of(airspace: &AbstractAirspace) -> Option<&'static str> {
    get_class(airspace.get_type())
}

pub fn get_class_or_type_of(airspace: &AbstractAirspace) -> Option<&'static str> {
    get_class(airspace.get_class_or_type())
}

/// AirspaceUserUnitsFormatter::FormatAltitudeShort(buffer, altitude, include_unit)
pub fn format_altitude_short(altitude: &AirspaceAltitude, include_unit: bool) -> Vec<u8> {
    let name = get_altitude_name().as_bytes();
    match altitude.reference {
        AltitudeReference::AGL => {
            if altitude.altitude_above_terrain <= 0.0 {
                b"GND".to_vec()
            } else if include_unit {
                sprintf(
                    "%d %s AGL",
                    &[Arg::i(iround_c(to_user_altitude(altitude.altitude_above_terrain)) as i64), Arg::s(name)],
                )
            } else {
                sprintf("%d AGL", &[Arg::i(iround_c(to_user_altitude(altitude.altitude_above_terrain)) as i64)])
            }
        }
        AltitudeReference::STD => sprintf("FL%d", &[Arg::i(iround_c(altitude.flight_level) as i64)]),
        AltitudeReference::MSL => {
            if include_unit {
                sprintf("%d %s", &[Arg::i(iround_c(to_user_altitude(altitude.altitude)) as i64), Arg::s(name)])
            } else {
                sprintf("%d", &[Arg::i(iround_c(to_user_altitude(altitude.altitude)) as i64)])
            }
        }
    }
}

/// AirspaceUserUnitsFormatter::FormatAltitude(buffer, altitude)
pub fn format_altitude(altitude: &AirspaceAltitude) -> Vec<u8> {
    let mut b = format_altitude_short(altitude, true);

    if (altitude.reference == AltitudeReference::MSL || altitude.reference == AltitudeReference::AGL)
        && get_user_altitude_unit() == Unit::Meter
    {
        b.extend(sprintf(
            " (%d %s)",
            &[
                Arg::i(iround_c(to_user_unit(altitude.altitude, Unit::Feet)) as i64),
                Arg::s(get_unit_name(Unit::Feet).as_bytes()),
            ],
        ));
    }

    if altitude.reference != AltitudeReference::MSL && altitude.altitude > 0.0 {
        b.extend(sprintf(
            " %d %s",
            &[Arg::i(iround_c(to_user_altitude(altitude.altitude)) as i64), Arg::s(get_altitude_name().as_bytes())],
        ));
    }
    b
}
