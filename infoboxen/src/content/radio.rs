// SPDX-License-Identifier: GPL-2.0-or-later
// Übersetzt aus OpenSoar/XCSoar (Copyright The XCSoar Project)
//! InfoBoxes/Content/Radio.cpp (nur die Update-Teile; die Panel-Verweise gehören nicht dazu).
use crate::data::InfoBoxData;
use computer::settings::ComputerSettings;
use engine_airspace::radio_frequency::RadioFrequency;
use nmea::ext::{TransponderCode, TransponderMode, TransponderModeKind};

/// StaticString<32>: Bytes bis zum ersten NUL
fn name_bytes(n: &[u8; 32]) -> &[u8] {
    let len = n.iter().position(|&c| c == 0).unwrap_or(32);
    &n[..len]
}

/// RadioFrequency::Format: "%u.%03u" (MHz.kHz)
fn format_frequency(f: RadioFrequency) -> String {
    let khz = f.get_kilo_hertz();
    format!("{}.{:03}", khz / 1000, khz % 1000)
}

/// TransponderMode::ToString
fn mode_string(m: TransponderModeKind) -> &'static str {
    match m {
        TransponderModeKind::Undefined => "",
        TransponderModeKind::Off => "OFF",
        TransponderModeKind::Sby => "SBY",
        TransponderModeKind::Gnd => "GND",
        TransponderModeKind::On => "ON",
        TransponderModeKind::Alt => "ALT",
        TransponderModeKind::Ident => "IDENT",
    }
}

/// UpdateInfoBoxFrequency
fn update_frequency(data: &mut InfoBoxData, freq: RadioFrequency, freq_name: &[u8; 32]) {
    if freq.is_defined() {
        data.set_value(format_frequency(freq).as_bytes());
    } else {
        data.set_value_invalid();
    }
    if freq.is_defined() {
        data.set_comment(name_bytes(freq_name));
    } else {
        data.set_comment_invalid();
    }
}

/// UpdateInfoBoxTransponderCode
fn update_transponder_code(data: &mut InfoBoxData, code: TransponderCode, mode: TransponderMode) {
    if code.is_defined() {
        let text = format!("{:04o}", code.value);
        data.set_value(text.as_bytes());
        if text == "7500" || text == "7600" || text == "7700" {
            data.set_value_color(1);
        } else {
            data.set_value_color(0);
        }
    } else {
        data.set_value_invalid();
    }

    if mode.is_defined() {
        data.set_comment(mode_string(mode.mode).as_bytes());
        if mode.mode == TransponderModeKind::Ident {
            data.set_comment_color(5);
        } else if mode.mode == TransponderModeKind::Alt {
            data.set_comment_color(3);
        } else {
            data.set_comment_color(0);
        }
    } else {
        data.set_comment_invalid();
    }
}

/// InfoBoxContentActiveRadioFrequency::Update
pub fn update_active_radio_frequency(data: &mut InfoBoxData, settings: &ComputerSettings) {
    let r = &settings.radio;
    data.set_value_color(3);
    update_frequency(data, r.active_frequency, &r.active_name);
}

/// InfoBoxContentStandbyRadioFrequency::Update
pub fn update_standby_radio_frequency(data: &mut InfoBoxData, settings: &ComputerSettings) {
    let r = &settings.radio;
    data.set_value_color(2);
    update_frequency(data, r.standby_frequency, &r.standby_name);
}

/// InfoBoxContentTransponderCode::Update
pub fn update_transponder(data: &mut InfoBoxData, settings: &ComputerSettings) {
    let t = &settings.transponder;
    update_transponder_code(data, t.transponder_code, t.transponder_mode);
}
