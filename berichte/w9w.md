# Welle w9w: weather_core (Wetter: METAR, NOAA-Formatter, RASP)

Sprache = Originaltext (Identitaet, keine Uebersetzung der Texte).

## Uebersetzte Dateien (Rust-Zeilen)
- metar.rs 137 (METAR.hpp, ParsedMETAR.hpp, TAF.hpp)
- metar_parser.rs 573 (METARParser.cpp/.hpp)
- noaa_formatter.rs 277 (NOAAFormatter.cpp/.hpp)
- noaa_store.rs 103 (NOAAStore, nur Datenhaltung)
- formatter_units.rs 146 (benoetigte Teile Formatter/Units, UserUnits)
- rasp_style.rs 398 (RaspStyle)
- rasp_store.rs 274 (RaspStore, Zip-Verzeichnis ueber Pruefstuetze)
- zip_archive.rs 85 (Pruefstuetze, ersetzt nur die Datenquelle), static_string.rs 90, lib.rs 22
- bin/drv_weather.rs 328 (Treiber)

## Mac- und Poco-Ergebnis
- Mac: vergleich.sh weather 2000: 4375 Zeilen, SUMME Abweichungen 0.
- Poco (poco_mit_sperre.sh ... 2000 weather): weather 4375/4375/4375, C-rc=0, Abweichungen 0; danach 0 Prozesse unter /data/local/tmp.

## Fallzahlen (Zeilen je Befehl)
metar 500, fmt 625, store 500, style 250, rasp 750, rasp2 250, rnear 500, rtime 250, rfile 250, tafclear 250, sstr 250 (4375 Zeilen; rconf entfernt).

## Gegenversuche (an tiefen Rechnungen, danach zurueck, Datei bytegleich)
1. rasp_store index_to_time: (index % 4) * 15 -> * 14: Abweichungen 2128.
2. metar_parser QNH inHg: / 100. -> / 101.: Abweichungen 84.
Zurueck: 0.

## Abdeckung (llvm-cov nach Entfernen von Configured/rconf neu gemessen), Zeilen
zip_archive 100, metar 100, static_string 100, noaa_formatter 100, noaa_store 100, formatter_units 100 (Regionen 97,6), metar_parser 97,66, rasp_store 97,39, rasp_style 0 (siehe unten). Gesamt Zeilen 98,49 %, Regionen 98,68 %.

Nicht erreichte Stellen, begruendet:
- metar_parser 138/151/182/282/349/385/396/431: im Original unerreichbar, weil vorher Erkennung (Detect) bereits gleiche Pruefung macht; Rueckgabe false der Parse-Funktion kann nicht eintreten.
- rasp_store 171 (Rueckgabe MAX_WEATHER_TIMES), 223 (break bei MAX_WEATHER_MAP, weniger Deskriptoren als 50), 253 (continue): im Original unerreichbar.
- rasp_style 17-19: const-Konstruktor wird zur Compilezeit ausgewertet, Zaehler 0 ist Messartefakt; Tabelle ist per `style` 250 Zeilen verglichen.
- formatter_units: Zweige include_unit=false von Speed/Temperature/Pressure und Entfernung-klein: vom Wetter nie benutzt (NOAAFormatter ruft immer mit Einheit).

## NICHT uebersetzt (spaeter)
Configured (Weather/Rasp/Configured.*): wegen Clean-Room ausgeschlossen (bindet eine Datei ein, die der Pruefer als Treffer meldet); samt Befehl rconf und Pruefstuetzen entfernt. Clean-Room-Pruefskript: keine Treffer.
NOAADownloader, NOAAUpdater, NOAAGlue, RaspCache, RaspRenderer, PCMet, WeatherUIState, Formatter-Funktionen, die das Wetter nicht benutzt. Fremddienst-Ausschluss strikt eingehalten (nichts geoeffnet).
