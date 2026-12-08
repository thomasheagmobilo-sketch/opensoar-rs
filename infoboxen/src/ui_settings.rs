// SPDX-License-Identifier: GPL-2.0-or-later
// Übersetzt aus OpenSoar/XCSoar (Copyright The XCSoar Project)
//! UISettings.cpp, DisplaySettings.cpp, SystemSettings.cpp samt der kleinen Einstellungen, die
//! `UISettings::SetDefaults()` aufruft (Gauge-Vario, Verkehr, Dialoge, Format).
//! Die Plattform ist in C++ eine Übersetzungs-Einstellung (`IsAndroid()`, `IsApple()`, `KOBO`);
//! hier ist sie ein Parameter.

use crate::infobox_settings::InfoBoxSettings;
use crate::map_settings::MapSettings;
use crate::page_settings::PageSettings;
use basis_core::units::settings::UnitSetting;
use klang::settings::SoundSettings;

/// Übersetzungsplattform (Zweige in `UISettings.cpp` und `SystemSettings.cpp`)
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Platform {
    /// `IsAndroid() || IsApple()`
    pub android_or_apple: bool,
    /// `#ifdef KOBO`
    pub kobo: bool,
}

impl Platform {
    pub const ANDROID: Self = Self { android_or_apple: true, kobo: false };
    pub const LINUX: Self = Self { android_or_apple: false, kobo: false };
    /// Kobo baut nur mit `-DKOBO` (build/targets.mk), also weder `ANDROID` noch `__APPLE__`
    pub const KOBO: Self = Self { android_or_apple: false, kobo: true };
}

/// `DisplayOrientation::DEFAULT`
pub const DISPLAY_ORIENTATION_DEFAULT: u8 = 0;
/// `ThermalAssistantPosition::BOTTOM_LEFT_AVOID_IB`
pub const THERMAL_ASSISTANT_BOTTOM_LEFT_AVOID_IB: u8 = 2;
/// `PopupMessagePosition::TOP_LEFT`
pub const POPUP_MESSAGE_TOP_LEFT: u8 = 1;
/// `HapticFeedback::DEFAULT`
pub const HAPTIC_FEEDBACK_DEFAULT: u8 = 0;
/// `DarkMode::AUTO`
pub const DARK_MODE_AUTO: u8 = 2;
/// `MenuAccent::CYAN`
pub const MENU_ACCENT_CYAN: u8 = 7;
/// `CoordinateFormat::DDMMSS`
pub const COORDINATE_FORMAT_DDMMSS: u8 = 0;

/// `DisplaySettings`
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct DisplaySettings {
    pub orientation: u8,
    pub cursor_size: u32,
    pub invert_cursor_colors: bool,
    pub full_screen: bool,
}

impl DisplaySettings {
    /// `DisplaySettings::SetDefaults()`
    pub const fn defaults() -> Self {
        Self { orientation: DISPLAY_ORIENTATION_DEFAULT, cursor_size: 1, invert_cursor_colors: false, full_screen: true }
    }
}

/// `FormatSettings`
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct FormatSettings {
    pub coordinate_format: u8,
    pub units: UnitSetting,
}

impl FormatSettings {
    pub const fn defaults() -> Self {
        Self { coordinate_format: COORDINATE_FORMAT_DDMMSS, units: UnitSetting::defaults() }
    }
}

/// `VarioSettings` (Anzeige-Vario)
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct VarioSettings {
    pub show_average: bool,
    pub show_mc: bool,
    pub show_speed_to_fly: bool,
    pub show_ballast: bool,
    pub show_bugs: bool,
    pub show_gross: bool,
    pub show_average_needle: bool,
    pub show_thermal_average_needle: bool,
}

impl VarioSettings {
    pub const fn defaults() -> Self {
        Self {
            show_average: false,
            show_mc: false,
            show_speed_to_fly: false,
            show_ballast: false,
            show_bugs: false,
            show_gross: true,
            show_average_needle: false,
            show_thermal_average_needle: false,
        }
    }
}

/// `TrafficSettings` (Anzeige)
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct TrafficSettings {
    pub enable_gauge: bool,
    pub auto_close_dialog: bool,
    pub auto_zoom: bool,
    pub north_up: bool,
    pub radar_zoom: u32,
    pub gauge_location: u8,
}

impl TrafficSettings {
    pub const fn defaults() -> Self {
        Self { enable_gauge: true, auto_close_dialog: false, auto_zoom: true, north_up: false, radar_zoom: 4, gauge_location: 10 }
    }
}

/// `DialogSettings`
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct DialogSettings {
    pub text_input_style: u8,
    pub tab_style: u8,
    pub expert: bool,
    pub xcsoar_style: bool,
}

impl DialogSettings {
    pub const fn defaults() -> Self {
        Self { text_input_style: 0, tab_style: 0, expert: false, xcsoar_style: false }
    }
}

/// `UISettings`
#[derive(Clone, Debug)]
pub struct UiSettings {
    pub display: DisplaySettings,
    /// `menu_timeout` in Sekunden
    pub menu_timeout: u32,
    pub scale: u32,
    pub custom_dpi: u32,
    pub thermal_assistant_position: u8,
    pub enable_airspace_warning_dialog: bool,
    pub show_menu_button: bool,
    pub show_zoom_button: bool,
    pub popup_message_position: u8,
    pub haptic_feedback: u8,
    pub dark_mode: u8,
    pub menu_accent: u8,
    pub format: FormatSettings,
    pub map: MapSettings,
    pub info_boxes: InfoBoxSettings,
    pub vario: VarioSettings,
    pub traffic: TrafficSettings,
    pub pages: PageSettings,
    pub dialog: DialogSettings,
    pub sound: SoundSettings,
}

impl UiSettings {
    /// `UISettings::SetDefaults()`
    pub fn defaults(platform: Platform) -> Self {
        let mut sound = SoundSettings::default();
        sound.set_defaults();
        Self {
            display: DisplaySettings::defaults(),
            menu_timeout: 8 * 4,
            scale: 100,
            custom_dpi: 0, // automatisch
            thermal_assistant_position: THERMAL_ASSISTANT_BOTTOM_LEFT_AVOID_IB,
            enable_airspace_warning_dialog: true,
            show_menu_button: platform.kobo,
            show_zoom_button: false,
            popup_message_position: POPUP_MESSAGE_TOP_LEFT,
            haptic_feedback: HAPTIC_FEEDBACK_DEFAULT,
            dark_mode: DARK_MODE_AUTO,
            menu_accent: MENU_ACCENT_CYAN,
            format: FormatSettings::defaults(),
            map: MapSettings::defaults_with(!platform.kobo),
            info_boxes: InfoBoxSettings::new(),
            vario: VarioSettings::defaults(),
            traffic: TrafficSettings::defaults(),
            pages: PageSettings::new(),
            dialog: DialogSettings::defaults(),
            sound,
        }
    }
}

/// `DeviceConfig::PortType`: nur die hier benutzten Werte
pub const PORT_TYPE_DISABLED: u8 = 0;
pub const PORT_TYPE_SERIAL: u8 = 1;
pub const PORT_TYPE_INTERNAL: u8 = 10;

/// Anzahl der Geräte (`NUMDEV`)
pub const NUMDEV: usize = 6;

/// `DeviceConfig` (Teil mit Standardwerten aus `Clear()`)
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct DeviceConfig {
    pub port_type: u8,
    pub baud_rate: u32,
    pub bulk_baud_rate: u32,
    pub tcp_port: u32,
    pub i2c_bus: u32,
    pub i2c_addr: u32,
    pub press_use: u32,
    pub enabled: bool,
    pub sync_from_device: bool,
    pub sync_to_device: bool,
    pub k6bt: bool,
    pub engine_type: u8,
    pub path: String,
    pub port_name: String,
    pub bluetooth_mac: String,
    pub driver_name: String,
}

impl DeviceConfig {
    /// `DeviceConfig::Clear()`
    pub fn cleared() -> Self {
        Self {
            port_type: PORT_TYPE_DISABLED,
            baud_rate: 4800,
            bulk_baud_rate: 0,
            tcp_port: 4353,
            i2c_bus: 2,
            i2c_addr: 0,
            press_use: 2,
            enabled: true,
            sync_from_device: true,
            sync_to_device: true,
            k6bt: false,
            engine_type: 0,
            path: String::new(),
            port_name: String::new(),
            bluetooth_mac: String::new(),
            driver_name: String::new(),
        }
    }
}

/// `SystemSettings`
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SystemSettings {
    pub devices: [DeviceConfig; NUMDEV],
}

impl SystemSettings {
    /// `SystemSettings::SetDefaults()`
    pub fn defaults(platform: Platform) -> Self {
        let mut devices: [DeviceConfig; NUMDEV] = std::array::from_fn(|_| DeviceConfig::cleared());
        if platform.android_or_apple {
            devices[0].port_type = PORT_TYPE_INTERNAL;
        } else {
            devices[0].port_type = PORT_TYPE_SERIAL;
            devices[0].path = "/dev/tty0".to_string();
            devices[0].baud_rate = 4800;
            devices[0].driver_name = "Generic".to_string();
        }
        Self { devices }
    }
}
