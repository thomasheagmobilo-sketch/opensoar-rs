# bench1: Tempo-Messung C++ gegen Rust auf GitHub-ARM-Rechnern

## Aufbau
- `.github/workflows/bench.yml`, Ausloeser: `workflow_dispatch` (Eingaben `modul`, Vorgabe terrain; `runden`, Vorgabe 31) und Push auf `welle/bench*` und `welle/tempo*`.
- Auftrag `bau` (ubuntu-24.04-arm): Quellen ueber die vorhandene Aktion `.github/actions/quellen` (OpenSoar acfb7099 plus `vergleich/ci/opensoar_*_stand.patch`), C++-Bibliothek mit `bau_ref_mac.sh` (ONLY_LIB=1), Treiber mit `bau_drv.sh terrain`, Rust `cargo build --release -p terrain_core --bin drv_terrain`. Binaerdateien als Artefakt `bench-bin`.
- Auftrag `messen`, Matrix `lauf` 1..3: drei unabhaengige Rechner, dieselben Binaerdateien, derselbe Lauf. Jeder schreibt `bench_out/bench_<modul>_lauf<N>.tsv` und `.md` (Artefakt `bench-<N>`) und haengt die Tabelle an `$GITHUB_STEP_SUMMARY`. Die Tabelle nennt `Model name` aus `lscpu`.
- Auftrag `tabelle`: eine Gesamttabelle Faktor Rust/C++ je Art und Rechner.

## Skript `vergleich/bench.sh <modul> [wiederholungen=31]`
- Eingaben je Modul: `vergleich/bench/<modul>_basis.txt` (Aufbau, aus der Eingabe der tol2-Messung uebernommen: setup, 64 ovtile, poll, tdatas) und `vergleich/bench/<modul>.arten` (Art, Zaehler, Wiederholungen im Prozess, Einheiten je Prozess). Arten terrain: tdata, ovtile, height, interp, scan, hm, mheight; Zaehler: scan 5000 (tempo2 nutzte 20000), sonst wie tol2.
- Je Art: 2 Aufwaermlaeufe je Seite, dann N Runden; je Runde ein Prozess C++ und ein Prozess Rust, Reihenfolge wechselt jede Runde. Beide mit `taskset -c 2` (Kern 0, falls weniger als 3 Kerne; ohne taskset, z. B. Mac, ungebunden).
- Je Prozess meldet der Treiber den Median ns je Einheit (`bench`-Befehl); das Skript bildet daraus Median und Interquartilsabstand ueber die N Prozesse sowie den Faktor Rust/C++. Zusaetzlich wird verglichen, ob die Pruefsumme beider Seiten gleich ist.
- Instruktionen: nur wenn `perf stat -e instructions` auf dem Runner Zahlen liefert; je Einheit = (Prozess mit Messung minus Prozess nur mit Aufbau) / (Wiederholungen mal Einheiten). Sonst steht in der Kopfzeile "perf ... nein (Grund)" und die Spalten bleiben leer. Der Auftrag `messen` versucht `linux-tools` zu installieren und `perf_event_paranoid=1` zu setzen; auf geteilten VMs sind Hardwarezaehler oft gesperrt.

## Flags
- C++: die Flags aus `bau_ref_mac.sh`/`bau_drv.sh`: `-std=c++20 -O2 -ffp-contract=off -ftrivial-auto-var-init=zero -fno-access-control` (Treiber) usw., clang mit `-stdlib=libc++`, Linux-arm64 nativ. Also -O2, nicht -O3. Ob das Original-Release -O2 oder -O3 nutzt, ist hier nicht geprueft (android.yml nennt -O2). Kein LTO, kein -march=native.
- Rust: `cargo build --release` (Profil aus Cargo.toml, rust-toolchain 1.96.0).
- Hinweis: Die Referenz laeuft nativ auf Linux (glibc, libc++), nicht auf bionic/Android; Abweichungen im Verhalten gegenueber dem Mac-Vergleich sind moeglich. Der C++-Bau auf Linux mit libc++ wurde lokal NICHT geprueft (nur auf dem Runner).

## Was auf geteilten Rechnern nicht verlaessig ist
- Nachbarn auf demselben Host (Cache, Speicherbandbreite, Takt) streuen die Zeiten unvorhersehbar; `taskset` bindet nur den Kern in der VM, nicht den Host-Kern.
- CPU-Modelle koennen zwischen den drei Jobs wechseln; nur Vergleiche innerhalb eines Jobs gelten, der Vergleich der Jobs zeigt die Streuung.
- Faktoren nahe 1 (etwa 0,9 bis 1,1) sind nicht belastbar, auch wenn der Interquartilsabstand klein ist; ein systematischer Hostfehler wirkt auf beide Seiten, aber nicht gleich bei cache- und rechenlastigen Pfaden.
- tdata/ovtile sind sehr kurze Laeufe (Mikrosekunden je Kachel), anfaellig fuer Frequenz- und Seitenfehler-Effekte.
- Ohne perf keine Instruktionszahlen; sie waeren die stabilere Groesse.

## Trockentest
`bench.sh terrain 3` lokal auf dem Mac gegen vorhandene Treiber aus dem Baum opensoar_rs (Arten tdata, scan, hm): Lauf ohne Fehler, TSV und Markdown erzeugt, Pruefsummen gleich. Zahlen werden bewusst nicht berichtet (Mac belastet). Nicht lokal getestet: perf-Zweig, taskset-Zweig, der Workflow selbst.
