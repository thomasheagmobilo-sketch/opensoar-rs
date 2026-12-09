// SPDX-License-Identifier: GPL-2.0-or-later
// Übersetzt aus OpenSoar/XCSoar (Copyright The XCSoar Project)
//! MapSettings.cpp: `MapSettings::SetDefaults()` samt Spur-, Listen-, Wegpunkt- und Luftraum-Teil.
//! Aufzählungen stehen als `u8` mit benannten Konstanten (Zahlen am Referenztreiber gemessen).

use engine_airspace::class::AirspaceClass;
use kreuzschnitt::settings::{AirspaceRendererSettings, RGB8_MAGENTA};
use terrain_core::settings::TerrainRendererSettings;

/// `AircraftSymbol::DETAILED`
pub const AIRCRAFT_SYMBOL_DETAILED: u8 = 1;
/// `DisplayGroundTrack::AUTO`
pub const DISPLAY_GROUND_TRACK_AUTO: u8 = 2;
/// `WindArrowStyle::ARROW_HEAD`
pub const WIND_ARROW_STYLE_ARROW_HEAD: u8 = 0;
/// `MapShiftBias::NONE`
pub const MAP_SHIFT_BIAS_NONE: u8 = 0;
/// `MapOrientation::NORTH_UP`
pub const MAP_ORIENTATION_NORTH_UP: u8 = 1;
/// `FinalGlideBarDisplayMode::ON`
pub const FINAL_GLIDE_BAR_ON: u8 = 1;
/// `DisplaySkyLinesTrafficMapMode::OFF`
pub const SKYLINES_TRAFFIC_OFF: u8 = 0;
/// `TrailSettings::Type::VARIO_1`
pub const TRAIL_TYPE_VARIO_1: u8 = 0;
/// `TrailSettings::Length::LONG`
pub const TRAIL_LENGTH_LONG: u8 = 1;

/// `MapItemListSettings`
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct MapItemListSettings {
    pub add_location: bool,
    pub add_arrival_altitude: bool,
}

impl MapItemListSettings {
    pub const fn defaults() -> Self {
        Self { add_location: true, add_arrival_altitude: true }
    }
}

/// `TrailSettings`
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct TrailSettings {
    pub wind_drift_enabled: bool,
    pub scaling_enabled: bool,
    pub ty: u8,
    pub length: u8,
}

impl TrailSettings {
    pub const fn defaults() -> Self {
        Self { wind_drift_enabled: true, scaling_enabled: true, ty: TRAIL_TYPE_VARIO_1, length: TRAIL_LENGTH_LONG }
    }
}

/// `WaypointRendererSettings`
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct WaypointRendererSettings {
    pub display_text_type: u8,
    pub arrival_height_display: u8,
    pub label_selection: u8,
    pub landable_render_mode: u8,
    pub landable_style: u8,
    pub vector_landable_rendering: bool,
    pub scale_runway_length: bool,
    pub landable_rendering_scale: u32,
    pub show_outlanding: bool,
}

impl WaypointRendererSettings {
    pub const fn defaults() -> Self {
        Self {
            display_text_type: 2,
            arrival_height_display: 1,
            label_selection: 0,
            landable_render_mode: 5,
            landable_style: 0,
            vector_landable_rendering: true,
            scale_runway_length: false,
            landable_rendering_scale: 100,
            show_outlanding: false,
        }
    }
}

/// `AirspaceDisplayRenderSettings`/`AirspaceRendererSettings` (Gesamtstruktur der Karte)
#[derive(Clone, Debug)]
pub struct AirspaceMapSettings {
    pub enable: bool,
    pub renderer: AirspaceRendererSettings,
    pub altitude_mode: u8,
    pub clip_altitude: u32,
    pub fill_mode: u8,
    pub label_selection: u8,
}

impl AirspaceMapSettings {
    /// `has_colors` ist `HasColors()` (nicht bei Kobo): ohne Farben ist die AAT-Fläche magenta statt gelb.
    pub fn defaults(has_colors: bool) -> Self {
        let mut renderer = AirspaceRendererSettings::zeroed();
        renderer.set_defaults();
        if !has_colors {
            renderer.classes[AirspaceClass::AATASK as usize].set_colors(RGB8_MAGENTA);
        }
        Self { enable: true, renderer, altitude_mode: 0, clip_altitude: 1000, fill_mode: 0, label_selection: 1 }
    }
}

/// `MapSettings`
#[derive(Clone, Debug)]
pub struct MapSettings {
    pub circle_zoom_enabled: bool,
    pub max_auto_zoom_distance: f64,
    pub topography_enabled: bool,
    pub terrain: TerrainRendererSettings,
    pub aircraft_symbol: u8,
    pub detour_cost_markers_enabled: bool,
    pub display_ground_track: u8,
    pub auto_zoom_enabled: bool,
    pub wind_arrow_style: u8,
    pub waypoint: WaypointRendererSettings,
    pub airspace: AirspaceMapSettings,
    pub glider_screen_position: u32,
    pub map_shift_bias: u8,
    pub circling_orientation: u8,
    pub cruise_orientation: u8,
    pub circling_scale: f64,
    pub cruise_scale: f64,
    pub show_flarm_on_map: bool,
    pub show_flarm_alarm_level: bool,
    pub fade_traffic: bool,
    pub show_thermal_profile: bool,
    pub final_glide_bar_mc0_enabled: bool,
    pub final_glide_bar_display_mode: u8,
    pub vario_bar_enabled: bool,
    pub show_fai_triangle_areas: bool,
    pub skylines_traffic_map_mode: u8,
    pub show_95_percent_rule_helpers: bool,
    pub trail: TrailSettings,
    pub item_list: MapItemListSettings,
}

impl MapSettings {
    /// `MapSettings::SetDefaults()` (Farbgerät)
    pub fn defaults() -> Self {
        Self::defaults_with(true)
    }

    /// `MapSettings::SetDefaults()`; `has_colors` ist `HasColors()`
    pub fn defaults_with(has_colors: bool) -> Self {
        Self {
            circle_zoom_enabled: true,
            max_auto_zoom_distance: 100000.0, // 100 km
            topography_enabled: true,
            terrain: TerrainRendererSettings::default(),
            aircraft_symbol: AIRCRAFT_SYMBOL_DETAILED,
            detour_cost_markers_enabled: false,
            display_ground_track: DISPLAY_GROUND_TRACK_AUTO,
            auto_zoom_enabled: false,
            wind_arrow_style: WIND_ARROW_STYLE_ARROW_HEAD,
            waypoint: WaypointRendererSettings::defaults(),
            airspace: AirspaceMapSettings::defaults(has_colors),
            glider_screen_position: 20, // 20 % von unten
            map_shift_bias: MAP_SHIFT_BIAS_NONE,
            circling_orientation: MAP_ORIENTATION_NORTH_UP,
            cruise_orientation: MAP_ORIENTATION_NORTH_UP,
            circling_scale: 0.5,
            cruise_scale: 1.0 / 60.0,
            show_flarm_on_map: true,
            show_flarm_alarm_level: true,
            fade_traffic: true,
            show_thermal_profile: true,
            final_glide_bar_mc0_enabled: true,
            final_glide_bar_display_mode: FINAL_GLIDE_BAR_ON,
            vario_bar_enabled: false,
            show_fai_triangle_areas: false,
            skylines_traffic_map_mode: SKYLINES_TRAFFIC_OFF,
            show_95_percent_rule_helpers: false,
            trail: TrailSettings::defaults(),
            item_list: MapItemListSettings::defaults(),
        }
    }
}

impl Default for MapSettings {
    fn default() -> Self {
        Self::defaults()
    }
}
