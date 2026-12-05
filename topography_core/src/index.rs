// SPDX-License-Identifier: GPL-2.0-or-later
// Übersetzt aus OpenSoar/XCSoar (Copyright The XCSoar Project)
// Topography/Index.cpp: Zeile der Indexdatei topology.tpl auswerten (nicht-OpenGL-Fassung und OpenGL-Fassung).
use crate::strto::{strtod, strtol, strtoul};

/// ResourceId; None = Null()
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ResourceId(pub Option<&'static str>);

impl ResourceId {
    pub const fn null() -> Self {
        ResourceId(None)
    }
    pub fn is_defined(&self) -> bool {
        self.0.is_some()
    }
}

/// icon_list (Name, IDB_x, IDB_x_HD, IDB_x_UHD) in der Reihenfolge von Index.cpp (erster Treffer gewinnt)
pub const ICON_LIST: &[(&str, &str, &str, &str)] = &[
    ("landable", "IDB_LANDABLE", "IDB_LANDABLE_HD", "IDB_LANDABLE_UHD"),
    ("reachable", "IDB_REACHABLE", "IDB_REACHABLE_HD", "IDB_REACHABLE_UHD"),
    ("turnpoint", "IDB_TURNPOINT", "IDB_TURNPOINT_HD", "IDB_TURNPOINT_UHD"),
    ("small", "IDB_SMALL", "IDB_SMALL_HD", "IDB_SMALL_UHD"),
    ("cruise", "IDB_CRUISE", "IDB_CRUISE_HD", "IDB_CRUISE_UHD"),
    ("town", "IDB_TOWN", "IDB_TOWN_HD", "IDB_TOWN_UHD"),
    ("mark", "IDB_MARK", "IDB_MARK_HD", "IDB_MARK_UHD"),
    ("terrainwarning", "IDB_TERRAINWARNING", "IDB_TERRAINWARNING_HD", "IDB_TERRAINWARNING_UHD"),
    ("airport_reachable", "IDB_AIRPORT_REACHABLE", "IDB_AIRPORT_REACHABLE_HD", "IDB_AIRPORT_REACHABLE_UHD"),
    ("airport_unreachable", "IDB_AIRPORT_UNREACHABLE", "IDB_AIRPORT_UNREACHABLE_HD", "IDB_AIRPORT_UNREACHABLE_UHD"),
    ("outfield_reachable", "IDB_OUTFIELD_REACHABLE", "IDB_OUTFIELD_REACHABLE_HD", "IDB_OUTFIELD_REACHABLE_UHD"),
    ("outfield_reachable", "IDB_OUTFIELD_UNREACHABLE", "IDB_OUTFIELD_UNREACHABLE_HD", "IDB_OUTFIELD_UNREACHABLE_UHD"),
    ("target", "IDB_TARGET", "IDB_TARGET_HD", "IDB_TARGET_UHD"),
    ("teammate_pos", "IDB_TEAMMATE_POS", "IDB_TEAMMATE_POS_HD", "IDB_TEAMMATE_POS_UHD"),
    ("airport_unreachable2", "IDB_AIRPORT_UNREACHABLE2", "IDB_AIRPORT_UNREACHABLE2_HD", "IDB_AIRPORT_UNREACHABLE2_UHD"),
    ("outfield_unreachable2", "IDB_OUTFIELD_UNREACHABLE2", "IDB_OUTFIELD_UNREACHABLE2_HD", "IDB_OUTFIELD_UNREACHABLE2_UHD"),
    ("airspacei", "IDB_AIRSPACEI", "IDB_AIRSPACEI_HD", "IDB_AIRSPACEI_UHD"),
    ("mountain_top", "IDB_MOUNTAIN_TOP", "IDB_MOUNTAIN_TOP_HD", "IDB_MOUNTAIN_TOP_UHD"),
    ("bridge", "IDB_BRIDGE", "IDB_BRIDGE_HD", "IDB_BRIDGE_UHD"),
    ("tunnel", "IDB_TUNNEL", "IDB_TUNNEL_HD", "IDB_TUNNEL_UHD"),
    ("tower", "IDB_TOWER", "IDB_TOWER_HD", "IDB_TOWER_UHD"),
    ("power_plant", "IDB_POWER_PLANT", "IDB_POWER_PLANT_HD", "IDB_POWER_PLANT_UHD"),
    ("airport_marginal", "IDB_AIRPORT_MARGINAL", "IDB_AIRPORT_MARGINAL_HD", "IDB_AIRPORT_MARGINAL_UHD"),
    ("outfield_marginal", "IDB_OUTFIELD_MARGINAL", "IDB_OUTFIELD_MARGINAL_HD", "IDB_OUTFIELD_MARGINAL_UHD"),
    ("airport_marginal2", "IDB_AIRPORT_MARGINAL2", "IDB_AIRPORT_MARGINAL2_HD", "IDB_AIRPORT_MARGINAL2_UHD"),
    ("outfield_marginal2", "IDB_OUTFIELD_MARGINAL2", "IDB_OUTFIELD_MARGINAL2_HD", "IDB_OUTFIELD_MARGINAL2_UHD"),
    ("marginal", "IDB_MARGINAL", "IDB_MARGINAL_HD", "IDB_MARGINAL_UHD"),
    ("traffic_safe", "IDB_TRAFFIC_SAFE", "IDB_TRAFFIC_SAFE_HD", "IDB_TRAFFIC_SAFE_UHD"),
    ("traffic_warning", "IDB_TRAFFIC_WARNING", "IDB_TRAFFIC_WARNING_HD", "IDB_TRAFFIC_WARNING_UHD"),
    ("traffic_alarm", "IDB_TRAFFIC_ALARM", "IDB_TRAFFIC_ALARM_HD", "IDB_TRAFFIC_ALARM_UHD"),
    ("taskturnpoint", "IDB_TASKTURNPOINT", "IDB_TASKTURNPOINT_HD", "IDB_TASKTURNPOINT_UHD"),
    ("obstacle", "IDB_OBSTACLE", "IDB_OBSTACLE_HD", "IDB_OBSTACLE_UHD"),
    ("mountain_pass", "IDB_MOUNTAIN_PASS", "IDB_MOUNTAIN_PASS_HD", "IDB_MOUNTAIN_PASS_UHD"),
    ("weather_station", "IDB_WEATHER_STATION", "IDB_WEATHER_STATION_HD", "IDB_WEATHER_STATION_UHD"),
    ("thermal_hotspot", "IDB_THERMAL_HOTSPOT", "IDB_THERMAL_HOTSPOT_HD", "IDB_THERMAL_HOTSPOT_UHD"),
    ("vor", "IDB_VOR", "IDB_VOR_HD", "IDB_VOR_UHD"),
    ("ndb", "IDB_NDB", "IDB_NDB_HD", "IDB_NDB_UHD"),
    ("castle", "IDB_CASTLE", "IDB_CASTLE_HD", "IDB_CASTLE_UHD"),
    ("intersection", "IDB_INTERSECTION", "IDB_INTERSECTION_HD", "IDB_INTERSECTION_UHD"),
    ("reporting_point", "IDB_REPORTING_POINT", "IDB_REPORTING_POINT_HD", "IDB_REPORTING_POINT_UHD"),
    ("pgtakeoff", "IDB_PGTAKEOFF", "IDB_PGTAKEOFF_HD", "IDB_PGTAKEOFF_UHD"),
    ("pglanding", "IDB_PGLANDING", "IDB_PGLANDING_HD", "IDB_PGLANDING_UHD"),
];

#[derive(Clone, Debug)]
pub struct TopographyIndexEntry {
    pub name: Vec<u8>,
    pub shape_range: f64,
    pub label_range: f64,
    pub important_label_range: f64,
    pub icon: ResourceId,
    pub big_icon: ResourceId,
    pub ultra_icon: ResourceId,
    pub shape_field: i64,
    /// BGRA8Color {red, green, blue, alpha}
    pub red: u8,
    pub green: u8,
    pub blue: u8,
    pub alpha: u8,
    pub pen_width: u32,
}

fn find(s: &[u8], from: usize, c: u8) -> Option<usize> {
    s[from..].iter().position(|&x| x == c).map(|p| p + from)
}

/// ParseTopographyIndexLine; opengl = true entspricht der Übersetzung mit ENABLE_OPENGL
#[allow(clippy::manual_clamp)] // bitgleich zu C++: NaN/-0.0 wie std::min/max
pub fn parse_topography_index_line(line: &[u8], opengl: bool) -> Option<TopographyIndexEntry> {
    if line.is_empty() || line[0] == b'*' {
        return None;
    }
    let comma = find(line, 0, b',')?;
    if comma == 0 {
        return None;
    }
    let name = line[..comma].to_vec();
    // *endptr: Zeichen am Ende der Umwandlung (Ende des Strings = NUL)
    let at = |i: usize| -> u8 { *line.get(i).unwrap_or(&0) };
    let (v, e) = strtod(&line[comma + 1..]);
    let shape_range = v * 1000.0;
    let mut pos = comma + 1 + e;
    if at(pos) != b',' {
        return None;
    }
    pos += 1;
    let start = pos;
    let comma2 = find(line, start, b',')?;
    let icon_name = &line[start..comma2];
    let mut icon = ResourceId::null();
    let mut big_icon = ResourceId::null();
    let mut ultra_icon = ResourceId::null();
    if !icon_name.is_empty() {
        for ip in ICON_LIST {
            if icon_name == ip.0.as_bytes() {
                icon = ResourceId(Some(ip.1));
                big_icon = ResourceId(Some(ip.2));
                ultra_icon = ResourceId(Some(ip.3));
                break;
            }
        }
    }
    pos = comma2;
    let (sf, e) = strtol(&line[pos + 1..]);
    let shape_field = sf.wrapping_sub(1);
    pos = pos + 1 + e;
    if at(pos) != b',' {
        return None;
    }
    pos += 1;
    let (r, e) = strtol(&line[pos..]);
    let red = r as u8;
    pos += e;
    if at(pos) != b',' {
        return None;
    }
    pos += 1;
    let (g, e) = strtol(&line[pos..]);
    let green = g as u8;
    pos += e;
    if at(pos) != b',' {
        return None;
    }
    pos += 1;
    let (b, e) = strtol(&line[pos..]);
    let blue = b as u8;
    pos += e;
    let mut pen_width: u32 = 1;
    if at(pos) == b',' {
        let (pw, e) = strtoul(&line[pos + 1..]);
        pen_width = pw as u32;
        if pen_width < 1 {
            pen_width = 1;
        } else if pen_width > 31 {
            pen_width = 31;
        }
        pos = pos + 1 + e;
    }
    let mut label_range = shape_range;
    if at(pos) == b',' {
        let (v, e) = strtod(&line[pos + 1..]);
        label_range = v * 1000.0;
        pos = pos + 1 + e;
    }
    let mut important_label_range = 0.0;
    if at(pos) == b',' {
        let (v, e) = strtod(&line[pos + 1..]);
        important_label_range = v * 1000.0;
        pos = pos + 1 + e;
    }
    let mut alpha: u8 = 255;
    if at(pos) == b',' {
        let (a, _e) = strtol(&line[pos + 1..]);
        alpha = a as u8;
        if alpha == 0 {
            return None;
        }
        if !opengl && alpha != 255 {
            return None;
        }
    }
    Some(TopographyIndexEntry {
        name,
        shape_range,
        label_range,
        important_label_range,
        icon,
        big_icon,
        ultra_icon,
        shape_field,
        red,
        green,
        blue,
        alpha,
        pen_width,
    })
}

/// BGRA8Color
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Bgra8Color {
    pub red: u8,
    pub green: u8,
    pub blue: u8,
    pub alpha: u8,
}

impl TopographyIndexEntry {
    pub fn color(&self) -> Bgra8Color {
        Bgra8Color { red: self.red, green: self.green, blue: self.blue, alpha: self.alpha }
    }
}
