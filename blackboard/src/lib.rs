#![forbid(unsafe_code)]
// SPDX-License-Identifier: GPL-2.0-or-later
// Übersetzt aus OpenSoar/XCSoar (Copyright The XCSoar Project)

//! Blackboard/{DeviceBlackboard,LiveBlackboard,InterfaceBlackboard,ProxyBlackboardListener,
//! RateLimitedBlackboardListener,ScopeCalculatedListener,ScopeGPSListener}.cpp samt BlackboardListener.
//!
//! Abweichungen von der Form des Originals (Verhalten gleich, Differenztest k27):
//! - Uhr als Parameter statt `steady_clock::now()` (virtuelle Uhr, `now`/`Clock`).
//! - Mutex und `TriggerMergeThread()` entfallen: `schedule_merge` zählt nur (Aufzeichnung statt Thread).
//! - Der Schalter `is_simulator()` ist ein Feld des `DeviceBlackboard`.
//! - Listener sind `Rc<RefCell<dyn BlackboardListener>>` (Zeiger-Identität statt Adresse).

pub mod blackboard_listener;
pub mod device_blackboard;
pub mod interface_blackboard;
pub mod live_blackboard;
pub mod proxy_blackboard_listener;
pub mod rate_limited_blackboard_listener;
pub mod scope_calculated_listener;
pub mod scope_gps_listener;
pub mod simulator;
pub mod ui_settings;
