# Bericht w8c (Zwischenstand 2026-12-01)
- FLARM: flarm_binary.rs, flarm.rs angelegt (cargo check grün). flarm_logger.rs, Harness (drv_devdrv2), Generator, Läufe: offen.
- Alle anderen Treiber: NICHT ÜBERSETZT (bisher).

## Zwischenstand 01.12. 07:30 (FLARM)
- Harness drv_devdrv2 (C++ und Rust) + gen_devdrv2.py laufen: Mac `./vergleich.sh devdrv2 2000` = 50754 Fälle, SUMME Abweichungen 0 (Lauf 3:47 min).
- Gefundene Mac/Android-Eigenheit: NMEAChecksum(const char*) bricht auf macOS am '*' ab (Checksum.hpp, Apple-Zweig), Android nicht. Generator sendet daher kein '*' in set/cfgset/decl-Werten. Rust folgt Android (ganze Zeile).
- Offen: Abdeckung 100 %, Gegenversuche, Poco, registry-Eintrag.

## Stand 01.12. (FLARM Mac fertig, Poco läuft)
- Virtuelle Uhr (ref/vt/time/TimeoutClock.hpp für alle */Device/*-Quellen, Rust `advance_clock`/`reset_clock`), Skript-Segment `A<ms>`, ws `n:m:k:j` (n Byte/Write, m ms Uhrvorschub je Write, k-ter Write bzw. j-ter Read wirft runtime_error), Download-Modus `dir` (Umbenennen scheitert), Op `rsleep`.
- Mac: SUMME Abweichungen 0 bei 52259 Fällen (N=2000, Endstand 01.12.). Poco F5 (maßgeblich, poco_mit_sperre.sh): devdrv2 52259/52259/52259, ANDROID SUMME Abweichungen 0; adb danach 0 Prozesse unter /data/local/tmp.
- Korrektur 01.12. (Koordinator, 1:1-Regel): wiederhergestellt mit Original-Signatur: Port::get_state_ready (bool), Port::full_flush (Port.cpp:111-130), Declaration::get_name, enable_nmea/text_mode (bool). Je ein eigener Differenzbefehl: getstate, fflush, getname, enable, textmode (je >= 250 Fälle).
- Abdeckung (llvm-cov, Regionen UND Zeilen): port_w8c, crc16_w8c, flarm_logger, decl_w8c, flarm_binary je 100 %. flarm.rs 99,73 % Regionen / 99,46 % Zeilen: genau 2 unerreichbare Zeilen, `return Ok(false)` in text_mode (flarm.rs:303) und declare (flarm.rs:338). Beweis: Mode.cpp:15, :28, :35, :38 liefern in jedem Zweig `return true`; `return false` (Mode.cpp:43) steht hinter gcc_unreachable (Mode.cpp:42) nach erschöpfendem switch. Im Original ebenso nie erreichbar (TextProtocol.cpp:51, Declare.cpp:14).
- NUL-Schutz gegen undefiniertes Verhalten bleibt (vermerkt): read_flight_info hängt NUL an record_info an (Original liest über das Feldende hinaus = UB, nicht nachgebildet); Harness kürzt C-Zeichenketten mit cz() wie c_str().
- CRC16-Vektor "123456789" -> 0x31C3 belegt.
- Gegenversuche (N=500, jeweils Datei danach zurück, cmp gleich): CRC-Polynom 0x1021->0x1023: 4562 Abweichungen; ESCAPE_START 0x31->0x32: 1669; printf %05.0f Gleichstand gerade/ungerade: 135; Rahmenlänge -8 -> -7: 2093; static_string N-1 -> N: 109; Sequenz wrapping->saturating: 461. Alle rot. Nach der Korrektur zusätzlich: full_flush `read == 0` -> `== 1` (N=500): 120 Abweichungen, Datei danach zurück, cmp gleich. clean-room: skysight_pruefung.py -> keine (906 Dateien).

## Abschluss FLARM (01.12., Endstand)
- Übersetzt (wc -l): flarm.rs 508, flarm_binary.rs 266, flarm_logger.rs 306, port_w8c.rs 247 (inkl. NullPort), crc16_w8c.rs 34, decl_w8c.rs 124, bin/drv_devdrv2.rs (Harness).
- Eigene Differenzbefehle je Original-Funktion: getstate, fflush, getname, enable, textmode, nullport (je >= 250 Fälle, nullport 2 Fälle, jeder Aufruf deterministisch).
- Registry: "flarm" in registry.rs (FlarmDevice mit NullPort, wie CreateOnPort); devdrv-Spezifikation $PFLAC; devdrv 56000 Fälle Mac 0.
- Regression: pruefe.sh Mac: alle Module 0, ausgenommen basis_core 408 (vorbestehend, Apple-libm, dokumentiert in m17.md/w4b3.md; Poco 0) und einmalig engine_task 10 beim pruefe.sh-Lauf (Wiederholung einzeln: 0; vermutlich Binär-Austausch durch parallelen Poco-Bau, nicht geklärt). Unit-Tests 9/0.
- Abdeckung Endstand: port_w8c 294/294 Regionen, 176/176 Zeilen; crc16_w8c, decl_w8c, flarm_binary, flarm_logger 100 %; flarm.rs 99,73 % Regionen, 99,46 % Zeilen (nur flarm.rs:303 und :338, bewiesen unerreichbar, siehe oben). target_cov gelöscht.
- skysight_pruefung.py: keine (906 Dateien).

## NICHT ÜBERSETZT (Stand 01.12.)
CAI302 (Protocol/Declare/Logger/Manage/Mode/Parser/PocketNav/Settings, ca. 2100 Zeilen mit gepackten Strukturen), KRT2, ATR833, AR62xx, XCOM760, EW (Declare/Logger), Anemoi, CaiLNav, Generic, NmeaOut. Grund: Umfang je Familie bräuchte eigene Welle mit eigenem Harness (gepackte Strukturen, Endianness je Feld, Frequenzkodierung); in dieser Sitzung nicht begonnen, damit FLARM vollständig und belegt abgeschlossen ist. Der Port-Unterbau (port_w8c, TimeoutClock, Skript-Port mit Uhrvorschub und Fehlerinjektion, Harness drv_devdrv2) ist wiederverwendbar.
