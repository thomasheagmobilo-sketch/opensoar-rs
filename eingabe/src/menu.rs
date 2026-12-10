// SPDX-License-Identifier: GPL-2.0-or-later
// Übersetzt aus OpenSoar/XCSoar (Copyright The XCSoar Project)
//! `src/Menu/ExpandMacros.cpp` und `util/DollarExpand.hpp`: Makros `$(NAME)` in Tastenbeschriftungen.
//! Der Zustand, den das Original aus globalen Objekten liest (Blackboard, Einstellungen, Aufgabenverwalter,
//! Hauptfenster), kommt hier als [`MenuState`] herein. Ausgabepuffer ist ein Bytefeld fester Größe wie im Original.
use basis_core::units::UnitGroup;
use basis_core::units::descriptor::get_unit_name;
use basis_core::units::system::to_user_unit;
use basis_core::units::units::get_user_unit_by_group;
use einheiten::cfmt::{Arg, snprintf};
use profile_core::truncate_string::copy_truncate_string;

/// `TaskType`
#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub enum TaskType {
    #[default]
    None,
    Ordered,
    Abort,
    Goto,
}

/// `TaskAdvance::State`
#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub enum AdvanceState {
    #[default]
    Manual,
    Auto,
    StartArmed,
    StartDisarmed,
    TurnArmed,
    TurnDisarmed,
}

/// `TriState`
#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub enum TriState {
    #[default]
    False,
    True,
    Unknown,
}

/// `TrailSettings::Length`
#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub enum TrailLength {
    #[default]
    Off,
    Long,
    Short,
    Full,
}

/// `AirspaceDisplayMode`
#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub enum AirspaceMode {
    #[default]
    AllOn,
    Clip,
    Auto,
    AllBelow,
    Inside,
    AllOff,
}

/// `DisplayMode`
#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub enum DisplayMode {
    #[default]
    None,
    Circling,
    Cruise,
    FinalGlide,
}

/// `AutoMCMode`
#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub enum AutoMcMode {
    #[default]
    FinalGlide,
    ClimbAverage,
    Both,
}

/// Alles, was `LookupMacro` aus der Umgebung liest. `None` bei einem Zeiger bedeutet im Original nullptr.
#[derive(Clone, Debug, Default)]
pub struct MenuState {
    // DerivedInfo
    pub task_valid: bool,
    pub ordered_task_valid: bool,
    pub has_optional_starts: bool,
    pub task_type: TaskType,
    pub active_has_next: bool,
    pub active_has_previous: bool,
    pub next_is_last: bool,
    pub previous_is_first: bool,
    pub started: bool,
    pub circling: bool,
    pub terrain_valid: bool,
    // ComputerSettings
    pub auto_mc: bool,
    pub auto_mc_mode: AutoMcMode,
    pub mc: f64,
    pub stf_mode: TriState,
    // NMEAInfo
    pub flarm_available: bool,
    pub gps_replay: bool,
    // backend_components / Aufgabenverwalter
    pub have_task_manager: bool,
    pub has_active_task: bool,
    pub advance: AdvanceState,
    pub have_devices: bool,
    pub has_vega: bool,
    pub have_logger: bool,
    pub logger_active: bool,
    // data_components
    pub airspaces_empty: bool,
    pub waypoints_empty: bool,
    pub have_rasp: bool,
    pub rasp_items: u32,
    // UI
    pub movement_detected: bool,
    pub traffic_widget: bool,
    pub traffic_auto_zoom: bool,
    pub traffic_north_up: bool,
    pub full_screen: bool,
    pub vario_volume: u8,
    pub vario_enabled: bool,
    pub traffic_gauge: bool,
    pub trail: TrailLength,
    pub airspace_enabled: bool,
    pub airspace_mode: AirspaceMode,
    pub topography_enabled: bool,
    pub terrain_enabled: bool,
    pub auto_zoom: bool,
    pub label_selection: u8,
    pub auxiliary_enabled: bool,
    pub force_display_mode: DisplayMode,
    /// Seitentitel, den `PageLayout::MakeTitle` für die nächste Seite liefert (Attrappe, eigene Logik nicht Teil dieser Datei).
    pub next_page_title: Vec<u8>,
    /// `HAVE_HTTP` nicht definiert (Plattform ohne HTTP): `CheckNet` macht die Taste ungültig.
    pub no_http: bool,
}

fn star(b: bool) -> &'static str {
    if b { "*" } else { "" }
}

/// `ExpandTaskMacros`
fn expand_task_macros(name: &[u8], invalid: &mut bool, s: &MenuState) -> Option<&'static str> {
    if name == b"CheckTaskResumed" {
        *invalid |= s.task_type == TaskType::Abort || s.task_type == TaskType::Goto;
        return Some("");
    } else if name == b"CheckTask" {
        *invalid |= !s.task_valid;
        return Some("");
    }

    if !s.have_task_manager {
        *invalid = true;
        return None;
    }

    if !s.has_active_task || !s.task_valid || s.task_type == TaskType::Goto {
        if name == b"WaypointNext" || name == b"WaypointNextArm" {
            *invalid = true;
            return Some("Next Turnpoint");
        } else if name == b"WaypointPrevious" || name == b"WaypointPreviousArm" {
            *invalid = true;
            return Some("Previous Turnpoint");
        }
    } else if s.task_type == TaskType::Abort {
        if name == b"WaypointNext" || name == b"WaypointNextArm" {
            *invalid |= !s.active_has_next;
            return Some(if s.next_is_last { "Furthest Landpoint" } else { "Next Landpoint" });
        } else if name == b"WaypointPrevious" || name == b"WaypointPreviousArm" {
            *invalid |= !s.active_has_previous;
            return Some(if s.previous_is_first { "Closest Landpoint" } else { "Previous Landpoint" });
        }
    } else {
        // ordered task mode
        let next_is_final = s.next_is_last;
        let previous_is_start = s.previous_is_first;
        let has_optional_starts = s.has_optional_starts;

        if name == b"WaypointNext" {
            *invalid |= !s.active_has_next;
            return Some(if next_is_final { "Finish Turnpoint" } else { "Next Turnpoint" });
        } else if name == b"WaypointPrevious" {
            if has_optional_starts && !s.active_has_previous {
                return Some("Next Startpoint");
            } else {
                *invalid |= !s.active_has_previous;
                return Some(if previous_is_start { "Start Turnpoint" } else { "Previous Turnpoint" });
            }
        } else if name == b"WaypointNextArm" {
            match s.advance {
                AdvanceState::Manual | AdvanceState::Auto | AdvanceState::StartArmed | AdvanceState::TurnArmed => {
                    *invalid |= !s.active_has_next;
                    return Some(if next_is_final { "Finish Turnpoint" } else { "Next Turnpoint" });
                }
                AdvanceState::StartDisarmed => return Some("Arm start"),
                AdvanceState::TurnDisarmed => return Some("Arm turn"),
            }
        } else if name == b"WaypointPreviousArm" {
            match s.advance {
                AdvanceState::Manual | AdvanceState::Auto | AdvanceState::StartDisarmed | AdvanceState::TurnDisarmed => {
                    if has_optional_starts && !s.active_has_previous {
                        return Some("Next Startpoint");
                    } else {
                        *invalid |= !s.active_has_previous;
                        return Some(if previous_is_start { "Start Turnpoint" } else { "Previous Turnpoint" });
                    }
                }
                AdvanceState::StartArmed => return Some("Disarm start"),
                AdvanceState::TurnArmed => return Some("Disarm turn"),
            }
        }
    }

    if name == b"AdvanceArmed" {
        match s.advance {
            AdvanceState::Manual => {
                *invalid = true;
                return Some("Advance\n(manual)");
            }
            AdvanceState::Auto => {
                *invalid = true;
                return Some("Advance\n(auto)");
            }
            AdvanceState::StartArmed => return Some("Abort\nStart"),
            AdvanceState::StartDisarmed => return Some("Arm\nStart"),
            AdvanceState::TurnArmed => return Some("Abort\nTurn"),
            AdvanceState::TurnDisarmed => return Some("Arm\nTurn"),
        }
    } else if name == b"CheckAutoMc" {
        let final_glide_auto = s.auto_mc && s.auto_mc_mode != AutoMcMode::ClimbAverage;
        *invalid |= !s.task_valid && final_glide_auto;
        return Some("");
    } else if name == b"TaskAbortToggleActionName" {
        if s.task_type == TaskType::Goto {
            return Some(if s.ordered_task_valid { "Resume" } else { "Abort" });
        } else {
            return Some(if s.task_type == TaskType::Abort { "Resume" } else { "Abort" });
        }
    } else if name == b"CheckTaskRestart" {
        *invalid |= !(s.task_type == TaskType::Ordered && s.started);
        return Some("");
    }

    // "MC_Value" liefert einen Puffer; das macht der Aufrufer (siehe `lookup_macro`)
    None
}

/// Ergebnis eines Nachschlagens: Zeiger auf feste Zeichenkette oder auf einen Puffer (beides als Bytes).
type Lookup = Option<Vec<u8>>;

fn lit(s: &str) -> Lookup {
    Some(s.as_bytes().to_vec())
}

/// `MC_Value` steht im Original mitten in `ExpandTaskMacros`; es nimmt den Platz nach `CheckAutoMc` ein und
/// wird nur erreicht, wenn der Aufgabenverwalter vorhanden ist (sonst `invalid = true` und nullptr).
fn mc_value(s: &MenuState, invalid: &mut bool) -> Vec<u8> {
    let unit = get_user_unit_by_group(UnitGroup::VerticalSpeed);
    let value = to_user_unit(s.mc, unit);
    let unit_str = get_unit_name(unit);
    *invalid = false;
    snprintf("%4.1f%s", &[Arg::f(value), Arg::s(unit_str.as_bytes())], 20)
}

/// `ExpandTaskMacros` samt `MC_Value`
fn expand_task_macros_full(name: &[u8], invalid: &mut bool, s: &MenuState) -> Lookup {
    // `MC_Value` kommt im Original nach den Waypoint-/AdvanceArmed-/CheckAutoMc-Zweigen, aber vor
    // `TaskAbortToggleActionName`; die Reihenfolge ist unerheblich, weil die Namen verschieden sind.
    // Bis zur Prüfung des Aufgabenverwalters verhält sich `MC_Value` wie jeder andere unbekannte Name.
    if name == b"MC_Value" && s.have_task_manager {
        // Das Original durchläuft vorher die Waypoint-Zweige, die für diesen Namen nichts ändern.
        return Some(mc_value(s, invalid));
    }
    expand_task_macros(name, invalid, s).map(|v| v.as_bytes().to_vec())
}

fn expand_traffic_macros(name: &[u8], s: &MenuState) -> Option<&'static str> {
    if !s.traffic_widget {
        return None;
    }
    if name == b"TrafficZoomAutoToggleActionName" {
        Some(if s.traffic_auto_zoom { "Manual" } else { "Auto" })
    } else if name == b"TrafficNorthUpToggleActionName" {
        Some(if s.traffic_north_up { "Track up" } else { "North up" })
    } else {
        None
    }
}

/// `LookupMacro`
fn lookup_macro(name: &[u8], invalid: &mut bool, s: &MenuState) -> Lookup {
    if name == b"CheckAirspace" {
        *invalid |= s.airspaces_empty;
        return None;
    }

    if let Some(v) = expand_task_macros_full(name, invalid, s) {
        return Some(v);
    }

    if let Some(v) = expand_traffic_macros(name, s) {
        return lit(v);
    }

    let vario_enabled = s.vario_enabled;
    let volume = s.vario_volume;

    if name == b"CheckFLARM" {
        *invalid |= !s.flarm_available;
        None
    } else if name == b"CheckWeather" {
        *invalid |= !s.have_rasp || s.rasp_items == 0;
        None
    } else if name == b"CheckCircling" {
        *invalid |= !s.circling;
        None
    } else if name == b"CheckVega" {
        *invalid |= !s.have_devices || !s.has_vega;
        None
    } else if name == b"CheckReplay" {
        *invalid |= s.movement_detected;
        None
    } else if name == b"CheckWaypointFile" {
        *invalid |= s.waypoints_empty;
        None
    } else if name == b"CheckLogger" {
        *invalid |= s.gps_replay;
        None
    } else if name == b"CheckNet" {
        // ohne HAVE_HTTP (net/http/Features.hpp) ist die Taste ungültig
        *invalid |= s.no_http;
        None
    } else if name == b"CheckTerrain" {
        *invalid |= !s.terrain_valid;
        None
    } else if name == b"CheckSTF" {
        lit(if s.stf_mode == TriState::True { "-> Vario" } else { "-> STF" })
    } else if name == b"AudioVolume" {
        // log2 über double, wie im Original; Ergebnis in unsigned
        let shown: u32 = if volume > 0 { 1 + (f64::from(volume).log2() as u32) } else { 0 };
        let buffer = snprintf("%u / 7", &[Arg::u(u64::from(shown))], 16);
        if vario_enabled { Some(buffer) } else { lit("-") }
    } else if name == b"AudioOnOff" {
        *invalid |= !vario_enabled || volume < 1;
        None
    } else if name == b"CheckAudioQuiet" {
        *invalid |= !vario_enabled || volume <= 1;
        None
    } else if name == b"CheckAudioLoud" {
        *invalid |= !vario_enabled || volume >= 100;
        None
    } else if name == b"LoggerActive" {
        lit(if s.have_logger && s.logger_active { "Stop" } else { "Start" })
    } else if name == b"SnailTrailToggleName" {
        lit(match s.trail {
            TrailLength::Off => "Long",
            TrailLength::Long => "Short",
            TrailLength::Short => "Full",
            TrailLength::Full => "Off",
        })
    } else if name == b"AirSpaceToggleName" {
        lit(if s.airspace_enabled { "Off" } else { "On" })
    } else if name == b"TerrainTopologyToggleName" || name == b"TerrainTopographyToggleName" {
        let mut val = 0u8;
        if s.topography_enabled {
            val += 1;
        }
        if s.terrain_enabled {
            val += 2;
        }
        lit(match val {
            0 => "Topography On",
            1 => "Terrain On",
            2 => "Terrain + Topography",
            _ => "Terrain Off",
        })
    } else if name == b"FullScreenToggleActionName" {
        lit(if s.full_screen { "Off" } else { "On" })
    } else if name == b"ZoomAutoToggleActionName" {
        lit(if s.auto_zoom { "Manual" } else { "Auto" })
    } else if name == b"TopologyToggleActionName" || name == b"TopographyToggleActionName" {
        lit(if s.topography_enabled { "Hide" } else { "Show" })
    } else if name == b"TerrainToggleActionName" {
        lit(if s.terrain_enabled { "Hide" } else { "Show" })
    } else if name == b"AirspaceToggleActionName" {
        lit(if s.airspace_enabled { "Hide" } else { "Show" })
    } else if name == b"MapLabelsToggleActionName" {
        const LABELS: [&str; 5] = ["All", "Task & Landables", "Task", "None", "Task & Airfields"];
        let i = u32::from(s.label_selection);
        lit(LABELS[((i + 1) % 5) as usize])
    } else if name == b"MacCreadyToggleActionName" {
        lit(if s.auto_mc { "Manual" } else { "Auto" })
    } else if name == b"AuxInfoToggleActionName" {
        lit(if s.auxiliary_enabled { "Off" } else { "On" })
    } else if name == b"DispModeClimbShortIndicator" {
        lit(star(s.force_display_mode == DisplayMode::Circling))
    } else if name == b"DispModeCruiseShortIndicator" {
        lit(star(s.force_display_mode == DisplayMode::Cruise))
    } else if name == b"DispModeAutoShortIndicator" {
        lit(star(s.force_display_mode == DisplayMode::None))
    } else if name == b"DispModeFinalShortIndicator" {
        lit(star(s.force_display_mode == DisplayMode::FinalGlide))
    } else if name == b"AirspaceModeAllShortIndicator" {
        lit(star(s.airspace_mode == AirspaceMode::AllOn))
    } else if name == b"AirspaceModeClipShortIndicator" {
        lit(star(s.airspace_mode == AirspaceMode::Clip))
    } else if name == b"AirspaceModeAutoShortIndicator" {
        lit(star(s.airspace_mode == AirspaceMode::Auto))
    } else if name == b"AirspaceModeBelowShortIndicator" {
        lit(star(s.airspace_mode == AirspaceMode::AllBelow))
    } else if name == b"AirspaceModeAllOffIndicator" {
        lit(star(s.airspace_mode == AirspaceMode::AllOff))
    } else if name == b"SnailTrailOffShortIndicator" {
        lit(star(s.trail == TrailLength::Off))
    } else if name == b"SnailTrailShortShortIndicator" {
        lit(star(s.trail == TrailLength::Short))
    } else if name == b"SnailTrailLongShortIndicator" {
        lit(star(s.trail == TrailLength::Long))
    } else if name == b"SnailTrailFullShortIndicator" {
        lit(star(s.trail == TrailLength::Full))
    } else if name == b"AirSpaceOffShortIndicator" {
        lit(star(!s.airspace_enabled))
    } else if name == b"AirSpaceOnShortIndicator" {
        lit(star(s.airspace_enabled))
    } else if name == b"FlarmDispToggleActionName" {
        lit(if s.traffic_gauge { "Off" } else { "On" })
    } else if name == b"NextPageName" {
        // static char label[64]; MakeTitle schreibt den Titel (gekürzt) hinein
        let mut label = [0u8; 64];
        let n = copy_truncate_string(&mut label, &s.next_page_title);
        Some(label[..n].to_vec())
    } else {
        None
    }
}

/// `DollarExpand(src, dest, lookup)`: `src` ohne abschließendes NUL; `dest` mindestens 1 Byte.
pub fn dollar_expand(src: &[u8], dest: &mut [u8], mut lookup: impl FnMut(&[u8]) -> Lookup) {
    let mut src = src;
    let mut dest = dest;
    while let Some(dollar) = src.windows(2).position(|w| w == b"$(") {
        let name_start = dollar + 2;
        let Some(rel) = src[name_start..].iter().position(|&b| b == b')') else { break };
        let closing = name_start + rel;
        let name = &src[name_start..closing];

        let prefix_size = dollar;
        if prefix_size >= dest.len() {
            break;
        }

        // den Teil bis zum Dollar kopieren
        dest[..prefix_size].copy_from_slice(&src[..dollar]);
        let (_, rest) = std::mem::take(&mut dest).split_at_mut(prefix_size);
        dest = rest;
        src = &src[closing + 1..];

        if let Some(ex) = lookup(name) {
            if ex.len() >= dest.len() {
                break;
            }
            dest[..ex.len()].copy_from_slice(&ex);
            let (_, rest) = std::mem::take(&mut dest).split_at_mut(ex.len());
            dest = rest;
        }
    }

    // den Rest kopieren
    copy_truncate_string(dest, src);
}

/// `ButtonLabel::ExpandMacros(In, dest)`: liefert `invalid`. `dest` wird wie im Original beschrieben.
pub fn expand_macros(input: &[u8], dest: &mut [u8], state: &MenuState) -> bool {
    let mut invalid = false;
    let end = input.iter().position(|&b| b == 0).unwrap_or(input.len());
    dollar_expand(&input[..end], dest, |name| lookup_macro(name, &mut invalid, state));
    invalid
}

#[cfg(test)]
mod tests {
    use super::*;

    fn expand(input: &str, n: usize, s: &MenuState) -> (String, bool) {
        let mut dest = vec![0xAAu8; n];
        let inv = expand_macros(input.as_bytes(), &mut dest, s);
        let end = dest.iter().position(|&b| b == 0).unwrap_or(n);
        (String::from_utf8_lossy(&dest[..end]).into_owned(), inv)
    }

    fn zustand() -> MenuState {
        MenuState { have_task_manager: true, ..MenuState::default() }
    }

    #[test]
    fn unbekannter_name_und_fehlende_klammer_bleiben_stehen() {
        let s = zustand();
        assert_eq!(expand("a$(Foo)b", 32, &s).0, "ab");
        assert_eq!(expand("a$(CheckFLARM", 32, &s).0, "a$(CheckFLARM");
        assert_eq!(expand("$()x", 32, &s).0, "x");
    }

    #[test]
    fn verschachtelung_endet_an_der_ersten_klammer() {
        let s = zustand();
        // "$($(CheckSTF))": Name ist "$(CheckSTF", unbekannt; Rest ")"
        assert_eq!(expand("$($(CheckSTF))", 32, &s).0, ")");
    }

    #[test]
    fn puffergrenze_bricht_ab() {
        let s = zustand();
        // Ausgabe "-> STF" (6 Zeichen) braucht Platz fuer das NUL: bei 6 Byte bricht DollarExpand ab
        assert_eq!(expand("$(CheckSTF)", 7, &s).0, "-> STF");
        assert_eq!(expand("$(CheckSTF)", 6, &s).0, "");
    }

    #[test]
    fn lautstaerke_und_mc_wert() {
        let mut s = zustand();
        s.vario_enabled = true;
        s.vario_volume = 100;
        assert_eq!(expand("$(AudioVolume)", 32, &s).0, "7 / 7");
        s.vario_enabled = false;
        assert_eq!(expand("$(AudioVolume)", 32, &s).0, "-");
    }

    #[test]
    fn ohne_aufgabenverwalter_ist_alles_ungueltig() {
        let s = MenuState::default();
        assert!(expand("$(CheckFLARM)", 32, &s).1);
    }
}
