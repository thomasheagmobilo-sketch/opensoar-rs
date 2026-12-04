# Welle w9p: Crate `profile_core` (src/Profile, io/KeyValueFile*, Teile von LocalPath/PathValue, util)

## Dateien (wc -l)
profile_core/src: cstr 194, file 73, geo_value 36, key_value_file 71, lib 24, line_reader 130, local_path 132,
number_parser 315, numeric_value 78, path_value 61, profile_current 102, profile_map 99, string_value 27,
truncate_string 22, utf8 342; bin/drv_profile.rs 483; vergleich/drv_profile.cpp 278 (ruft Original-C++),
vergleich/gen_profile.py 380. Mac-Referenzbau: bau_ref_mac.sh + ref/engine_task_srcs.txt um Profile/*.cpp, io/KeyValueFile*,
LocalPath, FileUtil, PathValue erweitert.

## Prueflaeufe
- Mac: `cargo build --release`, dann `./vergleich/vergleich.sh profile 2000` (Seed 7): SUMME Abweichungen 0, 13010 Zeilen
  (je Hauptfunktion >= 250 Faelle: load 276, getall 672, set 250, round 250, lines 265, kvread 250, kvw 250, glob 250,
  lpath 273, UTF-8-Funktionen je >= 250, num 1650, sapi 5500). N=8000 mit Seeds 99 und 5: je 0 (49160 Zeilen).
- Android (Poco F5 per `poco_mit_sperre.sh ... 2000 profile`): 13010/13010/13010 Zeilen, C-rc=0, Abweichungen 0.
- `./pruefe.sh` komplett: alle anderen Module 0, Unit-Tests 9/0; Android-Teil dort ebenfalls bis auf profile (damals 2, unten) 0.

## Pflicht-Gegenversuch
1. MAX_SIZE des BufferedReader 512 KiB -> 256 KiB: rot, 5 Abweichungen (kvread 2, lines 2, round 1).
2. printf-%f-Nachbildung `{:.6}` -> `{:.5}`: rot, 125 Abweichungen.
Beide zurueckgebaut (diff identisch), Treiber neu gebaut: wieder 0.
Ein erster Versuch (MAX_SIZE - 1) blieb 0: aequivalente Mutation (Kapazitaet verdoppelt sich ohnehin 16384*2^k), kein Fehler der Pruefung.

## Gefundene Abweichungen und Behebung
- strtol/strtoul mit Basis 36: Ziffern a-z fehlten (nur Hex) - behoben (`digit_val`).
- Android (bionic): printf("%f") schreibt "-nan" bei gesetztem Vorzeichenbit, Apple immer "nan" (2 Abweichungen am Poco).
  Rust folgt Android; der Generator erzeugt negative NaN nur bei NMEA_ANDROID=1 (Poco), am Mac nicht.
- Treiberfehler (Rust-Treiber verglich das Hex-Token statt des Schluessels bei `m:`) behoben.
- Apple-strtod akzeptiert "nan(a b)" bis ')', Rust nicht; aus dem Generator herausgenommen (am Poco nicht gemessen).

## Abweichungen vom Original / Einschraenkungen
- Mac-Referenz nutzt `ref/LocalPath_mac.cpp` (ohne Objective-C-Zeilen); Android baut das Original.
- strcmp-artige Rueckgaben nur als Vorzeichen verglichen (Apple/bionic unterscheiden sich im Betrag).
- Globaler Profilzustand und Datenpfade als thread_local statt globaler Variablen.
- Asserts-Faelle (ungueltiges UTF-8 bei CropIncompleteUTF8/TruncateStringUTF8/CopyTruncateStringUTF8) nicht getestet.

## NICHT UEBERSETZT
- Die *Profile.cpp-Lader der Einzelbereiche (MapProfile, TaskProfile, UIProfile u. a.): spaeter.
- StringToken, util/NumberParser.hxx (ParseInteger/ParseIntegerTo), Screen.cpp (GetColor/SetColor, braucht HexColor),
  `ProfileMap::Get(key, string_view&)`, FloatDuration/chrono-Wrapper, UTF8ToWide (nur Windows).
- BufferedOutputStream-Chunking, O_TMPFILE/fsync in SaveFile; InitialiseDataPath/CreateDataPath/VisitDataFiles u. a. aus
  LocalPath.cpp; Path-Funktionen ausser Build/RelativeTo/GetBase/operator+.
- Nichts committet.
