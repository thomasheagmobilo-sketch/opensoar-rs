# Bericht cia: Android-Vergleich in GitHub Actions (04.12.2026)

## Workflow-Struktur (.github/workflows/android.yml, neu; vergleich.yml/rust.yml unverändert)
- Auslöser: push auf main und welle/**, workflow_dispatch (Eingaben modul, anzahl).
- Job `bau` (ubuntu-latest, x64): Composite-Action `.github/actions/quellen` (fmt/boost mit SHA256 + Cache, OpenSoar zum festen Commit + Patch, MakeResource.hpp für UNIX und ANDROID);
  NDK 28.2.13676358 per sdkmanager (prüft Archiv selbst), danach Kontrolle Pkg.Revision; C++-Referenz statisch (bau_ref_mac.sh mit EXTRA_FL="-DANDROID -ftrivial-auto-var-init=zero -static");
  Rust statisch (crt-static, aarch64-linux-android, NDK-Linker). Caches: ref/objt_android_st (Schlüssel Hash der Quellen + OpenSoar-Commit + NDK; Objekte werden nach dem Laden touch-ed, sonst verwirft der Stempel sie wegen neuer Quell-mtime), target_st (Cargo.lock). Ergebnis: android_bin.tar (ref/, rs/, module.txt) + Modulliste (JSON) als Job-Ausgabe.
- Job `vergleich` (ubuntu-24.04-arm), Matrix über alle gen_*.py-Module (dynamisch), max-parallel 16, fail-fast aus: tar entpacken, `vergleich/ci/android_modul.sh <modul> <n>` mit REF_DIR/RS_DIR, NMEA_ANDROID=1; bei Abweichung Job rot, erste ABWEICHUNG-Zeilen + Feldliste (FELDER C++/Rust) + bei Zusatzlauf `extra-diff` im Log. Soll aus `vergleich/ci/erwartet_android.txt` (angelegt, leer = überall 0).
- Job `abschluss`: Tabelle (Modul, Zeilen, Abweichungen, erwartet, Ergebnis, Sekunden) in GITHUB_STEP_SUMMARY.
- Änderungen an Bestehendem (Mac-Lauf bleibt gleich, Vorgabewerte unverändert): vergleich.sh (REF_DIR/RS_DIR; Zusatzlauf: Diff-Ausgabe und Prozessnummern in "Killed"-Meldungen ausblenden), extra_vlimi.sh (md5-Funktion mit md5sum-Rückfall für Linux). Neu: ci/android_modul.sh, ci/erwartet_android.txt, actions/quellen.

## Läufe auf welle/cia (öffentliches Repo opensoar-rs)
- Lauf 47403331003 (Push b67d57d): bau grün 6m15s (erstmals, ohne Cache); 29 von 30 Modulen grün; vlimi rot (nur der Zusatzlauf extra_vlimi, 23 min); Gesamt 30m6s -> Gesamtergebnis rot.
  Ursache (im Docker nachgestellt, gleiche Abweichung): Zusatzlauf gibt die Bash-Meldung "line 11: <PID> Killed" mit Prozessnummer aus; die Nummern sind je Lauf verschieden (261 vs 588, 304 vs 631). Es ist KEINE Rust/C++-Abweichung (sonst identische 5157 Byte). Behoben: Nummer vor dem Vergleich ausgeblendet.
- Folgelauf 47418840188 (Commit 0b35042, nach PID-Korrektur): GRÜN, 21m28s gesamt, bau 2m9s (Caches wirken: C++-Objekte, Rust-Abhängigkeiten), alle 30 Module grün, keine Abweichung. Erster Lauf 47403331003: rot (nur vlimi-Zusatzlauf wegen Prozessnummern), 30m6s, bau 6m15s.

## Docker-Nachbildung (linux/arm64, ubuntu 24.04, Nutzer 1000, lokal gebaute statische Binärdateien; Rust von mir in eigenem Baum gebaut, C++ aus opensoar_rs/ref/android_st)
Alle 29 Module mit C++-Binärdatei gelaufen (k2_xml hat dort keine lokale C++-Android-Datei): 28 ok, vlimi nur Zusatzlauf-PID (siehe oben). Beispiele (Zeilen/Abweichungen): math 40006/0, geo 224757/0, airspace 324287/0, basis_core 89005/0, profile 14585/0 (mit extra_profile), vlimi (mit extra_vlimi, 1501 s), engine_task 164039/0, nmea 5643/0.

## Android gegen Mac je Modul (2000 Fälle, gleiche Rust-Quellen)
- basis_core: Mac 1690 Abweichungen (timegm-Fälle, erwartet.txt), Android 0 -> Android ist hier sauber; erwartet_android.txt bleibt ohne Eintrag.
- nmea: beide 0, aber andere Eingaben (NMEA_ANDROID=1 schaltet in gen_nmea.py die Android-Zweige von Checksum.cpp ein; Mac-Referenz hat eigenen __APPLE__-Zweig).
- math, geo, airspace, profile: Mac und Android 0, gleiche Zeilenzahlen.
- Übrige Module (Android): alle 0. Ein vollständiger Mac-Lauf je Modul wurde nur für math, geo, airspace, basis_core, profile, nmea gemacht (Rechner stark ausgelastet).
- Wichtig: Der Android-Lauf prüft Rust gegen den echten Android-Zweig der C++-Quellen (ANDROID-Define, bionic-libm statisch); Mac-Läufe bleiben als zweiter Maßstab.

## Offen
- Folgelauf ist grün. Längster Modul-Job: vlimi (~20 min im Job); bei mehr Fällen im Auge behalten.
- k2_xml: lokal keine C++-Android-Binärdatei, nur durch GitHub-Lauf belegt (grün).
- Cache-Wirkung (zweiter Lauf schneller als 6m15s) noch nicht gemessen.
- Nicht committet (Auftrag); Workflow-Dateien liegen ungeprüft im Arbeitsbaum.
- Mac-Runner-Vergleich auf welle/**: vergleich.yml hat dort keinen Auslöser (nur main); falls gewünscht, Änderung `branches: [main, 'welle/**']` nötig (nicht von mir geändert).
