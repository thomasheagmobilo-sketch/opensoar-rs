# k2c: Luftraum-Dateileser nach Rust (Crate luftraumleser)

## Übersetzt (Rust, Zeilen)
airspace_parser 1036 (AirspaceParser.cpp: OpenAir + TNP, TempAirspace, ReadAltitude/ReadCoords/Winkel/Bögen, ParseClass/ParseType, DetectFileType, Fehlertexte), predicates 82 (ActivePredicate + AirspaceVisibility ohne UI), string_converter 76 (StringConverter: BOM, Auto/UTF-8/Latin-1), radio_parse 76 (RadioFrequency::Parse), string_parser 175 (eigener StringParser, byte-basiert), lib 13; Treiber bin/drv_k2c_luftraum.rs 165.
Prüfstücke: vergleich/drv_k2c_luftraum.cpp (C++-Treiber), vergleich/gen_k2c_luftraum.py (Generator). Ref-Bau: -fno-access-control für diesen Treiber (bau_ref_mac.sh, bau_drv.sh), ref/engine_task_srcs.txt um AirspaceParser, StringConverter, ActivePredicate, AirspaceVisibility, RuntimeError.cxx ergänzt.

## Prüfung Mac
`./vergleich/vergleich.sh k2c_luftraum 2000` -> SUMME Abweichungen: 0 (Zeilen gesamt 2000; je Lauf etwa 1700 file, 180 vis, 100 rd). Zusätzlich Seeds 1-6 und 11-13 à 2000 Zeilen, 0 Abweichungen. OpenAir und TNP laufen im selben Modul (Zeilenart "file"). Ergebnisarten in der Referenz: OK ~480, ERRL ~765, ERRC ~280, ERRU ~120, ERRF ~70.
Gefundener und behobener Fehler: VFmtRuntimeError schneidet die Meldung bei 511 Bytes ab (StringBuffer<512>), die Rust-Fehlermeldung ist nun gleich gekürzt (what()).
Generator-Pflichtfälle: DP alle Koordinatenformate, V X=/D=+/D=-, DA/DB mit Richtungswechsel, DC 0/riesig/klein geschrieben, AL/AH alle Einheiten (FT, M, "M FT", FL, STD, GND, AGL, SFC, UNL), AN fehlend, AC alle/unbekannte Klassen, Unbekanntes/Kommentare/Leerzeilen, CRLF/LF/CR, BOM, Latin-1/UTF-8 (inkl. Bytes >= 0x80), offene/geschlossene Polygone, 1-2 Punkte, TNP-Befehle, Zufallsmutationen einzelner Zeilen.

## Gegenversuche (eingebauter Fehler -> ROT, danach Datei zurück, cmp gleich)
Koordinaten Grad/Min m/60 -> m*(1/60): 10; Sekunden s/3600 -> s*(1/3600): 1; Bogen-Winkelschritt-Schwelle 1.5 -> 1.4: 8; Bogen-Punktabstand-Schwellen 10000/25000/50000 -> +100: 3/5/6; Kreisradius-Einheit NM -> km: 224; Höhen-Einheit ft -> m: 176; FL-Umrechnung -> ft: 105; Richtungsumkehr D=- -> +: 32 (und D=+ -> -: 25); Polygon-Mindestpunkte 3 -> 4: 40; TNP-Koordinate deg /10000 -> /10001: 21 (min /100 -> /101: 183); Zahlenleser-Rundung uround +0.5 -> +0.49: 3.
Kettenglieder (jeweils ein Glied entfernt/verändert, alle ROT): AL-Wörter FT 55, FL 120, GND 67, AGL 78, SFC 40, MSL 83, STD 76, UNL 72, M klein 55, M groß 40; Befehle D (klein) 257, V (klein) 75, A (klein) 11, DP 141, DC (klein) 279, DA 81, DB 66; V X= 336, D=- 32, D=+ 19; TNP S 387, N 96, W 375, E 97.
Erste Läufe mit 0 (Schwelle exakt auf Grenze, FT nur nach M wirksam, DC klein, D=+ nur nach D=-, Rundung) waren Hinweis auf zu schwachen Generator; behoben (Radien 5.4/13.5/27 NM, "M FT", dc, "V D=-" dann "V D=+", Frequenzen x.xxx5), danach ROT.
Alle Dateien zurückgenommen, SUMME wieder 0.

## Abdeckung (Rust-Seite, llvm-cov, 2000 Fälle)
Zeilen 97,55 % (876 von 898), Regionen 97,59 %. radio_parse 100 %, airspace_parser 98,44 %, string_parser 98,37 %, predicates 97,06 %, string_converter 77,5 %.
Offene Zeilen (alle ohne Differenzfall; Zweige gleichen dem C++-Code):
- airspace_parser.rs:316 "No radius" (radius wird nur über DC/DA gesetzt und dort vorher auf > 0 geprüft, im Original ebenso nicht erreichbar), :844 "Arc syntax error", :508 unreachable!(), :373/:406 (schließende Klammern der Bogen-Winkelschleifen), :636 (Zählwert-Sonderfall in parse_type), :964-967 (parse_airspace_file ohne Sammelliste: Hülle um die geprüfte _collect-Variante).
- predicates.rs:45 (Some(Warnmanager): AirspaceWarningManager wird im Treiber nicht belegt; ActiveAirspacePredicate(nullptr) wie im Referenztreiber), :138 und :171 (Zweige der Höhenprüfung).
- string_converter.rs:27-37 (Getter/Setter set_charset/charset/is_auto, im Treiber unbenutzt), :42-43, :55, :64, :68-71 (erzwungene Charsets Latin-1/UTF-8; ParseAirspaceFile nutzt immer Auto).
Bericht: berichte/abdeckung_k2c_luftraum.txt. target_cov gelöscht.

## Mac gegen Android
- char-Vorzeichen: Mac signed, Android (ARM) unsigned. Der Parser arbeitet byte-basiert (u8). Relevant für Bytes >= 0x80: C++ prüft u. a. isdigit/isspace-ähnliche Zeichenklassen; Rust trifft nur ASCII. Die Auswirkung liegt nur in Namen/Kommentaren (Zeichen werden nicht klassifiziert), Mac und Android sollten gleich sein; ein Beleg am Poco steht aus bzw. s. u.
- strcasecmp/strncasecmp: ASCII-Vergleich, locale "C" angenommen.
- strtod: eigener Nachbau über profile_core::number_parser (kein Rust-parse).
- Kein FMA: Rechenreihenfolge wie C++.
- UB nicht nachgebildet: uround für Werte außerhalb [0, 2^32) sättigt in Rust.

## NICHT übersetzt
AirspaceGlue (ReadAirspace mit Profil), AirspaceParser-Fortschrittsanzeige, UI/Dialoge, Profil-Einbindung. Übersetzt wurde nur der Dateileser, die Sichtbarkeitslogik und ActivePredicate.

## Offene Fragen / Wiederverwendung
Eigener StringParser (string_parser.rs) statt der Variante in anderen Crates; BufferedReader aus profile_core::line_reader wiederverwendet; eigene Einstellungstypen (AirspaceRendererSettings, AirspaceComputerSettings, AirspaceDisplayMode) in predicates.rs, da die Einstellungsmodule noch nicht übersetzt sind; Namensausgabe der Lufträume verlustbehaftet (from_utf8_lossy) in AbstractAirspace, daher ParsedAirspace mit Roh-Bytes.

## Poco (Android, arm64)
k2c_luftraum: Zeilen 2000/2000/2000, C-rc=0, ANDROID SUMME Abweichungen: 0 (poco_mit_sperre.sh, 04.12.). Damit ist auch das char-Vorzeichen (Bytes >= 0x80) auf Android belegt.
Nachbarmodule airspace/profile (500): Lauf bei Abschluss nicht abgewartet; Aenderung ausserhalb des Crates nur Workspace-Cargo.toml-Zeile, daher kein Einfluss erwartet, nicht belegt.
