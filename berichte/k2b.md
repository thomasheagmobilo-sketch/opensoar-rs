# Bericht Welle k2b: src/Waypoint -> Crate `wegpunkte`

## Übersetzte Module (wc -l, Rust)
buffered_reader 166, bytes 163, compegps 191, csv 102, cupparser 37, cupwriter 129, details 86, factory 44, filter 115, fs 155, lastused 27, lib 25, list 105, ozi 97, reader 107, reader_base 26, seeyou 271, string_converter 127, winpilot 211, zander 159; Treiber bin/drv_k2b_wp.rs 358.
Prüfwerkzeug: vergleich/drv_k2b_wp.cpp 315, vergleich/gen_k2b_wp.py 849.
Enthalten: Reader SeeYou/WinPilot/Zander/FS/Ozi/CompeGPS, Factory, CupParser, CupWriter, DetailsReader, Filter, List(Builder), LastUsed, BufferedCsvReader, StringConverter, BufferedReader, Zahlenleser.

## Prüfbefehle
- `./vergleich/vergleich.sh k2b_wp 2000` -> SUMME Abweichungen: 0 (2000 Zeilen), zuletzt nach den Clippy-Änderungen.
- Poco (POCO_SERIAL=<geraet>, poco_mit_sperre.sh, 2000): `k2b_wp: Zeilen 2000/2000/2000 C-rc=0 Abweichungen 0`, ANDROID SUMME Abweichungen: 0.
- Operationen im Generator: rd (Reader, 6 Origins, 5 Terrain-Stufen), rwlen, ft, cw, cp, lu, dt, fl, sc (StringConverter).
- Abdeckung (abdeckung.sh, vor den letzten Generator-Ergänzungen rwlen/%dFT): Regionen 96,86 %, Zeilen 97,23 % (44 von 1588 offen). Offene Zeilen: zander.rs 27/141/150; winpilot.rs 66/71/107; list.rs 22-24 (reset_vector, im Treiber nie aufgerufen); seeyou.rs 217; buffered_reader.rs 30, 54-56, 118-120, 155-158 (Hilfsfunktionen/Wachstum bei vollem Puffer, Original löst es im Treiber nicht aus); string_converter.rs 42-52 (is_auto/set_charset/get_charset), 89 (TooSmall); bytes.rs 10/51/85/129; fs.rs 34/79; filter.rs 77; reader.rs 45-47, 107; compegps.rs 39/150. Ziel 95 % erreicht, AGENTS.md-Ziel 100 % NICHT: Begründung = Hilfsfunktionen ohne Aufrufer im Treiber und Fehlerzweige, die das Original mit den Treiberdaten nicht erreicht. Nicht neu gemessen nach den letzten Generator-Erweiterungen.

## Gegenversuche (Mutation an der Rust-Quelle, danach Rückbau per cmp/md5)
22 gültige Mutationen: 19 ROT (alle zurück identisch). Beim ersten Lauf waren 16 rot; Nr. 2, 16, 19 wurden erst mit N=2000 nach Generator-Ausbau rot.
- Nr. 13 (Puffer-Blockgröße 16383): bleibt GRÜN. Begründung: Ergebnis hängt nicht von der Blockgröße ab (äquivalente Mutante), kein Generatorfehler.
- Nr. 15 (Seeyou Piste FT) bei N=2000 ROT (19 Abweichungen), Nr. 17 (Seeyou Piste NM) ROT (12), jeweils zurück identisch.
- Nr. 18 (Seeyou Höhe "M", seeyou.rs Zeile 71, `b"M"` -> `b"N"`, gezielt per Zeilennummer): N=200 ROT (9 Abweichungen), zurück identisch (git diff leer).
Bilanz: von 22 ausgeführten Mutationen 21 rot, 1 äquivalent (13).

## Clippy (`cargo clippy -p wegpunkte --all-targets --no-deps -- -D warnings`)
- Vorher: 5 Fehler (cupparser.rs 11 explicit_auto_deref, zander.rs 151 collapsible_if, seeyou.rs 196 absurd_extreme_comparisons, seeyou.rs 236 und 237 collapsible_if).
- Nachher: 0, Exit 0. Änderungen ohne Verhaltensänderung; danach vergleich.sh k2b_wp 2000 erneut SUMME 0.
- Ohne `--no-deps` schlägt der Lauf an Fremd-Crates fehl (rtree_rs, math_core, 8+2 Fehler); nicht Teil dieser Welle.

## NICHT übersetzt / NICHT geprüft
- HomeGlue/SaveGlue/WaypointGlue (UI/Profil), ReadFileFromProfile (OpenConfiguredFile/OpenInMapFile gestubbt), ZipReader/zzip-Pfad von ReadWaypointFile (ZipReader gestubbt, Chunking nicht nachgebildet), FileReader-Pfad-I/O (Temp-Datei im Treiber), ProgressReader.
- UB nicht nachgebildet/getestet: Waypoint-Höhe ohne has_elevation, Runway::SetDirectionDegrees(>=360), fehlendes `]` im Details-Namen.
- FAI-Validator nur mit nullptr getestet; Waypoint-Strings statt Bytes; Locale/strtod; char-Vorzeichen (Mac-Bau mit -funsigned-char).
- Abdeckung nach den letzten Generator-Ergänzungen (rwlen, %dFT) NICHT neu gemessen: /Volumes/Arbeit hat nur ca. 1 GB frei, ein Messlauf bräuchte einen großen target_cov-Ordner.

## Offene Fragen / Hinweise
- skysight_pruefung.py meldet nicht "keine", sondern 4 Treffer in Original-Headern (Profile/Keys.hpp, Weather/Features.hpp, Weather/Settings.hpp, Weather/Skysight/Settings.hpp). Sie liegen im Include-Abschluss der C++-REFERENZ (Waypoint-Quellen binden sie indirekt ein), im Rust-Crate und in den eigenen Dateien kein Treffer (grep -ril skysight wegpunkte/ leer). Der Hauptbaum zeigt dieselben Treffer ohne Profile/Keys.hpp. Laut Memory (04.12.) für die Referenz geduldet; Entscheidung bei Eigentümer/Koordinator, falls Keys.hpp neu zählt.
- /Volumes/Mac-Extern hat 0 freie Inodes, /Volumes/Arbeit fast voll.

## Nachauftrag: GitHub-Android-Vergleich k2b_wp SUMME 131 (Ursache und Behebung)
- Ursache: Der CI-Stand der C++-Referenz (`OPENSOAR_COMMIT` acfb7099 in `.github/workflows/android.yml`) ist älter als die lokale Quelle `/Volumes/XCSoarCS/OpenSoar` (682414863d, auf GitHub nicht vorhanden, `gh api` meldet "No commit found"). Drei Dateien unterscheiden sich im Waypoint-Bereich: `Waypoint/CupWriter.cpp` (neu: `WriteCupString` entfernt `"`, CR, LF in Name/Code/Kommentar; alt: roh), `Waypoint/WaypointReaderSeeYou.cpp` (neu: Richtung mit `params_num > iRWDir`, alt: `> iRWLen`, also bei genau 8 Spalten ohne Richtung), `io/BufferedCsvReader.cpp` (neu: `min(fields_parsed, views.size())`). Rust folgt der lokalen Quelle (Auftrag), daher Mac 0 und CI 131.
- Belege (alle Mac, N=2000, Rust unverändert): alter Generator gegen Referenz bei acfb7099 (ungepatcht gebaut): cw 130 + rd 1 = 131, exakt die CI-Zahl. Beispiel rd: 7-spaltige SeeYou-Zeile mit Richtung, C++ alt ohne Richtung, Rust mit. Erweiterter Generator gegen den alten Stand: cw 126, rd 60 (rot BEVOR irgendetwas korrigiert wird). Mit dem Patch (siehe unten) auf acfb7099 gebaut: 0. Gegen die lokale Quelle: 0.
- Behebung (Rust unverändert, C++ lokale Quelle ist Maßstab): neuer Patch `vergleich/ci/opensoar_k2b_stand.patch` (80 Zeilen, git diff acfb7099..lokal der drei Dateien, ohne Skysight-Bezug; `patch --dry-run` und Anwenden auf acfb7099 sauber), eingehängt in `.github/actions/quellen/action.yml` direkt nach dem design_probe-Patch. Das stellt die CI-Referenz auf den Stand der lokalen Quelle; bis der Stand auf GitHub veröffentlicht ist, ist das der Weg. Alternative (Entscheidung Koordinator): `OPENSOAR_COMMIT` auf einen veröffentlichten Commit mit diesen Fixes setzen und den Patch entfernen. Das ZipArchive-Diff (src/io/ZipArchive.cpp) betrifft k2b nicht und ist nicht im Patch.
- Generator: `sp_text()` (Freitext mit `"`, CR, LF, CRLF, Komma, ü, Leerzeichen, jeweils mehrfach) für Name, Code und Kommentar in `case_cw` (50 % der Fälle); SeeYou-Zeilen auf genau 8 Spalten kürzen (40 % der Kürzungen) und in `case_rwlen` Zeilen mit Richtung als letzter (8) Spalte (inkl. 360 und 0).
- CI-N: `android.yml` Eingabe `anzahl` Vorgabe 2000, `vergleich/ci/android_modul.sh` N=2000; lokal identisch (gleicher Generator, fester Seed 20261204).
- Ergebnisse nach der Änderung: `vergleich.sh k2b_wp 2000` (lokale Quelle) SUMME 0; CI-Äquivalent (acfb7099 + Patch) SUMME 0.
- Gegenversuche (N=200, Rückbau geprüft): seeyou.rs `params_num > I_RWDIR` -> `+ 1` ROT (rd 8); cupwriter.rs CR-Filter entfernt ROT (cw 15). Beide zurück identisch (git diff leer).
- Clippy `-p wegpunkte --all-targets --no-deps -D warnings`: 0 Warnungen (Rust-Quellen unverändert).
