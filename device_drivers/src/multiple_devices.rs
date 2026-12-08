// SPDX-License-Identifier: GPL-2.0-or-later
// Übersetzt aus OpenSoar/XCSoar (Copyright The XCSoar Project)
// Device/MultipleDevices.cpp/.hpp: nur die Verteillogik über NUMDEV Geräte-Beschreiber und die Port-Listener-Liste.
// Der Mutex der Listener-Liste entfällt (ein Faden, kein Verhalten); echte Ports/Threads sind nicht Teil dieses Moduls.
use crate::port::Env;
use basis_core::atmosphere::pressure::AtmosphericPressure;
use engine_airspace::radio_frequency::RadioFrequency;
use nmea::ext::TransponderCode;

/// Features.hpp: NUMDEV.
pub const NUMDEV: usize = 6;

/// PortListener (Device/Port/Listener.hpp).
pub trait PortListener {
    fn port_state_changed(&mut self);
    fn port_error(&mut self, _msg: &str) {}
}

/// Die von MultipleDevices an jedem DeviceDescriptor aufgerufenen Methoden.
pub trait DeviceDescriptor {
    type Basic;
    type Derived;
    fn set_dispatcher(&mut self, exclude: usize);
    fn on_sys_ticker(&mut self);
    fn open(&mut self, env: &mut dyn Env);
    fn close(&mut self);
    fn auto_reopen(&mut self, env: &mut dyn Env);
    fn is_vega(&self) -> bool;
    fn write_nmea(&mut self, text: &str, env: &mut dyn Env);
    fn put_mac_cready(&mut self, mac_cready: f64, env: &mut dyn Env);
    fn put_bugs(&mut self, bugs: f64, env: &mut dyn Env);
    fn put_ballast(&mut self, fraction: f64, overload: f64, env: &mut dyn Env);
    fn put_volume(&mut self, volume: u32, env: &mut dyn Env);
    fn put_pilot_event(&mut self, env: &mut dyn Env);
    fn put_active_frequency(&mut self, frequency: RadioFrequency, name: &[u8], env: &mut dyn Env);
    fn put_standby_frequency(&mut self, frequency: RadioFrequency, name: &[u8], env: &mut dyn Env);
    fn put_transponder_code(&mut self, code: TransponderCode, env: &mut dyn Env);
    fn put_qnh(&mut self, pres: AtmosphericPressure, env: &mut dyn Env);
    fn on_sensor_update(&mut self, basic: &Self::Basic);
    fn on_calculated_update(&mut self, basic: &Self::Basic, calculated: &Self::Derived);
}

/// MultipleDevices: Container für alle (konfigurierten) Geräte.
pub struct MultipleDevices<D: DeviceDescriptor> {
    devices: Vec<D>,
    /// (Kennung, Listener) in Einfügereihenfolge; die Kennung ersetzt die Zeigeridentität.
    listeners: Vec<(usize, Box<dyn PortListener>)>,
}

impl<D: DeviceDescriptor> MultipleDevices<D> {
    /// Konstruktor: je Index i = 0..NUMDEV ein Beschreiber, danach SetDispatcher(i).
    pub fn new(mut make: impl FnMut(usize) -> D) -> Self {
        let mut devices = Vec::with_capacity(NUMDEV);
        for i in 0..NUMDEV {
            let mut d = make(i);
            d.set_dispatcher(i);
            devices.push(d);
        }
        Self { devices, listeners: Vec::new() }
    }

    pub fn tick(&mut self) {
        for d in &mut self.devices {
            d.on_sys_ticker();
        }
    }

    pub fn open(&mut self, env: &mut dyn Env) {
        for d in &mut self.devices {
            d.open(env);
        }
    }

    pub fn close(&mut self) {
        for d in &mut self.devices {
            d.close();
        }
    }

    pub fn auto_reopen(&mut self, env: &mut dyn Env) {
        for d in &mut self.devices {
            d.auto_reopen(env);
        }
    }

    pub fn has_vega(&self) -> bool {
        self.devices.iter().any(|d| d.is_vega())
    }

    pub fn vega_write_nmea(&mut self, text: &str, env: &mut dyn Env) {
        for d in &mut self.devices {
            if d.is_vega() {
                d.write_nmea(text, env);
            }
        }
    }

    pub fn put_mac_cready(&mut self, mac_cready: f64, env: &mut dyn Env) {
        for d in &mut self.devices {
            d.put_mac_cready(mac_cready, env);
        }
    }

    pub fn put_bugs(&mut self, bugs: f64, env: &mut dyn Env) {
        for d in &mut self.devices {
            d.put_bugs(bugs, env);
        }
    }

    pub fn put_ballast(&mut self, fraction: f64, overload: f64, env: &mut dyn Env) {
        for d in &mut self.devices {
            d.put_ballast(fraction, overload, env);
        }
    }

    pub fn put_volume(&mut self, volume: u32, env: &mut dyn Env) {
        for d in &mut self.devices {
            d.put_volume(volume, env);
        }
    }

    pub fn put_pilot_event(&mut self, env: &mut dyn Env) {
        for d in &mut self.devices {
            d.put_pilot_event(env);
        }
    }

    pub fn put_active_frequency(&mut self, frequency: RadioFrequency, name: &[u8], env: &mut dyn Env) {
        for d in &mut self.devices {
            d.put_active_frequency(frequency, name, env);
        }
    }

    pub fn put_standby_frequency(&mut self, frequency: RadioFrequency, name: &[u8], env: &mut dyn Env) {
        for d in &mut self.devices {
            d.put_standby_frequency(frequency, name, env);
        }
    }

    pub fn put_transponder_code(&mut self, code: TransponderCode, env: &mut dyn Env) {
        for d in &mut self.devices {
            d.put_transponder_code(code, env);
        }
    }

    pub fn put_qnh(&mut self, pres: AtmosphericPressure, env: &mut dyn Env) {
        for d in &mut self.devices {
            d.put_qnh(pres, env);
        }
    }

    pub fn notify_sensor_update(&mut self, basic: &D::Basic) {
        for d in &mut self.devices {
            d.on_sensor_update(basic);
        }
    }

    pub fn notify_calculated_update(&mut self, basic: &D::Basic, calculated: &D::Derived) {
        for d in &mut self.devices {
            d.on_calculated_update(basic, calculated);
        }
    }

    /// AddPortListener: hängt hinten an (die assert gegen Doppeleintrag entfällt im Release wie in der Referenz).
    pub fn add_port_listener(&mut self, id: usize, listener: Box<dyn PortListener>) {
        self.listeners.push((id, listener));
    }

    /// RemovePortListener: std::list::remove entfernt ALLE Einträge mit dieser Kennung.
    pub fn remove_port_listener(&mut self, id: usize) {
        self.listeners.retain(|(i, _)| *i != id);
    }

    /// PortListener::PortStateChanged
    pub fn port_state_changed(&mut self) {
        for (_, l) in &mut self.listeners {
            l.port_state_changed();
        }
    }

    /// PortListener::PortError
    pub fn port_error(&mut self, msg: &str) {
        for (_, l) in &mut self.listeners {
            l.port_error(msg);
        }
    }
}
