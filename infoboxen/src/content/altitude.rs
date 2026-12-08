// SPDX-License-Identifier: GPL-2.0-or-later
// Übersetzt aus OpenSoar/XCSoar (Copyright The XCSoar Project)
//! InfoBoxes/Content/Altitude.cpp. NICHT übersetzt: UpdateInfoBoxAltitudeNav (Titel kommt aus InfoBoxFactory::GetCaption,
//! Factory ist gesperrt) und das Panel-Gerüst.
use crate::data::{InfoBoxData, fmt_i};
use basis_core::Unit;
use basis_core::units::system::to_user_unit;
use computer::settings::ComputerSettings;
use computer::state::{DerivedInfo, MoreData};
use math_core::util::iround;

fn ft_text(v: i32) -> Vec<u8> {
    let mut s = fmt_i(0, v as i64);
    s.extend_from_slice(b"ft");
    s
}

/// InfoBoxContentAltitudeGPS::Update
pub fn update_altitude_gps(data: &mut InfoBoxData, basic: &MoreData) {
    if !basic.gps_altitude_available.is_valid() {
        data.set_invalid();
        return;
    }
    data.set_value_from_altitude(basic.gps_altitude);
    data.set_comment_from_alternate_altitude(basic.gps_altitude);
}

/// UpdateInfoBoxAltitudeAGL
pub fn update_altitude_agl(data: &mut InfoBoxData, calc: &DerivedInfo, settings: &ComputerSettings) {
    if !calc.terrain.altitude_agl_valid {
        data.set_invalid();
        return;
    }
    data.set_value_from_altitude(calc.terrain.altitude_agl);
    data.set_comment_from_alternate_altitude(calc.terrain.altitude_agl);
    data.set_value_color(if calc.terrain.altitude_agl < settings.task.route_planner.safety_height_terrain { 1 } else { 0 });
}

/// UpdateInfoBoxAltitudeBaro
pub fn update_altitude_baro(data: &mut InfoBoxData, basic: &MoreData) {
    if !basic.baro_altitude_available.is_valid() {
        data.set_invalid();
        if basic.pressure_altitude_available.is_valid() {
            data.set_comment(b"no QNH");
        }
        return;
    }
    data.set_value_from_altitude(basic.baro_altitude);
    data.set_comment_from_alternate_altitude(basic.baro_altitude);
}

/// UpdateInfoBoxAltitudeQFE
pub fn update_altitude_qfe(data: &mut InfoBoxData, basic: &MoreData, calc: &DerivedInfo) {
    let Some(any) = basic.get_any_altitude() else {
        data.set_invalid();
        return;
    };
    if !calc.flight.has_taken_off() {
        data.set_invalid();
        data.set_comment(b"Not flying");
        return;
    }
    let value = any - calc.flight.takeoff_altitude;
    data.set_value_from_altitude(value);
    data.set_comment_from_alternate_altitude(value);
}

/// UpdateInfoBoxAltitudeFlightLevel
pub fn update_altitude_flight_level(data: &mut InfoBoxData, basic: &MoreData, settings: &ComputerSettings) {
    if basic.pressure_altitude_available.is_valid() {
        let alt = to_user_unit(basic.pressure_altitude, Unit::Feet);
        data.set_title_color(0);
        data.fmt_value(&fmt_i(3, iround(alt / 100.0) as i64));
        data.fmt_comment(&ft_text(iround(alt)));
    } else if basic.gps_altitude_available.is_valid() && settings.pressure_available.is_valid() {
        let alt = to_user_unit(settings.pressure.qnh_altitude_to_pressure_altitude(basic.gps_altitude), Unit::Feet);
        data.set_title_color(1);
        data.fmt_value(&fmt_i(3, iround(alt / 100.0) as i64));
        data.fmt_comment(&ft_text(iround(alt)));
    } else if (basic.baro_altitude_available.is_valid() || basic.gps_altitude_available.is_valid())
        && !settings.pressure_available.is_valid()
    {
        data.set_invalid();
        data.set_comment(b"no QNH");
    } else {
        data.set_invalid();
    }
}
