# Welle w7b: Crate `igc` (src/IGC + Logger/LoggerEPE.cpp)

## Dateien (wc -l)
igc/src: cscan 153, g_record 216, generator 84, igc_declaration 45, igc_extensions 56, igc_fix 228, igc_header 20,
igc_parser 429, igc_string 38, igc_writer ~280, lib 25, logger_epe 40, md5 166; bin/drv_igc.rs ~325;
vergleich/drv_igc.cpp 226 (ruft Original-C++), vergleich/gen_igc.py ~266.

## Prueflaeufe (Befehle)
- Mac: `cargo build --release -p igc` (vorher, vergleich.sh baut nicht selbst), dann `./vergleich/vergleich.sh igc N`
  - N=2000 (Seed 7): 0 Abweichungen; N=8000 mit Seeds 7/99/5/123: je 0; N=5000 Seed 99: 0; N=6000 Seed 31: 0.
- Android (Poco F5, `vergleich/pruefe_android.sh`, nur igc): 2000 Zeilen, 0 Abweichungen (nach Fix, siehe unten).
- pruefe.sh (Kopie mit Pfad opensoar_rs_w7b): igc 0; engine_glide/engine_task/geo/math/math2 je 0;
  basis_core 408 (bekannte timegm-vor-1901-Abweichungen am Mac, auf Android 0); Unit-Tests 7/0.

## Pflicht-Gegenversuch (absichtliche Fehler, Treiber neu gebaut)
1. Breitenvorzeichen in format_igc_location invertiert: vergleich.sh rot, 360 Abweichungen (writer 237, gtp 59, ...).
2. G-Record-MD5-Startwert a um 1 veraendert: rot, 403 Abweichungen (grec 104, writer 299).
Beide zurueckgesetzt (diff identisch): wieder 0. Ein erster Versuch lief auf nicht neu gebautem Treiber (Compilefehler) und
blieb 0 - gerade deshalb gilt: nach jeder Aenderung zuerst bauen.

## Gefundene Abweichungen und Behebung
- `StaticString<256>::assign` kuerzt ohne `CropIncompleteUTF8` (CopyString) - mein Crop war falsch, entfernt.
- Android: Der Android-Referenzbau definiert ANDROID nicht, TARGET="Linux" -> "HFFTYFRTYPE:XCSOAR,XCSOAR Linux 7.44"
  (57 Abweichungen + G-Record-Folgen). Die Rust-Bibliothek behaelt "Android 7.44" (Quelltext Version.cpp), der Treiber
  setzt auf Android `writer.version_string = "Linux 7.44"` (Feld oeffentlich). Echte App meldet "Android 7.44".
- Generator: NUL-Byte in zu kurzer B-Zeile ausgeschlossen (C++ liest hinter das Zeilenende = UB, Treiberartefakt).

## NICHT UEBERSETZT / Einschraenkungen
- NMEAInfo komplett: nur der von IGC benutzte Ausschnitt (`NmeaInfoIgc`).
- `FileOutputStream`/`BufferedOutputStream`/`FileReader`: durch `std::io::Write`/Dateizugriff ersetzt (Fehlertexte wie
  "G record too large", "Invalid G record" uebernommen, Systemfehler-Texte nicht).
- scanf-Randfaelle (BSD/bionic) nur soweit durch Prueflaeufe belegt; glibc-Verhalten ungeprueft.
- Eingaben mit C++-UB/assert-Ausloesern (CR/LF in Writer-Texten, Logger-ID != 3 Zeichen, riesige Koordinaten,
  ungueltiges UTF-8 in Namen, Werte ausserhalb int16) sind nicht getestet.
- Plattform-Versionsstrings iOS/UNIX nur aus dem Quelltext, nicht gemessen.
- Nichts committet.
