// SPDX-License-Identifier: GPL-2.0-or-later
// Übersetzt aus OpenSoar/XCSoar (Copyright The XCSoar Project)

//! Tracking/SkyLines/Glue.cpp, Tracking/LiveTrack24/Glue.cpp und Tracking/TrackingGlue.cpp:
//! nur die Entscheidungslogik (Intervalle, Zustände, was wann gesendet wird).
//! Weggelassen: Sockets, Threads (Co::InjectTask), Namensauflösung, Profil.
//! Gesendete Pakete landen in `sent`, LiveTrack24-Anfragen gehen über [`Lt24Net`].

use std::collections::{BTreeMap, VecDeque};

use basis_core::time::{BrokenDate, BrokenDateTime, GpsClock, TimeStamp};
use basis_core::units::{Unit, system::to_user_unit};
use computer::state::{DerivedInfo, MoreData};
use geo_core::{AGeoPoint, GeoPoint};
use math_core::Angle;

use crate::assemble::to_fix;
use crate::client::*;
use crate::livetrack24::{self as lt, vehicle_type};
use crate::queue::Queue;

const CLOUD_INTERVAL: f64 = 60.0;

/// Net-Zustand (net/State.hpp); auf Android liest GetNetState() ihn aus Java.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum NetState {
    Unknown,
    Disconnected,
    Connected,
    Roaming,
}

/// util/TriState.hpp
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum TriState {
    False,
    True,
    Unknown,
}

#[derive(Clone, Debug)]
pub struct CloudSettings {
    pub enabled: TriState,
    pub show_thermals: bool,
    pub key: u64,
}

#[derive(Clone, Debug)]
pub struct SkyLinesSettings {
    pub enabled: bool,
    pub roaming: bool,
    pub traffic_enabled: bool,
    pub near_traffic_enabled: bool,
    pub interval: u32,
    pub key: u64,
    pub cloud: CloudSettings,
}

impl SkyLinesSettings {
    pub fn set_defaults() -> Self {
        Self {
            enabled: false,
            roaming: true,
            traffic_enabled: false,
            near_traffic_enabled: false,
            interval: 5,
            key: 0,
            cloud: CloudSettings { enabled: TriState::Unknown, show_thermals: true, key: 0 },
        }
    }
}

#[derive(Clone, Debug)]
pub struct Lt24Settings {
    pub enabled: bool,
    pub server: Vec<u8>,
    pub username: Vec<u8>,
    pub password: Vec<u8>,
    pub interval: u32,
    /// LiveTrack24::Settings::VehicleType (0 Glider ... 5 Hanggleiter starr)
    pub vehicle_type: u8,
    pub vehicle_name: Vec<u8>,
}

impl Lt24Settings {
    pub fn set_defaults() -> Self {
        Self {
            enabled: false,
            server: b"www.livetrack24.com".to_vec(),
            username: Vec::new(),
            password: Vec::new(),
            interval: 60,
            vehicle_type: 0,
            vehicle_name: Vec::new(),
        }
    }
}

#[derive(Clone, Debug)]
pub struct TrackingSettings {
    pub skylines: SkyLinesSettings,
    pub livetrack24: Lt24Settings,
}

impl TrackingSettings {
    pub fn set_defaults() -> Self {
        Self { skylines: SkyLinesSettings::set_defaults(), livetrack24: Lt24Settings::set_defaults() }
    }
}

// ------------------------------------------------------------------ SkyLines

/// Zustand eines SkyLinesTracking::Client (Schlüssel, Auflösung läuft, Socket offen).
#[derive(Clone, Debug, Default)]
struct ClientState {
    key: u64,
    resolving: bool,
    connected: bool,
}

impl ClientState {
    fn is_defined(&self) -> bool {
        self.resolving || self.connected
    }
    fn close(&mut self) {
        self.resolving = false;
        self.connected = false;
    }
    fn open(&mut self) {
        self.close();
        self.resolving = true;
    }
}

/// Welcher Client ein Paket gesendet hat.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Which {
    Main,
    Cloud,
}

pub struct SkyLinesGlue {
    client: ClientState,
    interval: f64,
    clock: GpsClock,
    traffic_clock: GpsClock,
    thermal_clock: GpsClock,
    traffic_enabled: bool,
    near_traffic_enabled: bool,
    thermal_enabled: bool,
    roaming: bool,
    queue: Option<Queue>,
    cloud_client: ClientState,
    cloud_clock: GpsClock,
    last_climb_time: TimeStamp,
    /// Alle gesendeten Datagramme in Reihenfolge.
    pub sent: Vec<(Which, Vec<u8>)>,
}

#[allow(clippy::new_without_default)] // kein Default im Original
impl SkyLinesGlue {
    pub fn new() -> Self {
        Self {
            client: ClientState::default(),
            interval: 0.0,
            clock: GpsClock::new(),
            traffic_clock: GpsClock::new(),
            thermal_clock: GpsClock::new(),
            traffic_enabled: false,
            near_traffic_enabled: false,
            thermal_enabled: false,
            roaming: true,
            queue: None,
            cloud_client: ClientState::default(),
            cloud_clock: GpsClock::new(),
            last_climb_time: TimeStamp::undefined(),
            sent: Vec::new(),
        }
    }

    fn client_mut(&mut self, which: Which) -> &mut ClientState {
        match which {
            Which::Main => &mut self.client,
            Which::Cloud => &mut self.cloud_client,
        }
    }

    /// Ob für diesen Client gerade eine Namensauflösung läuft.
    pub fn is_resolving(&self, which: Which) -> bool {
        match which {
            Which::Main => self.client.resolving,
            Which::Cloud => self.cloud_client.resolving,
        }
    }

    /// Client::OnResolverSuccess mit mindestens einer Adresse: Auflösung beendet, Socket offen.
    pub fn resolver_success(&mut self, which: Which) {
        let c = self.client_mut(which);
        c.resolving = false;
        c.connected = true;
    }

    /// Client::OnResolverSuccess mit leerer Adressliste: Auflösung beendet, nicht verbunden.
    pub fn resolver_empty(&mut self, which: Which) {
        self.client_mut(which).resolving = false;
    }

    /// (IsDefined, IsConnected) des Clients.
    pub fn client_flags(&self, which: Which) -> (bool, bool) {
        let c = match which {
            Which::Main => &self.client,
            Which::Cloud => &self.cloud_client,
        };
        (c.is_defined(), c.connected)
    }

    pub fn has_queue(&self) -> bool {
        self.queue.is_some()
    }

    /// Client::SendPing (im Original von keiner Stelle aufgerufen, nur ueber den Differenztest erreichbar).
    pub fn send_ping(&mut self, which: Which, id: u16) {
        let key = match which {
            Which::Main => self.client.key,
            Which::Cloud => self.cloud_client.key,
        };
        self.sent.push((which, crate::client::send_ping(key, id)));
    }

    pub fn request_user_name(&mut self, user_id: u32) {
        let p = send_user_name_request(self.client.key, user_id);
        self.sent.push((Which::Main, p));
    }

    fn is_connected(&self, net: NetState) -> bool {
        match net {
            NetState::Unknown => true,
            NetState::Disconnected => false,
            NetState::Connected => true,
            NetState::Roaming => self.roaming,
        }
    }

    fn send_fixes(&mut self, basic: &MoreData, net: NetState) {
        if !basic.time_available.is_valid() {
            self.clock.reset();
            return;
        }
        if !self.is_connected(net) {
            if self.clock.check_advance(basic.time, self.interval) {
                self.queue.get_or_insert_with(Queue::new).push(&to_fix(self.client.key, basic));
            }
            return;
        }
        if let Some(q) = self.queue.as_mut() {
            let mut n = 8u32;
            while n > 0 {
                n -= 1;
                let packet = *q.peek();
                self.sent.push((Which::Main, packet.to_vec()));
                q.pop();
                if q.is_empty() {
                    self.queue = None;
                    break;
                }
            }
        } else if self.clock.check_advance(basic.time, self.interval) {
            self.sent.push((Which::Main, send_fix(self.client.key, basic)));
        }
    }

    fn send_cloud_fix(&mut self, basic: &MoreData, calculated: &DerivedInfo, net: NetState) {
        if !basic.time_available.is_valid() {
            self.cloud_clock.reset();
            return;
        }
        if !basic.location_available.is_valid() || !calculated.flight.flying {
            return;
        }
        if !self.is_connected(net) {
            return;
        }
        if self.cloud_clock.check_advance(basic.time, CLOUD_INTERVAL) {
            self.sent.push((Which::Cloud, send_fix(self.cloud_client.key, basic)));
        }
        if self.last_climb_time > basic.time {
            self.last_climb_time = TimeStamp::undefined();
        }
        const MIN_CLIMB_DURATION: f64 = 30.0;
        const MIN_HEIGHT_GAIN: f64 = 100.0;
        if !calculated.circling_info.circling
            && calculated.circling_info.climb_start_time.is_defined()
            && calculated.circling_info.climb_start_time > self.last_climb_time
            && calculated.circling_info.cruise_start_time > calculated.circling_info.climb_start_time + MIN_CLIMB_DURATION
            && calculated.circling_info.cruise_start_altitude > calculated.circling_info.climb_start_altitude + MIN_HEIGHT_GAIN
            && calculated.circling_info.cruise_start_altitude_te > calculated.circling_info.climb_start_altitude_te + MIN_HEIGHT_GAIN
        {
            self.last_climb_time = calculated.circling_info.cruise_start_time;
            let duration = calculated.circling_info.cruise_start_time - calculated.circling_info.climb_start_time;
            let height_gain = calculated.circling_info.cruise_start_altitude - calculated.circling_info.climb_start_altitude;
            let lift = height_gain / duration;
            let ms = (basic.time.to_duration() * 1000.0) as u32;
            let p = send_thermal(
                self.cloud_client.key,
                ms.to_be(),
                calculated.circling_info.climb_start_location,
                math_core::util::iround(calculated.circling_info.climb_start_altitude),
                calculated.circling_info.cruise_start_location,
                math_core::util::iround(calculated.circling_info.cruise_start_altitude),
                lift,
            );
            self.sent.push((Which::Cloud, p));
        }
    }

    pub fn tick(&mut self, basic: &MoreData, calculated: &DerivedInfo, net: NetState) {
        if basic.location_available.is_valid() && !basic.gps.real {
            return;
        }
        if self.client.connected {
            self.send_fixes(basic, net);
            if self.traffic_enabled && self.traffic_clock.check_advance(basic.clock, 60.0) {
                self.sent.push((
                    Which::Main,
                    send_traffic_request(self.client.key, true, true, self.near_traffic_enabled),
                ));
            }
        }
        if self.cloud_client.connected {
            self.send_cloud_fix(basic, calculated, net);
            if self.thermal_enabled && self.thermal_clock.check_advance(basic.clock, 60.0) {
                self.sent.push((Which::Cloud, send_thermal_request(self.cloud_client.key)));
            }
        }
    }

    pub fn set_settings(&mut self, settings: &SkyLinesSettings) {
        self.thermal_enabled = settings.cloud.show_thermals;
        if settings.cloud.enabled == TriState::True && settings.cloud.key != 0 {
            self.cloud_client.key = settings.cloud.key;
            if !self.cloud_client.is_defined() {
                self.cloud_client.open();
            }
        } else {
            self.cloud_client.close();
        }
        if !settings.enabled || settings.key == 0 {
            self.queue = None;
            self.client.close();
            return;
        }
        self.client.key = settings.key;
        self.interval = settings.interval as f64;
        if !self.client.is_defined() {
            self.client.open();
        }
        self.traffic_enabled = settings.traffic_enabled;
        self.near_traffic_enabled = settings.near_traffic_enabled;
        self.roaming = settings.roaming;
    }
}

// ---------------------------------------------------------------- LiveTrack24

/// Netzzugriff der LiveTrack24-Glue: liefert den Antworttext zur angefragten URL.
pub trait Lt24Net {
    fn request(&mut self, url: &[u8]) -> Vec<u8>;
    fn rand(&mut self) -> i32;
}

#[derive(Clone, Copy, Debug, Default)]
struct Lt24State {
    session_id: u32,
    packet_id: u32,
}

impl Lt24State {
    fn reset_session(&mut self) {
        self.session_id = 0;
    }
    fn has_session(&self) -> bool {
        self.session_id != 0
    }
}

pub struct Lt24Glue {
    /// PeriodClock: letzte Aktualisierung in ns (0 = nie).
    clock_last_ns: i64,
    settings: Lt24Settings,
    state: Lt24State,
    client: lt::Client,
    /// Unix-Sekunden der letzten gesendeten Zeit (0 = nie).
    last_timestamp: i64,
    date_time: BrokenDateTime,
    location: GeoPoint,
    altitude: u32,
    ground_speed: u32,
    track: Angle,
    flying: bool,
    last_flying: bool,
    /// Co::InjectTask läuft noch (nur von außen setzbar; Cancel in set_settings löscht es).
    pub task_running: bool,
}

fn map_vehicle_type(vt: u8) -> u32 {
    const MAP: [u32; 6] = [
        vehicle_type::GLIDER,
        vehicle_type::PARAGLIDER,
        vehicle_type::POWERED_AIRCRAFT,
        vehicle_type::HOT_AIR_BALLOON,
        vehicle_type::FLEX_WING_FAI1,
        vehicle_type::RIGID_WING_FAI5,
    ];
    let mut vti = vt as usize;
    if vti >= MAP.len() {
        vti = 0;
    }
    MAP[vti]
}

#[allow(clippy::new_without_default)] // kein Default im Original
impl Lt24Glue {
    pub fn new() -> Self {
        let settings = Lt24Settings::set_defaults();
        let mut client = lt::Client::new();
        client.set_server(&settings.server);
        Self {
            clock_last_ns: 0,
            settings,
            state: Lt24State::default(),
            client,
            last_timestamp: 0,
            date_time: BrokenDateTime::invalid(),
            location: GeoPoint::invalid(),
            altitude: 0,
            ground_speed: 0,
            track: Angle::zero(),
            flying: false,
            last_flying: false,
            task_running: false,
        }
    }

    pub fn set_settings(&mut self, s: &Lt24Settings) {
        // StaticString<64> im Original: Zuweisung kuerzt bytegenau auf 63 (CopyString, util/StringUtil.cpp:14), c_str endet am ersten NUL
        let mut n = s.clone();
        for f in [&mut n.server, &mut n.username, &mut n.password, &mut n.vehicle_name] {
            f.truncate(63);
            if let Some(i) = f.iter().position(|&b| b == 0) {
                f.truncate(i);
            }
        }
        let s = &n;
        if s.server != self.settings.server
            || s.username != self.settings.username
            || s.password != self.settings.password
        {
            self.task_running = false;
            self.settings = s.clone();
            self.state.reset_session();
            self.client.set_server(&s.server);
        } else {
            self.settings = s.clone();
        }
    }

    /// OnTimer + (synchron ausgeführtes) Tick. `now_ns`: steady_clock,
    /// `today`: BrokenDate::TodayUTC().
    /// Rückgabe: Fehlertext der Tick-Ausnahme (OnCompletion loggt ihn nur).
    pub fn on_timer(
        &mut self,
        basic: &MoreData,
        calculated: &DerivedInfo,
        now_ns: i64,
        today: BrokenDate,
        net: &mut dyn Lt24Net,
    ) -> Result<(), Vec<u8>> {
        if !self.settings.enabled {
            return Ok(());
        }
        if !basic.time_available.is_valid() || !basic.gps.real || !basic.location_available.is_valid() {
            return Ok(());
        }
        // PeriodClock::CheckUpdate
        let due = now_ns >= self.clock_last_ns + (self.settings.interval as i64) * 1_000_000_000;
        if due {
            self.clock_last_ns = now_ns;
        }
        if !due {
            return Ok(());
        }
        if self.task_running {
            return Ok(());
        }
        self.date_time = basic.date_time_utc;
        if !self.date_time.is_date_plausible() {
            self.date_time.date = today;
        }
        self.location = basic.location;
        self.altitude = if basic.nav_altitude_available() && basic.nav_altitude > 0.0 {
            basic.nav_altitude as u32
        } else {
            0
        };
        self.ground_speed = if basic.ground_speed_available.is_valid() {
            to_user_unit(basic.ground_speed, Unit::KilometerPerHour) as u32
        } else {
            0
        };
        self.track = if basic.track_available.is_valid() { basic.track } else { Angle::zero() };
        self.last_flying = self.flying;
        self.flying = calculated.flight.flying;
        self.tick(net)
    }

    fn tick(&mut self, net: &mut dyn Lt24Net) -> Result<(), Vec<u8>> {
        let mut settings = self.settings.clone();
        if !self.flying {
            if self.last_flying && self.state.has_session() {
                let url = self.client.end_tracking_url(self.state.session_id, self.state.packet_id);
                lt::Client::parse_send_response(&net.request(&url))?;
                self.state.reset_session();
                self.last_timestamp = 0;
            }
            return Ok(());
        }
        let current_timestamp = self.date_time.to_time_point();
        if self.state.has_session() && current_timestamp + 60 < self.last_timestamp {
            let old_state = self.state;
            self.state.reset_session();
            let url = self.client.end_tracking_url(old_state.session_id, old_state.packet_id);
            lt::Client::parse_send_response(&net.request(&url))?;
        }
        self.last_timestamp = current_timestamp;
        if !self.state.has_session() {
            let mut user_id = 0;
            if !settings.username.is_empty() && !settings.password.is_empty() {
                let url = self.client.login_url(&settings.username, &settings.password);
                user_id = lt::Client::parse_user_id(&net.request(&url)).map_err(|e| e.as_bytes().to_vec())?;
            }
            if user_id == 0 {
                settings.username.clear();
                settings.password.clear();
                self.state.session_id = lt::generate_session_id(net.rand());
            } else {
                self.state.session_id = lt::generate_session_id_with_user(net.rand(), user_id);
            }
            let url = self.client.start_tracking_url(
                self.state.session_id,
                &settings.username,
                &settings.password,
                map_vehicle_type(settings.vehicle_type),
                &settings.vehicle_name,
                b"7.43-k7",
            );
            if let Err(e) = lt::Client::parse_send_response(&net.request(&url)) {
                self.state.reset_session();
                return Err(e);
            }
            self.state.packet_id = 2;
        }
        let packet_id = self.state.packet_id;
        self.state.packet_id = packet_id.wrapping_add(1);
        let url = self.client.send_position_url(
            self.state.session_id,
            packet_id,
            self.location,
            self.altitude,
            self.ground_speed,
            self.track,
            current_timestamp * 1_000_000,
        );
        lt::Client::parse_send_response(&net.request(&url))
    }
}

// ------------------------------------------------------------------ Data / TrackingGlue

#[derive(Clone, Debug, PartialEq)]
pub struct Traffic {
    pub time_of_day_ms: u32,
    pub location: GeoPoint,
    pub altitude: i32,
    pub bearing: Angle,
    pub vario: f64,
    pub netto: Option<f64>,
    pub turn: f64,
    pub ts: i64,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Wave {
    pub time_of_day_ms: u32,
    pub a: GeoPoint,
    pub b: GeoPoint,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Thermal {
    pub bottom_location: AGeoPoint,
    pub top_location: AGeoPoint,
    pub lift: f64,
}

/// SkyLinesTracking::Data
#[derive(Default)]
pub struct Data {
    pub traffic: BTreeMap<u32, Traffic>,
    pub user_names: BTreeMap<u32, Vec<u8>>,
    pub waves: VecDeque<Wave>,
    pub thermals: VecDeque<Thermal>,
}

impl Data {
    pub fn is_user_known(&self, id: u32) -> bool {
        self.user_names.contains_key(&id)
    }
}

pub struct TrackingGlue {
    pub skylines: SkyLinesGlue,
    pub skylines_data: Data,
    pub livetrack24: Lt24Glue,
    /// LogError-Meldungen (Text der Ausnahme) in Reihenfolge.
    pub log: Vec<Vec<u8>>,
}

#[allow(clippy::new_without_default)] // kein Default im Original
impl TrackingGlue {
    pub fn new() -> Self {
        Self { skylines: SkyLinesGlue::new(), skylines_data: Data::default(), livetrack24: Lt24Glue::new(), log: Vec::new() }
    }

    pub fn set_settings(&mut self, s: &TrackingSettings) {
        self.skylines.set_settings(&s.skylines);
        self.livetrack24.set_settings(&s.livetrack24);
    }

    pub fn on_timer(
        &mut self,
        basic: &MoreData,
        calculated: &DerivedInfo,
        net_state: NetState,
        now_ns: i64,
        today: BrokenDate,
        net: &mut dyn Lt24Net,
    ) {
        self.skylines.tick(basic, calculated, net_state);
        if let Err(e) = self.livetrack24.on_timer(basic, calculated, now_ns, today, net) {
            self.log.push(e);
        }
    }

    /// Client::OnResolverSuccess mit leerer Adressliste: Handler meldet "No address".
    pub fn resolver_empty(&mut self, which: Which) {
        self.skylines.resolver_empty(which);
        self.log.push(b"No address".to_vec());
    }

    /// Datagramm für einen SkyLines-Client (Client::OnDatagramReceived, danach Handler).
    pub fn on_datagram(&mut self, data: &[u8]) {
        for e in on_datagram_received(data) {
            self.on_event(&e);
        }
    }

    /// Handler-Aufrufe des SkyLines-Clients.
    pub fn on_event(&mut self, e: &ClientEvent) {
        match e {
            ClientEvent::Traffic { pilot_id, time_of_day_ms, location, altitude } => {
                self.skylines_data.traffic.insert(
                    *pilot_id,
                    Traffic {
                        time_of_day_ms: *time_of_day_ms,
                        location: *location,
                        altitude: *altitude,
                        bearing: Angle::zero(),
                        vario: 0.0,
                        netto: None,
                        turn: 0.0,
                        ts: 0,
                    },
                );
                if !self.skylines_data.is_user_known(*pilot_id) {
                    self.skylines.request_user_name(*pilot_id);
                }
            }
            ClientEvent::UserName { user_id, name } => {
                self.skylines_data.user_names.insert(*user_id, name.clone());
            }
            ClientEvent::Wave { time_of_day_ms, a, b } => {
                let n = self.skylines_data.waves.len();
                if n >= 64 {
                    for _ in 0..(n - 63) {
                        self.skylines_data.waves.pop_front();
                    }
                }
                self.skylines_data.waves.push_back(Wave { time_of_day_ms: *time_of_day_ms, a: *a, b: *b });
            }
            ClientEvent::Thermal { bottom, top, lift, .. } => {
                let n = self.skylines_data.thermals.len();
                if n >= 64 {
                    for _ in 0..(n - 63) {
                        self.skylines_data.thermals.pop_front();
                    }
                }
                self.skylines_data.thermals.push_back(Thermal {
                    bottom_location: *bottom,
                    top_location: *top,
                    lift: *lift,
                });
            }
            ClientEvent::Ack(_) => {}
        }
    }
}
