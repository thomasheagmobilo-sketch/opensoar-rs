# Bericht w7a: Crate `nmea` (Mac, 30.11.2026)

Quelle: OpenSoar `src/NMEA/` (Checksum, InputLine, Validity, GPSState, Attitude, Info, FLARM-Daten) und `src/Device/Parser.cpp/.hpp`,
dazu `Device/Driver/FLARM/StaticParser.cpp`, `io/CSVLine`. Nichts committet, nur im Arbeitsbaum `opensoar_rs_w7a`.

## Ergebnis
- `./vergleich/vergleich.sh nmea 2000` -> SUMME Abweichungen: 0 (auch 8000 Zeilen: 0). 2000 Zeilen = rund 10 200 Sätze, davon 8455 angenommen (R1), 1744 abgelehnt (R0), je Satz alle NMEAInfo-Felder + Validity (Hex-Bits) + FLARM-Liste, danach Expire-Dumps (+7/40/400/4000 s) und optional Complement mit zweiter Satzliste.
- `pruefe.sh` (Kopie mit Pfad w7a): Bau ok, 0 Stummel, Unit-Tests 7/0, alle Vergleiche 0 außer basis_core 408 (bekannt: timegm vor 1901, nur Mac) und math2 1 (nicht aus nmea). Android (Poco per adb): basis_core/engine/geo/math/math2 je 0; nmea ist in `pruefe_android.sh` nicht enthalten -> auf Android NICHT geprüft.

## Pflicht-Gegenversuch (2 absichtliche Fehler)
| Fehler | Abweichungen bei `vergleich.sh nmea 2000` |
|---|---|
| Breite "S" nicht gespiegelt (`flip()` doppelt) | 150 (RMC 51, WRAP 41, GLL 24, MIX 18, NMEACOMP 8, BADCS 5, GGA 2, GSA 1) |
| Prüfsummenregel `v >= 0x100` -> `0x1000` | 53 (u. a. GGA 8, BADCS 13, RMC 7) |
Beide zurückgesetzt, neu gebaut: wieder 0.

## Mac-/Android-Unterschiede
- Prüfsumme: Mac-Referenz nimmt den Apple-Zweig (Abbruch am ERSTEN `*`), Rust übersetzt den Android-Zweig (alles vor dem LETZTEN `*`). Der Generator erzeugt je Satz höchstens ein `*`, damit beide gleich sind. Fälle mit mehreren `*` sind NICHT verglichen.
- UB nicht nachgebildet: RoughSpeed `(uint16)(x*512)` und RoughAngle-int16 bei Werten außerhalb des Bereichs (arm64 wrappt, Rust `as` sättigt). PFLAA wird daher nur mit sicheren Wertebereichen und ohne Zeichenmutation erzeugt; Zufallsmüll enthält keine Buchstaben (kein nan/inf/Hex-Float-Überraschung).
- `unsigned(inf/NaN)` in ReadTime: auf arm64 in C++ und Rust gleich sättigend, nicht vermieden.
- Zahlenparser (`c_parse.rs`) bilden strtod (inkl. Hex-Float, Leerzeichen, `+`, Exponent, Teilzahlen), strtol, strtoul nach.

## NICHT ÜBERSETZT
- ExternalSettings (`settings`), Acceleration, Temperatur/Feuchte, SwitchState, DeviceInfo (`device`/`secondary_device`), EngineState (`engine`), `glink_data`.
- `UpdateClock` / `ExpireWallClock` (nicht deterministisch, nicht getestet); `GetDateTimeAt`.
- `Message::AddMessage` (UI; in C++ Stummel `ref/mac_stubs.cpp`).
- Alles Abgeleitete: Derived/Aircraft/MoreData/ThermalLocator/ClimbInfo/ClimbHistory/FlyingState/CirclingInfo/VarioInfo/LiftDatabase.
- Nicht aus den NMEA-Sätzen der Aufgabe: andere Gerätetreiber (nur NMEAParser + FLARM-Sätze).
- Bekannter Fehler aus w6a (nicht hier behoben): `RadioFrequency::clear()` ist in Rust ein No-op; im Vergleich nicht erreichbar.

## Dateien
`nmea/src/*.rs` (2600 Zeilen inkl. `bin/drv_nmea.rs` 279), `vergleich/drv_nmea.cpp` 182, `vergleich/gen_nmea.py` 347. Geändert: `Cargo.toml`, `ref/engine_task_srcs.txt`, `ref/mac_stubs.cpp`.
Treiber-Format: je Zeile `<kat> <liste1> [<liste2>|-]`, Sätze als "x"+Hex; C++-NMEAInfo wird memset-null + `Reset()` initialisiert (definierter Zustand), Uhr deterministisch.
