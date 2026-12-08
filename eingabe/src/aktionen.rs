// SPDX-License-Identifier: GPL-2.0-or-later
// Übersetzt aus OpenSoar/XCSoar (Copyright The XCSoar Project): src/Input/InputEventsTask.cpp,
// InputEventsSettings.cpp, InputEventsAirspace.cpp
//
// Nur die Logik. Die globalen Einstellungen des Originals (CommonInterface) stehen in `Einstellungen`, alle Wirkungen
// nach außen gehen in Originalreihenfolge als `Aufruf` an `AktionHost`. InputEventsMap.cpp ist NICHT übersetzt.

/// Meldungstexte und Aufrufe in Originalreihenfolge
#[derive(Debug, Clone, PartialEq)]
pub enum Aufruf<'a> {
    /// `Message::AddMessage(text)` bzw. `(text, zusatz)`
    Meldung(&'a str, Option<&'a [u8]>),
    /// `Profile::Set(ProfileKeys::<schluessel>, wert)`
    ProfilSetzen(&'static str, u32),
    ActionSendMapSettings(bool),
    XcSendMapSettings(bool),
    TriggerMapUpdate,
    ForceCalculation,
    LeaseAnfang,
    LeaseEnde,
    SetTaskAdvance,
    SetArmed(bool),
    ToggleArmed,
    UpdateCommonStatsTask,
    GetCommonStats,
    ReadCommonStats,
    TaskManagerDialog,
    DoGoto,
    OffsetManualMacCready(f64),
    IncrementActiveTaskPoint(i32),
    IncrementActiveTaskPointArm(i32),
    Abort,
    Resume,
    SuspendAnfang,
    SuspendEnde,
    CheckDuplicateWaypoints,
    OptimiseWaypoints,
    TaskCommit,
    /// `TaskSave(LocalPath(misc))`: der Host bildet den Pfad
    TaskSave(&'a [u8]),
    ResetTask,
    VarioConfigure(bool, u8),
    SetBugs(f64),
    SetBallast(f64),
    SetTaskPolar,
    ProfilLaden(&'a [u8]),
    ProfilBenutzen,
    FehlerAnzeigen(&'static str),
    LuftraumListe,
    AlleWarnungenQuittieren,
    LuftraumWarnDialog,
    ToAircraftState,
    VisiblePredicate,
    LuftraumDetails,
}

/// `TaskAdvance::State`
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AdvanceZustand {
    Manual,
    Auto,
    StartArmed,
    StartDisarmed,
    TurnArmed,
    TurnDisarmed,
}

/// `TaskType` (Reihenfolge wie im Original)
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AufgabenModus {
    None,
    Ordered,
    Abort,
    Goto,
}

/// Werte aus `StartStats`
#[derive(Debug, Clone, Copy)]
pub struct StartWerte {
    pub altitude: f64,
    pub ground_speed: f64,
    pub time: f64,
}

/// Von den Ereignissen gelesene bzw. geänderte Einstellungen (Aufzählungen als Zahl wie im Original)
#[derive(Debug, Clone, Default)]
pub struct Einstellungen {
    pub vario_enabled: bool,
    pub vario_volume: u8,
    pub sound_deadband: u8,
    /// TrailSettings::Length: OFF, LONG, SHORT, FULL
    pub trail_length: u8,
    pub topography_enabled: bool,
    pub terrain_enable: bool,
    /// LabelSelection: ALL, TASK_AND_LANDABLE, TASK, NONE, TASK_AND_AIRFIELD
    pub label_selection: u8,
    /// AirspaceDisplayMode: ALLON, CLIP, AUTO, ALLBELOW, INSIDE, ALLOFF
    pub altitude_mode: u8,
    /// MapOrientation: TRACK_UP, NORTH_UP, TARGET_UP, HEADING_UP, WIND_UP
    pub cruise_orientation: u8,
    pub circling_orientation: u8,
    pub airspace_enable: bool,
    pub auto_mc: bool,
    pub bugs: f64,
    pub ballast: f64,
    /// Kelvin
    pub forecast_temperature: f64,
    pub map_file_changed: bool,
    pub waypoint_file_changed: bool,
    pub airspace_file_changed: bool,
    pub airfield_file_changed: bool,
}

/// Schnittstelle zu Oberfläche, Aufgabenverwaltung und Profil
pub trait AktionHost {
    fn einstellungen(&mut self) -> &mut Einstellungen;
    fn aufruf(&mut self, a: Aufruf<'_>);
    /// `backend_components->protected_task_manager != nullptr`
    fn has_task_manager(&self) -> bool;
    fn advance_state(&self) -> AdvanceZustand;
    fn task_mode(&self) -> AufgabenModus;
    fn check_ordered_task(&mut self) -> bool;
    fn location_available(&self) -> bool;
    /// `ShowWaypointListDialog(...) != nullptr`
    fn waypoint_list_dialog(&mut self) -> bool;
    /// `TaskFile::GetTask(LocalPath(misc), ...) != nullptr`
    fn load_task(&mut self, misc: &[u8]) -> bool;
    /// `None`, wenn `!start_stats.HasStarted()`
    fn start_stats(&self) -> Option<StartWerte>;
    fn glide_mc(&self) -> f64;
    fn user_vspeed_step(&self) -> f64;
    fn to_sys_vspeed(&self, v: f64) -> f64;
    fn format_altitude(&self, v: f64) -> Vec<u8>;
    fn format_speed(&self, v: f64) -> Vec<u8>;
    fn format_vspeed(&self, v: f64, include_sign: bool) -> Vec<u8>;
    /// `FormatLocalTimeHHMM(time, utc_offset)`
    fn format_local_time(&self, time: f64) -> Vec<u8>;
    fn temperature_to_user(&self, kelvin: f64) -> f64;
    /// `Profile::SaveFile()`; false = Ausnahme
    fn profile_save_file(&mut self, path: &[u8]) -> bool;
    /// `GetAirspaceWarnings()`: None = nullptr, sonst `IsEmpty()`
    fn airspace_warnings_empty(&self) -> Option<bool>;
    /// `FindSoonestAirspace(..., 30 min)` mit dem MacCready der Polarenkopie
    fn find_soonest_airspace(&mut self, mc: f64, minutes: u32) -> bool;
}

fn meldung<H: AktionHost + ?Sized>(h: &mut H, text: &str) {
    h.aufruf(Aufruf::Meldung(text, None));
}

fn common_stats<H: AktionHost + ?Sized>(h: &mut H) {
    h.aufruf(Aufruf::UpdateCommonStatsTask);
    h.aufruf(Aufruf::GetCommonStats);
    h.aufruf(Aufruf::ReadCommonStats);
}

fn trigger_redraw<H: AktionHost + ?Sized>(h: &mut H) {
    if !h.location_available() {
        h.aufruf(Aufruf::ForceCalculation);
    }
    h.aufruf(Aufruf::TriggerMapUpdate);
}

/// `eventArmAdvance`
fn arm_advance<H: AktionHost + ?Sized>(h: &mut H, misc: &[u8]) {
    if !h.has_task_manager() {
        return;
    }
    h.aufruf(Aufruf::LeaseAnfang);
    h.aufruf(Aufruf::SetTaskAdvance);
    match misc {
        b"on" => h.aufruf(Aufruf::SetArmed(true)),
        b"off" => h.aufruf(Aufruf::SetArmed(false)),
        b"toggle" => h.aufruf(Aufruf::ToggleArmed),
        b"show" => {
            let t = match h.advance_state() {
                AdvanceZustand::Manual => "Advance manually",
                AdvanceZustand::Auto => "Advance automatically",
                AdvanceZustand::StartArmed => "Ready to start",
                AdvanceZustand::StartDisarmed => "Hold start",
                AdvanceZustand::TurnArmed => "Ready to turn",
                AdvanceZustand::TurnDisarmed => "Hold turn",
            };
            meldung(h, t);
        }
        _ => {}
    }
    common_stats(h);
    h.aufruf(Aufruf::LeaseEnde);
}

/// `eventGotoLookup`
fn goto_lookup<H: AktionHost + ?Sized>(h: &mut H) {
    if !h.has_task_manager() {
        return;
    }
    if h.waypoint_list_dialog() {
        h.aufruf(Aufruf::DoGoto);
        trigger_redraw(h);
    }
}

/// `eventMacCready`
fn mac_cready<H: AktionHost + ?Sized>(h: &mut H, misc: &[u8]) {
    if !h.has_task_manager() {
        return;
    }
    let mc = h.glide_mc();
    match misc {
        b"up" => {
            let step = h.to_sys_vspeed(h.user_vspeed_step());
            h.aufruf(Aufruf::OffsetManualMacCready(step));
        }
        b"down" => {
            let step = h.to_sys_vspeed(h.user_vspeed_step());
            h.aufruf(Aufruf::OffsetManualMacCready(-step));
        }
        b"auto toggle" => {
            let v = !h.einstellungen().auto_mc;
            h.einstellungen().auto_mc = v;
            h.aufruf(Aufruf::ProfilSetzen("AutoMc", v.into()));
        }
        b"auto on" => {
            h.einstellungen().auto_mc = true;
            h.aufruf(Aufruf::ProfilSetzen("AutoMc", 1));
        }
        b"auto off" => {
            h.einstellungen().auto_mc = false;
            h.aufruf(Aufruf::ProfilSetzen("AutoMc", 0));
        }
        b"auto show" => {
            let t = if h.einstellungen().auto_mc { "Auto. MacCready on" } else { "Auto. MacCready off" };
            meldung(h, t);
        }
        b"show" => {
            let s = h.format_vspeed(mc, false);
            h.aufruf(Aufruf::Meldung("MacCready ", Some(&s)));
        }
        _ => {}
    }
}

/// `eventAdjustWaypoint`
fn adjust_waypoint<H: AktionHost + ?Sized>(h: &mut H, misc: &[u8]) {
    if !h.has_task_manager() {
        return;
    }
    match misc {
        b"next" | b"nextwrap" => h.aufruf(Aufruf::IncrementActiveTaskPoint(1)),
        b"previous" | b"previouswrap" => h.aufruf(Aufruf::IncrementActiveTaskPoint(-1)),
        b"nextarm" => h.aufruf(Aufruf::IncrementActiveTaskPointArm(1)),
        b"previousarm" => h.aufruf(Aufruf::IncrementActiveTaskPointArm(-1)),
        _ => {}
    }
    h.aufruf(Aufruf::LeaseAnfang);
    common_stats(h);
    h.aufruf(Aufruf::LeaseEnde);
    trigger_redraw(h);
}

/// `eventAbortTask`
fn abort_task<H: AktionHost + ?Sized>(h: &mut H, misc: &[u8]) {
    if !h.has_task_manager() {
        return;
    }
    h.aufruf(Aufruf::LeaseAnfang);
    match misc {
        b"abort" => h.aufruf(Aufruf::Abort),
        b"resume" => h.aufruf(Aufruf::Resume),
        b"show" => {
            let t = match h.task_mode() {
                AufgabenModus::Abort => "Task aborted",
                AufgabenModus::Goto => "Go to target",
                AufgabenModus::Ordered => "Ordered task",
                AufgabenModus::None => "No task",
            };
            meldung(h, t);
        }
        _ => match h.task_mode() {
            AufgabenModus::None | AufgabenModus::Ordered => h.aufruf(Aufruf::Abort),
            AufgabenModus::Goto => {
                if h.check_ordered_task() {
                    h.aufruf(Aufruf::Resume);
                } else {
                    h.aufruf(Aufruf::Abort);
                }
            }
            AufgabenModus::Abort => h.aufruf(Aufruf::Resume),
        },
    }
    common_stats(h);
    trigger_redraw(h);
    h.aufruf(Aufruf::LeaseEnde);
}

/// `eventTaskLoad`
fn task_load<H: AktionHost + ?Sized>(h: &mut H, misc: &[u8]) {
    if !h.has_task_manager() {
        return;
    }
    if !misc.is_empty() && h.load_task(misc) {
        h.aufruf(Aufruf::SuspendAnfang);
        h.aufruf(Aufruf::CheckDuplicateWaypoints);
        h.aufruf(Aufruf::OptimiseWaypoints);
        h.aufruf(Aufruf::SuspendEnde);
        h.aufruf(Aufruf::TaskCommit);
    }
    trigger_redraw(h);
}

/// `snprintf` in einen Puffer der Größe `n`: höchstens n-1 Bytes
fn kuerzen(mut v: Vec<u8>, n: usize) -> Vec<u8> {
    v.truncate(n - 1);
    v
}

/// `eventTaskTransition`
fn task_transition<H: AktionHost + ?Sized>(h: &mut H, misc: &[u8]) {
    if !h.has_task_manager() {
        return;
    }
    match misc {
        b"start" => {
            let Some(s) = h.start_stats() else { return };
            let mut t = b"\r\nAltitude: ".to_vec();
            t.extend(h.format_altitude(s.altitude));
            t.extend_from_slice(b"\r\nSpeed:");
            t.extend(h.format_speed(s.ground_speed));
            t.extend_from_slice(b"\r\nTime: ");
            t.extend(h.format_local_time(s.time));
            let t = kuerzen(t, 120);
            h.aufruf(Aufruf::Meldung("Task start", Some(&t)));
        }
        b"next" => meldung(h, "Next turnpoint"),
        b"finish" => meldung(h, "Task finished"),
        _ => {}
    }
}

/// `eventSounds`
fn sounds<H: AktionHost + ?Sized>(h: &mut H, misc: &[u8]) {
    let enabled = h.einstellungen().vario_enabled;
    let e = h.einstellungen();
    match misc {
        b"toggle" => e.vario_enabled = !enabled,
        b"on" => e.vario_enabled = true,
        b"off" => e.vario_enabled = false,
        b"quieter" => e.vario_volume = (e.vario_volume / 2).max(1),
        b"louder" => {
            // uint8_t: das Verdoppeln läuft wie im Original über
            e.vario_volume = if e.vario_volume > 0 { e.vario_volume.wrapping_mul(2) } else { 2 };
            e.vario_volume = e.vario_volume.min(100);
        }
        b"show" => {
            meldung(h, if enabled { "Vario sounds on" } else { "Vario sounds off" });
            return;
        }
        _ => {}
    }
    let (neu, vol) = (h.einstellungen().vario_enabled, h.einstellungen().vario_volume);
    h.aufruf(Aufruf::VarioConfigure(neu, vol));
    if neu != enabled {
        h.aufruf(Aufruf::ProfilSetzen("SoundAudioVario", neu.into()));
    }
}

/// `eventSnailTrail`
fn snail_trail<H: AktionHost + ?Sized>(h: &mut H, misc: &[u8]) {
    let e = h.einstellungen();
    match misc {
        b"toggle" => e.trail_length = ((u32::from(e.trail_length) + 1) % 4) as u8,
        b"off" => e.trail_length = 0,
        b"long" => e.trail_length = 1,
        b"short" => e.trail_length = 2,
        b"full" => e.trail_length = 3,
        b"show" => {
            let t = match e.trail_length {
                0 => Some("Snail trail off"),
                1 => Some("Long snail trail"),
                2 => Some("Short snail trail"),
                3 => Some("Full snail trail"),
                _ => None,
            };
            if let Some(t) = t {
                meldung(h, t);
            }
        }
        _ => {}
    }
    h.aufruf(Aufruf::ActionSendMapSettings(true));
}

/// `eventTerrainTopography` (und `eventTerrainTopology`)
fn terrain_topography<H: AktionHost + ?Sized>(h: &mut H, misc: &[u8]) {
    let v = match misc {
        b"terrain toggle" => Some(-2),
        b"topography toggle" | b"topology toggle" => Some(-3),
        b"terrain on" => Some(3),
        b"terrain off" => Some(4),
        b"topography on" | b"topology on" => Some(1),
        b"topography off" | b"topology off" => Some(2),
        b"show" => Some(0),
        b"toggle" => Some(-1),
        _ => None,
    };
    if let Some(v) = v {
        sub_terrain_topography(h, v);
    }
    h.aufruf(Aufruf::XcSendMapSettings(true));
}

fn sub_terrain_topography<H: AktionHost + ?Sized>(h: &mut H, vswitch: i32) {
    let e = h.einstellungen();
    match vswitch {
        -1 => {
            let mut val = u8::from(e.topography_enabled) + 2 * u8::from(e.terrain_enable) + 1;
            if val > 3 {
                val = 0;
            }
            e.topography_enabled = val & 1 == 1;
            e.terrain_enable = val & 2 == 2;
        }
        -2 => e.terrain_enable = !e.terrain_enable,
        -3 => e.topography_enabled = !e.topography_enabled,
        1 => e.topography_enabled = true,
        2 => e.topography_enabled = false,
        3 => e.terrain_enable = true,
        4 => e.terrain_enable = false,
        0 => {
            let an = |b: bool| if b { "On" } else { "Off" };
            let buf = format!("\r\n{} / {}", an(e.topography_enabled), an(e.terrain_enable));
            h.aufruf(Aufruf::Meldung("Topography/Terrain", Some(buf.as_bytes())));
            return;
        }
        _ => {}
    }
    let (topo, terr) = (h.einstellungen().topography_enabled, h.einstellungen().terrain_enable);
    h.aufruf(Aufruf::ProfilSetzen("DrawTopography", topo.into()));
    h.aufruf(Aufruf::ProfilSetzen("DrawTerrain", terr.into()));
    h.aufruf(Aufruf::XcSendMapSettings(true));
}

/// `eventAudioDeadband`
fn audio_deadband<H: AktionHost + ?Sized>(h: &mut H, misc: &[u8]) {
    let e = h.einstellungen();
    if misc == b"+" {
        if e.sound_deadband >= 40 {
            return;
        }
        e.sound_deadband += 1;
    }
    if misc == b"-" {
        if e.sound_deadband == 0 {
            return;
        }
        e.sound_deadband -= 1;
    }
    let d = e.sound_deadband;
    h.aufruf(Aufruf::ProfilSetzen("SoundDeadband", d.into()));
}

/// `eventBugs`
fn bugs<H: AktionHost + ?Sized>(h: &mut H, misc: &[u8]) {
    if !h.has_task_manager() {
        return;
    }
    let mut b = h.einstellungen().bugs;
    let alt = b;
    match misc {
        b"up" => {
            b += 1.0 / 10.0;
            if b > 1.0 {
                b = 1.0;
            }
        }
        b"down" => {
            b -= 1.0 / 10.0;
            if b < 0.5 {
                b = 0.5;
            }
        }
        b"max" => b = 1.0,
        b"min" => b = 0.5,
        b"show" => {
            let t = ((b * 100.0) as i32).to_string();
            h.aufruf(Aufruf::Meldung("Bugs performance", Some(t.as_bytes())));
        }
        _ => {}
    }
    if b != alt {
        h.einstellungen().bugs = b;
        h.aufruf(Aufruf::SetBugs(b));
        h.aufruf(Aufruf::SetTaskPolar);
    }
}

/// `eventBallast`
fn ballast<H: AktionHost + ?Sized>(h: &mut H, misc: &[u8]) {
    if !h.has_task_manager() {
        return;
    }
    let mut b = h.einstellungen().ballast;
    let alt = b;
    match misc {
        b"up" => {
            b += 1.0 / 10.0;
            if b >= 1.0 {
                b = 1.0;
            }
        }
        b"down" => {
            b -= 1.0 / 10.0;
            if b < 0.0 {
                b = 0.0;
            }
        }
        b"max" => b = 1.0,
        b"min" => b = 0.0,
        b"show" => {
            let t = ((b * 100.0) as i32).to_string();
            h.aufruf(Aufruf::Meldung("Ballast %", Some(t.as_bytes())));
        }
        _ => {}
    }
    if b != alt {
        h.einstellungen().ballast = b;
        h.aufruf(Aufruf::SetBallast(b));
        h.aufruf(Aufruf::SetTaskPolar);
    }
}

/// `eventProfileLoad`
fn profile_load<H: AktionHost + ?Sized>(h: &mut H, misc: &[u8]) {
    if misc.is_empty() {
        return;
    }
    h.aufruf(Aufruf::ProfilLaden(misc));
    let e = h.einstellungen();
    e.map_file_changed = true;
    e.waypoint_file_changed = true;
    e.airspace_file_changed = true;
    e.airfield_file_changed = true;
    h.aufruf(Aufruf::ProfilBenutzen);
}

/// `eventAdjustForecastTemperature`
fn forecast_temperature<H: AktionHost + ?Sized>(h: &mut H, misc: &[u8]) {
    match misc {
        b"+" => h.einstellungen().forecast_temperature += 1.0,
        b"-" => h.einstellungen().forecast_temperature -= 1.0,
        b"show" => {
            let k = h.einstellungen().forecast_temperature;
            let t = format!("{:.6}", h.temperature_to_user(k));
            // char Temp[100]
            let t = kuerzen(t.into_bytes(), 100);
            h.aufruf(Aufruf::Meldung("Forecast temperature", Some(&t)));
        }
        _ => {}
    }
}

/// `eventDeclutterLabels`
fn declutter_labels<H: AktionHost + ?Sized>(h: &mut H, misc: &[u8]) {
    const MSG: [&str; 5] = ["All", "Task & Landables", "Task", "None", "Task & Airfields"];
    const ACTIONS: [&[u8]; 5] = [b"all", b"task+landables", b"task", b"none", b"task+airfields"];
    let wls = h.einstellungen().label_selection;
    if misc == b"toggle" {
        let n = ((u32::from(wls) + 1) % 5) as u8;
        h.einstellungen().label_selection = n;
        h.aufruf(Aufruf::ProfilSetzen("WaypointLabelSelection", n.into()));
    } else if misc == b"show" {
        let t = format!("Waypoint labels: {}", MSG[usize::from(wls)]);
        meldung(h, &t);
    } else if let Some(i) = ACTIONS.iter().position(|a| *a == misc) {
        h.einstellungen().label_selection = i as u8;
    }
    let n = h.einstellungen().label_selection;
    h.aufruf(Aufruf::ProfilSetzen("WaypointLabelSelection", n.into()));
    h.aufruf(Aufruf::ActionSendMapSettings(true));
}

/// `eventAirspaceDisplayMode`
fn airspace_display_mode<H: AktionHost + ?Sized>(h: &mut H, misc: &[u8]) {
    let m = match misc {
        b"all" => Some(0),
        b"clip" => Some(1),
        b"auto" => Some(2),
        b"below" => Some(3),
        b"off" => Some(5),
        _ => None,
    };
    if let Some(m) = m {
        h.einstellungen().altitude_mode = m;
    }
    h.aufruf(Aufruf::TriggerMapUpdate);
}

fn orientierung(misc: &[u8]) -> Option<u8> {
    match misc {
        b"northup" => Some(1),
        b"trackup" => Some(0),
        b"headingup" => Some(3),
        b"targetup" => Some(2),
        b"windup" => Some(4),
        _ => None,
    }
}

/// `eventAirSpace`
fn air_space<H: AktionHost + ?Sized>(h: &mut H, misc: &[u8]) {
    let e = h.einstellungen();
    match misc {
        b"toggle" => e.airspace_enable = !e.airspace_enable,
        b"off" => e.airspace_enable = false,
        b"on" => e.airspace_enable = true,
        b"show" => {
            let an = e.airspace_enable;
            meldung(h, if an { "Show airspace on" } else { "Show airspace off" });
            return;
        }
        b"list" => {
            h.aufruf(Aufruf::LuftraumListe);
            return;
        }
        _ => {}
    }
    h.aufruf(Aufruf::ActionSendMapSettings(true));
}

/// `eventNearestAirspaceDetails`
fn nearest_airspace_details<H: AktionHost + ?Sized>(h: &mut H) {
    let warnings = h.airspace_warnings_empty();
    if warnings == Some(false) {
        h.aufruf(Aufruf::LuftraumWarnDialog);
        return;
    }
    h.aufruf(Aufruf::ToAircraftState);
    h.aufruf(Aufruf::VisiblePredicate);
    let mc = h.glide_mc();
    // std::max(mc, 1.): NaN bleibt NaN
    let mc = if mc < 1.0 { 1.0 } else { mc };
    if !h.find_soonest_airspace(mc, 30) {
        return;
    }
    h.aufruf(Aufruf::LuftraumDetails);
}

/// Führt die Ereignisfunktion `name` (wie in Text2Event) aus; false, wenn sie nicht hier übersetzt ist.
pub fn ausfuehren<H: AktionHost + ?Sized>(h: &mut H, name: &str, misc: &[u8]) -> bool {
    match name {
        "eventArmAdvance" => arm_advance(h, misc),
        "eventCalculator" => {
            h.aufruf(Aufruf::TaskManagerDialog);
            trigger_redraw(h);
        }
        "eventGotoLookup" => goto_lookup(h),
        "eventMacCready" => mac_cready(h, misc),
        "eventAdjustWaypoint" => adjust_waypoint(h, misc),
        "eventAbortTask" => abort_task(h, misc),
        "eventTaskLoad" => task_load(h, misc),
        "eventTaskSave" => {
            if h.has_task_manager() && !misc.is_empty() {
                h.aufruf(Aufruf::TaskSave(misc));
            }
        }
        "eventTaskTransition" => task_transition(h, misc),
        "eventResetTask" => {
            if h.has_task_manager() {
                h.aufruf(Aufruf::ResetTask);
            }
        }
        "eventSounds" => sounds(h, misc),
        "eventSnailTrail" => snail_trail(h, misc),
        "eventTerrainTopology" | "eventTerrainTopography" => terrain_topography(h, misc),
        "eventAudioDeadband" => audio_deadband(h, misc),
        "eventBugs" => bugs(h, misc),
        "eventBallast" => ballast(h, misc),
        "eventProfileLoad" => profile_load(h, misc),
        "eventProfileSave" => {
            if !misc.is_empty() && !h.profile_save_file(misc) {
                h.aufruf(Aufruf::FehlerAnzeigen("Failed to save file."));
            }
        }
        "eventAdjustForecastTemperature" => forecast_temperature(h, misc),
        "eventDeclutterLabels" => declutter_labels(h, misc),
        "eventAirspaceDisplayMode" => airspace_display_mode(h, misc),
        "eventOrientationCruise" => {
            if let Some(o) = orientierung(misc) {
                h.einstellungen().cruise_orientation = o;
            }
            h.aufruf(Aufruf::ActionSendMapSettings(true));
        }
        "eventOrientationCircling" => {
            if let Some(o) = orientierung(misc) {
                h.einstellungen().circling_orientation = o;
            }
            h.aufruf(Aufruf::ActionSendMapSettings(true));
        }
        "eventAirSpace" => air_space(h, misc),
        "eventClearAirspaceWarnings" => {
            if h.airspace_warnings_empty().is_some() {
                h.aufruf(Aufruf::AlleWarnungenQuittieren);
            }
        }
        "eventNearestAirspaceDetails" => nearest_airspace_details(h),
        _ => return false,
    }
    true
}
