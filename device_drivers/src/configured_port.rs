// SPDX-License-Identifier: GPL-2.0-or-later
// Übersetzt aus OpenSoar/XCSoar (Copyright The XCSoar Project)

//! Device/Port/ConfiguredPort.cpp (POSIX-Zweig, ohne Android/Windows/Debug-DumpPort): wählt aus einer `DeviceConfig`
//! den Port aus und meldet die Fehlertexte.  Die eigentlichen Ports und die Dateisystemzugriffe (unlink/symlink der PTY-Strecke)
//! kommen über `PortBackend`, damit die Auswahl ohne Hardware prüfbar ist.  Ein Port wird hier durch seine Beschreibung ersetzt.

/// `DeviceConfig::PortType` (Reihenfolge wie im Original).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PortType {
    Disabled,
    Serial,
    Rfcomm,
    RfcommServer,
    IoioUart,
    DroidsoarV2,
    Nunchuck,
    I2cPressureSensor,
    IoioVoltage,
    Auto,
    Internal,
    TcpClient,
    TcpListener,
    UdpListener,
    Pty,
    BleSensor,
    BleHm10,
    GliderLink,
    UsbSerial,
}

impl PortType {
    /// Zahlenwert wie `uint8_t`-Aufzählung; ungültige Werte → `None` (Original: kein `case`, fällt auf "No port path configured").
    pub fn from_u8(v: u8) -> Option<Self> {
        use PortType::*;
        const ALL: [PortType; 19] = [Disabled, Serial, Rfcomm, RfcommServer, IoioUart, DroidsoarV2, Nunchuck, I2cPressureSensor, IoioVoltage, Auto, Internal, TcpClient, TcpListener, UdpListener, Pty, BleSensor, BleHm10, GliderLink, UsbSerial];
        ALL.get(v as usize).copied()
    }
}

#[derive(Clone, Debug)]
pub struct DeviceConfig {
    pub port_type: Option<PortType>,
    pub baud_rate: u32,
    pub k6bt: bool,
    pub ip_address: String,
    pub tcp_port: u32,
    pub path: String,
}

impl DeviceConfig {
    /// `MaybeBluetooth()` (HAVE_POSIX-Fassung)
    pub fn maybe_bluetooth(&self) -> bool {
        self.port_type == Some(PortType::Rfcomm) || (self.port_type == Some(PortType::Serial) && self.path.contains("/rfcomm"))
    }
}

/// Port-Fabrik und Dateisystem.  Fehler sind der fertige `what()`-Text.
pub trait PortBackend {
    fn tty_open(&mut self, path: &str, baud: u32) -> Result<String, String>;
    /// `TTYPort::OpenPseudo()`: Beschreibung des neuen Ports und Pfad des Slave-Geräts.
    fn tty_pseudo(&mut self) -> (String, String);
    fn udp(&mut self, port: u32) -> Result<String, String>;
    fn tcp(&mut self, port: u32) -> Result<String, String>;
    fn tcp_client(&mut self, host: &str, port: u32) -> Result<String, String>;
    /// `unlink`; Fehler = Text von strerror, `enoent` = errno ENOENT
    fn unlink(&mut self, path: &str) -> Result<(), UnlinkError>;
    fn symlink(&mut self, target: &str, path: &str) -> Result<(), String>;
}

pub struct UnlinkError {
    pub enoent: bool,
    pub text: String,
}

type R = Result<Option<String>, String>;

fn err<T>(m: &str) -> Result<T, String> {
    Err(m.to_string())
}

fn open_port_internal(cfg: &DeviceConfig, be: &mut dyn PortBackend) -> R {
    use PortType::*;
    let mut path: Option<&str> = None;
    match cfg.port_type {
        Some(Disabled) => return err("Port is disabled"),
        Some(Serial) => {
            if cfg.path.is_empty() {
                return err("No port path configured");
            }
            path = Some(&cfg.path);
        }
        Some(BleHm10) | Some(BleSensor) | Some(Rfcomm) | Some(RfcommServer) => return err("Bluetooth not available"),
        Some(IoioUart) => return err("IOIO driver not available"),
        Some(Auto) => return err("No GPS detected"),
        Some(Internal) | Some(DroidsoarV2) | Some(Nunchuck) | Some(I2cPressureSensor) | Some(IoioVoltage) | Some(GliderLink) => {}
        Some(TcpClient) => {
            if cfg.ip_address.is_empty() {
                return err("No IP address configured");
            }
            return be.tcp_client(&cfg.ip_address, cfg.tcp_port).map(Some);
        }
        Some(TcpListener) => return be.tcp(cfg.tcp_port).map(Some),
        Some(UdpListener) => return be.udp(cfg.tcp_port).map(Some),
        Some(Pty) => {
            if cfg.path.is_empty() {
                return err("No pty path configured");
            }
            if let Err(e) = be.unlink(&cfg.path)
                && !e.enoent
            {
                return Err(format!("Failed to delete pty: {}", e.text));
            }
            let (desc, slave) = be.tty_pseudo();
            if let Err(t) = be.symlink(&slave, &cfg.path) {
                return Err(format!("Failed to symlink pty: {}", t));
            }
            return Ok(Some(desc));
        }
        Some(UsbSerial) => return err("Android USB serial not available"),
        None => {}
    }
    let Some(path) = path else { return err("No port path configured") };
    be.tty_open(path, cfg.baud_rate).map(Some)
}

/// `OpenPort()`: `Ok(Some(beschreibung))`; `Err(text)` = geworfener `runtime_error`/`system_error`.
pub fn open_port(cfg: &DeviceConfig, be: &mut dyn PortBackend) -> R {
    let port = open_port_internal(cfg, be)?;
    // WrapPort: K6BtPort, wenn k6bt und Bluetooth-verdächtig (DumpPort nur ohne NDEBUG)
    Ok(port.map(|p| if cfg.k6bt && cfg.maybe_bluetooth() { format!("K6BT({},{})", cfg.baud_rate, p) } else { p }))
}

#[cfg(test)]
mod tests {
    use super::*;

    struct B(bool, bool);
    impl PortBackend for B {
        fn tty_open(&mut self, p: &str, b: u32) -> Result<String, String> {
            Ok(format!("TTY open {} {}", p, b))
        }
        fn tty_pseudo(&mut self) -> (String, String) {
            ("TTY pseudo".into(), "/s".into())
        }
        fn udp(&mut self, p: u32) -> Result<String, String> {
            Ok(format!("UDP:{}", p))
        }
        fn tcp(&mut self, p: u32) -> Result<String, String> {
            Ok(format!("TCPL:{}", p))
        }
        fn tcp_client(&mut self, h: &str, p: u32) -> Result<String, String> {
            Ok(format!("TCPC:{}:{}", h, p))
        }
        fn unlink(&mut self, _: &str) -> Result<(), UnlinkError> {
            if self.0 { Err(UnlinkError { enoent: true, text: "x".into() }) } else { Err(UnlinkError { enoent: false, text: "y".into() }) }
        }
        fn symlink(&mut self, _: &str, _: &str) -> Result<(), String> {
            if self.1 { Ok(()) } else { Err("z".into()) }
        }
    }

    fn cfg(t: u8, path: &str) -> DeviceConfig {
        DeviceConfig { port_type: PortType::from_u8(t), baud_rate: 9, k6bt: true, ip_address: "h".into(), tcp_port: 1, path: path.into() }
    }

    #[test]
    fn auswahl() {
        let mut b = B(true, true);
        let want = [(0, "", "Port is disabled"), (1, "", "No port path configured"), (2, "", "Bluetooth not available"), (3, "", "Bluetooth not available"), (4, "", "IOIO driver not available"), (9, "", "No GPS detected"), (5, "", "No port path configured"), (99, "", "No port path configured"), (14, "", "No pty path configured"), (18, "", "Android USB serial not available")];
        for (t, p, m) in want {
            assert_eq!(open_port(&cfg(t, p), &mut b), Err(m.to_string()));
        }
        assert_eq!(open_port(&cfg(1, "/dev/rfcomm0"), &mut b), Ok(Some("K6BT(9,TTY open /dev/rfcomm0 9)".into())));
        assert_eq!(open_port(&cfg(2, ""), &mut b).unwrap_err(), "Bluetooth not available");
        assert_eq!(open_port(&cfg(11, ""), &mut b), Ok(Some("TCPC:h:1".into())));
        assert_eq!(open_port(&cfg(12, ""), &mut b), Ok(Some("TCPL:1".into())));
        assert_eq!(open_port(&cfg(13, ""), &mut b), Ok(Some("UDP:1".into())));
        assert_eq!(open_port(&cfg(14, "p"), &mut b), Ok(Some("TTY pseudo".into())));
        assert_eq!(open_port(&cfg(14, "p"), &mut B(false, true)), Err("Failed to delete pty: y".into()));
        assert_eq!(open_port(&cfg(14, "p"), &mut B(true, false)), Err("Failed to symlink pty: z".into()));
        let mut c = cfg(11, "");
        c.ip_address.clear();
        assert_eq!(open_port(&c, &mut b), Err("No IP address configured".into()));
        assert!(!cfg(1, "/dev/ttyUSB0").maybe_bluetooth());
    }
}
