// SPDX-License-Identifier: GPL-2.0-or-later
// Übersetzt aus OpenSoar/XCSoar (Copyright The XCSoar Project)

//! `src/Monitor` (WindMonitor, TaskAdvanceMonitor, TaskConstraintsMonitor, MatTaskMonitor,
//! AirspaceWarningMonitor, AllMonitors) samt `src/RateLimiter`.
//!
//! Nur die Entscheidungslogik: UI (PageActions, QuestionWidget, Message, Dialoge, Ton) wird als
//! aufgezeichnete Ereignisse ([`MonEvent`]) in [`World`] nachgebildet. Es gibt genau einen
//! "unteren Bereich" ([`Bottom`]); ein neues Widget ersetzt das alte, `RestoreBottom` entfernt es
//! (wie `MainWindow::SetBottomWidget`: die Destruktoren setzen `monitor.widget = nullptr`).
//! Die Uhr ist `World::now_ns` (ns, steady clock); der Timer des RateLimiters wird von
//! [`World::advance`] ausgelöst (Ersatz der Ereignisschleife).

use basis_core::time::period_clock::PeriodClock;
use computer::settings::WindSettings;
use computer::state::{DerivedInfo, MoreData};
use engine_airspace::intercept_solution::AirspaceInterceptSolution;
use engine_airspace::airspace::AirspacePtr;
use engine_airspace::warning::WarningState;
use engine_task::observation_zones::cylinder_zone::CylinderZone;
use engine_task::ordered::abstract_task_factory::TaskFactory;
use engine_task::ordered::task_advance::TaskAdvance;
use engine_task::ordered::TaskPointFactoryType;
use engine_task::task_manager::TaskManager;
use engine_task::waypoint::WaypointPtr as TaskWaypointPtr;
use engine_task::TaskType;
use engine_trace_wp::waypoint::{WaypointPtr, WaypointsAdapter};
use nmea::validity::Validity;
use std::rc::Rc;


const SECOND_NS: i64 = 1_000_000_000;
const MS_NS: i64 = 1_000_000;

/// `StaticString<256>::Format`: auf 255 Zeichen abgeschnitten (snprintf mit Puffergroesse 256)
fn fmt255(mut s: String) -> String {
    while s.len() > 255 {
        s.pop();
    }
    s
}

/// UI-Wirkungen, in der Reihenfolge ihres Auftretens.
#[derive(Clone, Debug, PartialEq)]
pub enum MonEvent {
    /// `PageActions::SetCustomBottom` (Text, Tastenbeschriftungen)
    SetCustomBottom(String, Vec<&'static str>),
    /// `QuestionWidget::SetMessage`
    SetMessage(String),
    /// `PageActions::RestoreBottom`
    RestoreBottom,
    /// `Message::AddMessage`
    Message(String),
    /// `PlayResource`
    PlaySound(&'static str),
    /// `ResetUserIdle`
    ResetUserIdle,
    /// `dlgAirspaceWarningsShowModal(manager, auto_close)`
    ShowModal(bool),
    /// `ProtectedAirspaceWarningManager::AcknowledgeInside` (Index im Luftraumvorrat)
    AckInside(usize),
    /// `...::AcknowledgeWarning`
    AckWarning(usize),
    /// `...::AcknowledgeDay`
    AckDay(usize),
    /// `TaskAdvance::SetArmed(true)`
    TaskArm,
    /// `AbstractTaskFactory::Insert` (Position, Ergebnis)
    TaskInsert(u32, bool),
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Owner {
    Arm,
    Mat,
    Air,
}

/// Das eine Widget im unteren Bereich.
pub struct Bottom {
    pub owner: Owner,
    pub message: String,
    pub buttons: Vec<&'static str>,
    /// AirspaceWarningWidget: Luftraum und Zustand
    pub airspace: Option<AirspacePtr>,
    pub state: WarningState,
    /// MatTaskAddWidget: Wegpunkt
    pub waypoint: Option<TaskWaypointPtr>,
}

/// `std::optional<AirspaceWarning>` des Warnmanagers (die Zugriffsfunktionen, die der Monitor nutzt).
#[derive(Clone)]
pub struct TopWarning {
    pub airspace: AirspacePtr,
    pub state: WarningState,
    pub active: bool,
    pub solution: AirspaceInterceptSolution,
}

/// UI-Zeitplan des Timers: Fälligkeit in ns oder keiner.
#[derive(Clone, Copy, Debug, Default)]
pub struct TimerState {
    pub pending: bool,
    pub due_ns: i64,
}

/// `RateLimiter` (Periode, Verzögerung) einschließlich seines `UI::Timer`.
pub struct RateLimiter {
    pub timer: TimerState,
    pub clock: PeriodClock,
    pub period: i64,
    pub delay: i64,
}

impl RateLimiter {
    /// Konstruktor: `period = _period - _delay`
    pub fn new(period: i64, delay: i64) -> Self {
        Self { timer: TimerState::default(), clock: PeriodClock::new(), period: period - delay, delay }
    }

    pub fn trigger(&mut self, now: i64) {
        if self.timer.pending {
            return;
        }
        let mut schedule = self.delay;
        let elapsed = self.clock.elapsed(now);
        if elapsed >= 0 && elapsed < self.period {
            schedule += self.period - elapsed;
        }
        self.timer = TimerState { pending: true, due_ns: now + schedule };
    }
}

/// Alles, was die Monitore von außen lesen oder bewirken.
pub struct World {
    pub now_ns: i64,
    pub basic: MoreData,
    pub calculated: DerivedInfo,
    pub wind: WindSettings,
    pub enable_airspace_warning_dialog: bool,
    pub has_pointer: bool,
    pub dialog_visible: bool,
    /// `backend_components->GetAirspaceWarnings() != nullptr`
    pub airspace_manager: bool,
    pub top: Option<TopWarning>,
    pub airspaces: Vec<AirspacePtr>,
    pub tm: TaskManager,
    pub wps: Rc<WaypointsAdapter>,
    pub bottom: Option<Bottom>,
    pub events: Vec<MonEvent>,
}

impl World {
    pub fn has_widget(&self, o: Owner) -> bool {
        matches!(&self.bottom, Some(b) if b.owner == o)
    }

    /// `PageActions::SetCustomBottom` (ersetzt ein vorhandenes Widget)
    pub fn set_custom_bottom(&mut self, b: Bottom) {
        self.events.push(MonEvent::SetCustomBottom(b.message.clone(), b.buttons.clone()));
        self.bottom = Some(b);
    }

    /// `PageActions::RestoreBottom`: das Widget wird zerstört
    pub fn restore_bottom(&mut self) {
        self.events.push(MonEvent::RestoreBottom);
        self.bottom = None;
    }

    fn airspace_index(&self, a: &AirspacePtr) -> usize {
        self.airspaces.iter().position(|x| Rc::ptr_eq(x, a)).unwrap_or(usize::MAX)
    }

    /// Ersatz von `FormatUserSpeed`: Hex der Double-Bits (k6 liefert die echte Fassung)
    pub fn format_user_speed(v: f64) -> String {
        format!("{:016x}", v.to_bits())
    }

    /// Ersatz von `FormatTimespanSmart(duration, 2)`
    pub fn format_timespan_smart(v: f64) -> String {
        format!("T{:016x}", v.to_bits())
    }

    /// Zeit um `ns` vorrücken; dabei fällige Timer des RateLimiters auslösen.
    pub fn advance(&mut self, ns: i64, all: &mut AllMonitors) {
        // C++-Treiber: int64-Summe (signed, UB bei Ueberlauf; arm64 rechnet modulo 2^64) - nur Pruefwelt, nie im Betrieb
        let target = self.now_ns.wrapping_add(ns);
        while all.limiter.timer.pending && all.limiter.timer.due_ns <= target {
            self.now_ns = self.now_ns.max(all.limiter.timer.due_ns);
            all.limiter.timer.pending = false;
            // RateLimiter::OnTimer
            all.limiter.clock.update(self.now_ns);
            all.run(self);
        }
        self.now_ns = target;
    }
}

// ------------------------------------------------------------------ WindMonitor

#[derive(Default)]
pub struct WindMonitor;

impl WindMonitor {
    pub fn reset(&mut self) {}

    pub fn check(&mut self, w: &mut World) {
        /* as soon as another wind setting is used, clear the manual wind */
        if w.calculated.wind_available.modified(&w.wind.manual_wind_available) {
            w.wind.manual_wind_available.clear();
        }
    }
}

// ------------------------------------------------------------------ TaskAdvanceMonitor

#[derive(Default)]
pub struct TaskAdvanceMonitor {
    pub last_active_index: u32,
    pub last_need_to_arm: bool,
}

impl TaskAdvanceMonitor {
    pub fn reset(&mut self) {
        self.last_active_index = 0;
        self.last_need_to_arm = false;
    }

    pub fn check(&mut self, w: &mut World) {
        let need_to_arm = w.calculated.ordered_task_stats.need_to_arm;
        let active_index = w.calculated.ordered_task_stats.active_index;
        if need_to_arm {
            if !w.has_widget(Owner::Arm) && (!self.last_need_to_arm || active_index != self.last_active_index) {
                w.set_custom_bottom(Bottom {
                    owner: Owner::Arm,
                    message: "In sector, arm advance when ready".to_string(),
                    buttons: vec!["Arm", "Dismiss"],
                    airspace: None,
                    state: WarningState::Clear,
                    waypoint: None,
                });
            }
        } else if w.has_widget(Owner::Arm) {
            w.restore_bottom();
        }
        self.last_active_index = active_index;
        self.last_need_to_arm = need_to_arm;
    }

    /// Schaltfläche des Widgets (0 = "Arm", 1 = "Dismiss")
    pub fn click(w: &mut World, i: usize) {
        if i == 0 {
            w.tm.set_task_advance().set_armed(true);
            w.events.push(MonEvent::TaskArm);
        }
        w.restore_bottom();
    }
}

// ------------------------------------------------------------------ TaskConstraintsMonitor

#[derive(Default)]
pub struct TaskConstraintsMonitor {
    pub max_start_speed_clock: PeriodClock,
}

impl TaskConstraintsMonitor {
    pub fn reset(&mut self) {
        self.max_start_speed_clock.reset();
    }

    fn in_start_sector(w: &World) -> bool {
        let c = &w.calculated;
        c.flight.flying
            && c.ordered_task_stats.task_valid
            && c.ordered_task_stats.active_index == 0
            && c.ordered_task_stats.inside_oz
    }

    pub fn check(&mut self, w: &mut World) {
        if Self::in_start_sector(w) {
            let settings = w.tm.get_ordered_task().get_ordered_task_settings().clone();
            let gs = w.basic.ground_speed;
            if w.basic.ground_speed_available.is_valid()
                && !settings.start_constraints.check_speed(gs, None)
                && self.max_start_speed_clock.check_update_at(w.now_ns, 30 * SECOND_NS)
            {
                let msg = fmt255(format!(
                    "Maximum start speed exceeded ({} > {})",
                    World::format_user_speed(gs),
                    World::format_user_speed(settings.start_constraints.max_speed)
                ));
                w.events.push(MonEvent::Message(msg));
            }
        } else {
            self.max_start_speed_clock.reset();
        }
    }
}

/// `PeriodClock::CheckUpdate` mit expliziter Zeit.
trait CheckUpdateAt {
    fn check_update_at(&mut self, now: i64, duration_ns: i64) -> bool;
}

impl CheckUpdateAt for PeriodClock {
    fn check_update_at(&mut self, now: i64, duration_ns: i64) -> bool {
        if self.check(now, duration_ns) {
            self.update(now);
            true
        } else {
            false
        }
    }
}

// ------------------------------------------------------------------ MatTaskMonitor

pub struct MatTaskMonitor {
    pub last_id: u32,
}

impl Default for MatTaskMonitor {
    fn default() -> Self {
        Self { last_id: u32::MAX }
    }
}

impl MatTaskMonitor {
    pub fn reset(&mut self) {
        self.last_id = u32::MAX;
    }

    /// Does this waypoint exist already in the task?
    fn is_in_task(w: &World, id: u32) -> bool {
        let task = w.tm.get_ordered_task();
        for i in 0..task.task_size() {
            if task.get_task_point(i as usize).get_waypoint_ptr().id.get() == id {
                return true;
            }
        }
        false
    }

    /// Is the current task point the finish point?
    fn finish_is_current(w: &World) -> bool {
        let task = w.tm.get_ordered_task();
        task.get_active_index().wrapping_add(1) == task.task_size()
    }

    fn find_mat_turnpoint(w: &World) -> Option<TaskWaypointPtr> {
        let c = &w.calculated;
        let stats = &c.ordered_task_stats;
        if c.common_stats.task_type != TaskType::ORDERED
            /* require a valid MAT task */
            || !stats.task_valid || !stats.is_mat
            /* task must be started already, but not finished */
            || !stats.start.has_started() || stats.task_finished
            /* not inside an existing observation zone */
            || stats.inside_oz
            /* valid GPS fix required to calculate nearest turn point */
            || !w.basic.location_available.is_valid()
            /* we must be heading finish, and here we may insert new points */
            || !Self::finish_is_current(w)
        {
            return None;
        }
        /* find the nearest turn point within the MAT cylinder standard radius */
        let wp: WaypointPtr = w.wps.waypoints().get_nearest_if(&w.basic.location, CylinderZone::MAT_RADIUS, |wp| wp.is_turnpoint())?;
        let tp = w.wps.to_task_ptr(&wp);
        if Self::is_in_task(w, tp.id.get()) {
            /* already in task */
            return None;
        }
        Some(tp)
    }

    pub fn check(&mut self, w: &mut World) {
        match Self::find_mat_turnpoint(w) {
            Some(wp) => {
                /* found a turn point: open a QuestionWidget (unless one already exists) */
                let id = wp.id.get();
                if !w.has_widget(Owner::Mat) && wp.id.get() != self.last_id {
                    let name = String::from_utf8_lossy(&wp.name).into_owned();
                    w.set_custom_bottom(Bottom {
                        owner: Owner::Mat,
                        message: fmt255(format!("{}\nAdd this turn point?", name)),
                        buttons: vec!["Add", "Dismiss"],
                        airspace: None,
                        state: WarningState::Clear,
                        waypoint: Some(wp),
                    });
                }
                self.last_id = id;
            }
            None => {
                /* no nearby turn point: close the QuestionWidget */
                if w.has_widget(Owner::Mat) {
                    w.restore_bottom();
                }
                self.last_id = u32::MAX;
            }
        }
    }

    /// Schaltfläche des Widgets (0 = "Add", 1 = "Dismiss")
    pub fn click(w: &mut World, i: usize) {
        if i == 0 {
            /* MatTaskAddWidget hält den Wegpunkt immer (Konstruktor, MatTaskMonitor.cpp:37-39) */
            let wp = w.bottom.as_ref().and_then(|b| b.waypoint.clone()).expect("MAT-Widget ohne Wegpunkt");
            Self::on_add(w, wp);
        }
        w.restore_bottom();
    }

    fn on_add(w: &mut World, wp: TaskWaypointPtr) {
        let idx = w.tm.get_ordered_task().task_size().wrapping_sub(1);
        let mut factory = TaskFactory::new(w.tm.get_ordered_task_mut());
        /* `tp != nullptr` (MatTaskMonitor.cpp:70): MAT_CYLINDER ist für die MAT-Fabrik immer gültig; das Widget gibt es nur bei stats.is_mat (MatTaskMonitor.cpp:123) */
        let tp = factory.create_intermediate_typed(TaskPointFactoryType::MAT_CYLINDER, wp).expect("MAT_CYLINDER ungültig");
        let ok = factory.insert(&tp, idx, false);
        w.events.push(MonEvent::TaskInsert(idx, ok));
    }
}

// ------------------------------------------------------------------ AirspaceWarningMonitor

#[derive(Default)]
pub struct AirspaceWarningMonitor {
    pub last: Validity,
}

impl AirspaceWarningMonitor {
    pub fn reset(&mut self, w: &World) {
        self.last = w.calculated.airspace_warnings.latest;
    }

    fn schedule(&mut self) {
        self.last.clear();
    }

    fn hide_widget(w: &mut World) {
        if w.has_widget(Owner::Air) {
            w.restore_bottom();
        }
    }

    fn make_message(name: &str, state: WarningState, solution: &AirspaceInterceptSolution) -> String {
        fmt255(if state == WarningState::Inside {
            format!("Inside airspace: {}", name)
        } else {
            format!("Near airspace: {} ({})", name, World::format_timespan_smart(solution.elapsed_time))
        })
    }

    /// `AirspaceWarningWidget::Update`
    fn update_widget(w: &mut World, top: &TopWarning) -> bool {
        let name = String::from_utf8_lossy(top.airspace.borrow().get_name().as_bytes()).into_owned();
        let msg = Self::make_message(&name, top.state, &top.solution);
        match &mut w.bottom {
            Some(b) if b.airspace.as_ref().is_some_and(|a| Rc::ptr_eq(a, &top.airspace)) => {
                b.state = top.state;
                b.message = msg.clone();
            }
            _ => return false,
        }
        w.events.push(MonEvent::SetMessage(msg));
        true
    }

    pub fn check(&mut self, w: &mut World) {
        let latest = w.calculated.airspace_warnings.latest;
        if !w.has_widget(Owner::Air) && latest == self.last {
            return;
        }
        /* there's a new airspace warning */
        self.last = latest;
        if !w.airspace_manager {
            Self::hide_widget(w);
            return;
        }
        if !w.has_pointer {
            /* "classic" list-only view for devices without touch screen */
            if w.dialog_visible {
                /* already visible */
                return;
            }
            // un-blank the display, play a sound
            w.events.push(MonEvent::ResetUserIdle);
            w.events.push(MonEvent::PlaySound("IDR_WAV_BEEPBWEEP"));
            // show airspace warnings dialog
            if w.enable_airspace_warning_dialog {
                w.events.push(MonEvent::ShowModal(true));
            }
            return;
        }
        let top = match &w.top {
            Some(t) if t.active => t.clone(),
            _ => {
                Self::hide_widget(w);
                return;
            }
        };
        if w.enable_airspace_warning_dialog {
            /* show airspace warning */
            if w.has_widget(Owner::Air) {
                if Self::update_widget(w, &top) {
                    return;
                }
                Self::hide_widget(w);
            }
            let name = String::from_utf8_lossy(top.airspace.borrow().get_name().as_bytes()).into_owned();
            w.set_custom_bottom(Bottom {
                owner: Owner::Air,
                message: Self::make_message(&name, top.state, &top.solution),
                buttons: vec!["ACK", "ACK Day", "More"],
                airspace: Some(top.airspace.clone()),
                state: top.state,
                waypoint: None,
            });
        }
        // un-blank the display, play a sound
        w.events.push(MonEvent::ResetUserIdle);
        w.events.push(MonEvent::PlaySound("IDR_WAV_BEEPBWEEP"));
    }

    /// Schaltfläche des Widgets (0 = "ACK", 1 = "ACK Day", 2 = "More")
    pub fn click(&mut self, w: &mut World, i: usize) {
        /* AllMonitors::click ruft nur bei Owner::Air, dann steht das Widget (AirspaceWarningMonitor.cpp, Widget-Callbacks) */
        let b = w.bottom.as_ref().expect("Luftraum-Widget fehlt");
        let (airspace, state) = (b.airspace.clone(), b.state);
        let idx = airspace.as_ref().map_or(usize::MAX, |a| w.airspace_index(a));
        match i {
            0 => {
                w.events.push(if state == WarningState::Inside { MonEvent::AckInside(idx) } else { MonEvent::AckWarning(idx) });
                self.schedule();
                w.restore_bottom();
            }
            1 => {
                w.events.push(MonEvent::AckDay(idx));
                self.schedule();
                w.restore_bottom();
            }
            _ => w.events.push(MonEvent::ShowModal(false)),
        }
    }
}

// ------------------------------------------------------------------ AllMonitors

pub struct AllMonitors {
    pub wind: WindMonitor,
    pub airspace_warnings: AirspaceWarningMonitor,
    pub task_constraints: TaskConstraintsMonitor,
    pub task_advance: TaskAdvanceMonitor,
    pub mat_task: MatTaskMonitor,
    pub limiter: RateLimiter,
}

impl AllMonitors {
    /// Konstruktor: RateLimiter(500 ms, 25 ms), `Reset()`, Blackboard-Listener anmelden
    pub fn new(w: &World) -> Self {
        let mut m = Self {
            wind: WindMonitor,
            airspace_warnings: AirspaceWarningMonitor::default(),
            task_constraints: TaskConstraintsMonitor::default(),
            task_advance: TaskAdvanceMonitor::default(),
            mat_task: MatTaskMonitor::default(),
            limiter: RateLimiter::new(500 * MS_NS, 25 * MS_NS),
        };
        m.reset(w);
        m
    }

    pub fn reset(&mut self, w: &World) {
        self.wind.reset();
        self.airspace_warnings.reset(w);
        self.task_constraints.reset();
        self.task_advance.reset();
        self.mat_task.reset();
    }

    pub fn check(&mut self, w: &mut World) {
        self.wind.check(w);
        self.airspace_warnings.check(w);
        self.task_constraints.check(w);
        self.task_advance.check(w);
        self.mat_task.check(w);
    }

    /// `AllMonitors::OnCalculatedUpdate`
    pub fn on_calculated_update(&mut self, w: &World) {
        self.limiter.trigger(w.now_ns);
    }

    /// `AllMonitors::Run`
    pub fn run(&mut self, w: &mut World) {
        self.check(w);
    }

    /// Schaltfläche des aktuellen Widgets anklicken
    pub fn click(&mut self, w: &mut World, i: usize) {
        let owner = match &w.bottom {
            Some(b) if i < b.buttons.len() => b.owner,
            _ => return,
        };
        match owner {
            Owner::Arm => TaskAdvanceMonitor::click(w, i),
            Owner::Mat => MatTaskMonitor::click(w, i),
            Owner::Air => self.airspace_warnings.click(w, i),
        }
    }
}
