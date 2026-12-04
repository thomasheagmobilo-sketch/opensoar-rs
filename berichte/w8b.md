# Bericht w8b: Volkslogger + IMI + port.rs (Crate device_drivers)
Datum 2026-12-01, Modell Sonnet 5.5, keine eigenen Agenten, nicht committet.

## 1. Übersetzte Dateien (wc -l, device_drivers/src)
crc16.rs 35 | imi_checksum.rs 21 | imi_communication.rs 204 | imi_conversion.rs 145 | imi_device.rs 100 | imi_igc.rs 519 | imi_message_parser.rs 101 | imi_protocol.rs 231 | imi_types.rs 167 | vl_database.rs 55 | vl_dbbconv.rs 151 | vl_declare.rs 128 | vl_device.rs 96 | vl_grecord.rs 65 | vl_logger.rs 157 | vl_protocol.rs 350 | vl_util.rs 47 | vl_vlapi2.rs 344 | vl_vlapihlp.rs 57 | vl_vlconv.rs 864 | port.rs 226 | decl.rs 96 | bin/drv_vlimi.rs 1331 (Treiber)
Prüfstützen: vergleich/drv_vlimi.cpp 787, vergleich/gen_vlimi.py 1151.
IMI: sizeof(IMICOMM_MSG_HEADER_SIZE)=8 und die Bitfelder sind nachgebildet und mit Fällen (imsg, isr, isend, ircv, iconn) geprüft.

## 2. Fallzahlen (N=2000, Zeilen gesamt 164610, je Befehl)
vdbb 11000 | vlconv 7001 | nmea 4000 | ifix 4000 | vldir 2505 | icrc 2300 | grec 2300 | crc 2003 |
je 2000: vwptp vwpt vwdb vwb vsw2 vsw vrst vroute vrf vreset vregdl vrdb vrb vpilot vinfo vhand vflist vdwptp vdwpt vdevlist vdevdl vdevdecl vcwb vcrbb2 vcrbb vcrb vconn vcmd vcf vall vack pwr pwfb pwb pwar prb pfws pfw pfr pff pexp iwp isr isn isig isend ircv ioz inames imsg ilist ihdr iflash idt idl idis idevlist idevenable idevdl idevdecl idecl ictc iconn iang |
je 300: w2s p2a igcf cterm | cpadup 161 | cpad 139 | crctab 1.
Alle Hauptfunktionen liegen bei mindestens 2000 Fällen (Auftrag: 250).

## 3. Ergebnis Mac (signed char)
`./vergleich/vergleich.sh vlimi 2000`: SUMME Abweichungen: 0 (Zeilen 164610). Mit N=250 nach der letzten Treiberänderung ebenfalls 0 (25229 Zeilen).
Andere Module: im Baum w8b sind nur devdrv und vlimi gebaut; `vergleich.sh devdrv 500`: 0. Die übrigen Module haben hier keinen Treiber (pruefe.sh meldet dort "Treiber fehlt"); ihr Stand gehört zu den anderen Aufträgen.

## 4. Ergebnis Poco (unsigned char)
`poco_mit_sperre.sh ... 2000 vlimi`: Zeilen 164610/164610/164610, C-rc=0, ANDROID SUMME Abweichungen: 0 (nach der Korrektur des Prüftreibers, Abschnitt 8). Danach adb: 0 Prozesse unter /data/local/tmp.
Erster Lauf vor der Korrektur: 2895 Abweichungen, alle im Befehl vdbb (Stapelmüll im C++-Prüftreiber, siehe Abschnitt 8); mit N=250 nach der Korrektur 0.

Mac (signed char) ≠ Poco (unsigned char): Zeichen >= 0x80 werden in `char`-Feldern verschieden behandelt. Der Vergleich C++ gegen Rust läuft auf jeder Plattform mit gleicher Zeichenart. Ein Mac-Ergebnis sagt nichts über Poco aus und umgekehrt.

## 5. Gegenversuche (N=250, ROT, zurückgesetzt, cmp identisch)
| Name | Änderung | Abweichungen |
|---|---|---|
| CRC | crc16.rs `(crc << 8)` -> `(crc << 7)` | 7664 |
| grecord | vl_grecord.rs `(b[0]&3)<<4` -> `<<3` | 684 |
| vlconv | vl_vlconv.rs `- 1000` -> `- 1001` (Höhe) | 562 (davon vlconv 436) |
| IMI-Paket | imi_communication.rs Header-Länge `^ 1` | 2870 |
Nach jedem Versuch wurde die Datei zurückkopiert; `cmp` gegen die Sicherung: identisch.

## 6. Abdeckung (abdeckung.sh vlimi 2000 device_drivers, Regionen/Zeilen)
100 % / 100 %: crc16, imi_igc, port, vl_declare, imi_conversion, vl_dbbconv, vl_database, decl, imi_types, vl_grecord, vl_device, vl_util, imi_device, imi_checksum, vl_vlapihlp, imi_communication.
Nicht 100 %:
| Datei | Regionen/Zeilen | offen |
|---|---|---|
| imi_protocol.rs | 98,62 / 98,32 | Z.176, 208, 223 |
| vl_vlapi2.rs | 99,25 / 98,73 | Z.148, 156, 164 |
| vl_protocol.rs | 99,78 / 99,62 | Z.60 |
| imi_message_parser.rs | 94,05 / 94,20 | Z.41, 45, 50, 97 |
| vl_logger.rs | 98,68 / 98,48 | Z.34, 83 |
| vl_vlconv.rs | 94,94 / 95,22 | 29 Zeilen (unten) |
Die 100-%-Vorgabe ist für diese Dateien NICHT erreicht. Die Begründungen unten sind je Zeile aus dem Quelltext abgeleitet. Als bewiesen gelten nur die mit "Beweis" markierten; bei den übrigen steht "nicht bewiesen" und sie bleiben eine offene Aufgabe.

### vl_vlconv.rs
IGCFILE_VERSION ist im Original konstant 424 (Beweis: `const`, nirgends zugewiesen), daher sind alle Versionszweige unerreichbar: Z.112-115 (`version < 413`), Z.242-253 (`version < 413 || >= 416`), Z.184/187/190 (`fdt` wird bei `version >= 422` auf 0 gesetzt, also nie > 31/12/99), Z.502 (`< 413`), Z.560 (`420..422`), Z.656 (`413..420`), Z.677 (`413..416`).
Z.156 (`print` ohne Deklaration): Beweis, `print` wird nur nach `hasdeclaration = true` (Z.579) aufgerufen.
Z.596-597 (`bfv > MAX_BFV` im SEP-Zweig): Beweis, `bfv` wird nur in Z.418 gesetzt und dort bei `> MAX_BFV` schon abgebrochen.
Z.714 (`l == 0 && !ende`): Beweis, jede Zuweisung `l = 0` (Z.387, 597, 606, 710) setzt zugleich `ende = true`.
Z.583 und Z.855 (`_ => return false`): nicht bewiesen (Regionsrest nach return bzw. Standardzweig der zweiten Pass-Schleife).
Restliche Konstantenzeilen: nicht einzeln belegt.

### Übrige Dateien (Z. je Datei)
Für imi_protocol Z.176/208, vl_vlapi2 Z.148/156/164, vl_protocol Z.60, imi_message_parser Z.41/45/50/97 und vl_logger Z.34/83: Begründung nicht bewiesen. Für imi_protocol Z.223 (write-Fehler beim Schreiben der IGC-Datei) gilt: erreichbar nur bei vollem Dateisystem; `/dev/full` gibt es nur auf Poco/Linux, nicht auf dem Mac.

## 7. Skysight-Prüfung
`python3 /Volumes/Arbeit/bau/skysight_pruefung.py /Volumes/Arbeit/bau/opensoar_rs_w8b`: 928 Dateien geprüft; Skysight-Treffer: keine.

## 8. Änderungen in dieser Runde
- imi_protocol.rs `flight_download`: Datei wird vorab angelegt (Fehlermeldung "Failed to create ...").
- Treiber (C++ und Rust): Option `bad` (unbeschreibbarer Pfad) für idl/idevdl.
- vl_vlconv.rs: `#[allow(unused_assignments)]` an `convert_gcs` (treue Übersetzung, das Original initialisiert).
- drv_vlimi.cpp: `scrub_stack()` vor `dp` und `ct`. Grund: `DECLARATION::put` und `CopyTo` lassen Bytes der Stapel-Zwischenpuffer (fdfwpt, bwpt) unbelegt; auf dem Poco stand dort Stapelmüll (358 Abweichungen bei N=250, nur vdbb), der Rust-Code setzt Nullen. Das ist ein Fehler des Prüftreibers, nicht der Übersetzung.
- gen_vlimi.py: `imsg` nie leer; weitere Fälle (T-Bursts, abgeschnittene VRB/VRT-Sätze, `bad`).

## 9. NICHT ÜBERSETZT / bekannte Grenzen
- decl.rs: nur Minimaltypen (Teile der Deklarationstypen, die der Treiber braucht).
- WaitConnected/GetState des Ports (Prüfstütze liefert festen Zustand).
- Dateiersatz: Vec/open_ok statt FileOutputStream; POSIX-tmp-Datei/rename des Originals nicht nachgebildet.
- Eingefrorene Uhr (TimeoutClock hat nur `remaining`).
- Eigenheiten übernommen, aber nicht sauber testbar: fehlendes assert in AddFDF; fdf_findfield-sizeof; close_db.
- Undefiniertes Verhalten im Original, nicht erzeugt: CopyFrom auf ungeöffnetem DBB oder mit leeren Tabellen (Bus error in der Referenz), FLDPLT ohne NUL, AddFDFStringUpper leer, nturnpoints > 12, ReadFlight mit groesse > buffersize, Deklaration der Größe 0, Verzeichniszeiten außerhalb 0..86399, ungültiges Verzeichnisdatum (Assertion IsPlausible), vlconv ohne HDR (IGCHEADER.A unbelegt) oder ohne TND (Assertion), uninitialisierte Union-Bytes, Stapelpuffer fdfwpt/bwpt.
- Mac (signed char) ≠ Poco (unsigned char).
