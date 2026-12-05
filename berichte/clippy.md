# Welle clippy (05.12.2026): `cargo clippy --workspace --all-targets -- -D warnings` gruen

Stand: Zweig `clippy` auf master 1c29ed5. Werkzeug: rustc/clippy 1.96.0 (stable), lokal.

## Warnungen vorher / nachher (Lauf mit `--cap-lints warn`, damit alle Crates sichtbar werden; master brach sonst schon bei math_core ab)
Vorher (je Crate, lib; Bins/Tests kamen dazu): math_core 8220 (8196 excessive_precision aus generierten Tabellen, 8 approx_constant) + Build-Skript 2 + Bin 1, engine_task 86, device_drivers 85, engine_contest 22, engine_glide 14, topography_core 13, nmea 13, geo_core 12 (+ Bin drv_geo 20), igc 12, engine_airspace 10, terrain_core 10, rtree_rs 8, basis_core 8, engine_route 8, engine_trace_wp 7, weather_core 6, profile_core 5, luftraumleser 4, dateileser 1; dazu ca. 30 weitere in den drv_*-Bins.
Nachher: 0 in allen Crates, `cargo clippy --workspace --all-targets -- -D warnings` endet mit Rueckgabe 0.

## Von Hand bzw. per `clippy --fix` behoben (rein strukturell, Diff Zeile fuer Zeile gelesen)
collapsible_if (42), needless_borrows_for_generic_args, clone_on_copy, unnecessary_cast, implicit_saturating_sub, unused_imports/_mut, bool_comparison, io_other_error, derivable_impls, manual_abs_diff (nur u32), manual_range_patterns, while_let_on_iterator, single_char_add_str, manual_repeat_n, unnecessary_map_or, needless_borrow, unnecessary_mut_passed, missing_const_for_thread_local, items_after_test_module (Testmodul in fast_trig.rs ans Dateiende), expect_fun_call (math_core/build.rs, 2x `unwrap_or_else(|| panic!(..))`), unbenutzte Variable `tol` in zero_finder.rs -> `_tol` (Aufruf `self.tolerance()` bleibt).
Keine Zahlenliterale, Konstanten oder Rechenreihenfolgen geaendert. Zeilen mit Gleitkomma im Diff (alle begruendet):
- `ftz += 450000i64 as f32; ftz /= 900000i64 as f32;` -> `450000_f32` / `900000_f32` (unnecessary_cast; Wert exakt gleich, beide Zahlen in f32 exakt darstellbar).
- `let mut b = (a*a - csq).sqrt()/2.0` -> `let b` (nur unused_mut, Ausdruck unveraendert).
- `((x as i32).wrapping_add(..)) as f64` -> `(x.wrapping_add(..)) as f64` (x ist schon i32).
- `let v = 1.25 + 4.0` u. a. in drv_nmea.rs -> `let _v` (nur Name, Ausdruck bleibt).
- `if let Some(x) = rc_f64(line) {` und `if is_left_geo(..) > 0.0 {` -> zusammengelegte Bedingung (collapsible_if, Auswertungsreihenfolge unveraendert).
- fast_trig.rs: `int_angle_to_radians` steht jetzt vor dem Testmodul (verschoben, Text gleich).

## Liste aller `#[allow]` (199 Zeilen mit allow, jeweils am umschliessenden Item, nur math_core/fast_trig.rs und constants.rs auf Dateiebene)
Grund bei allen: Wert-/Ablaufverhalten oder API soll 1:1 (bitgleich) zu C++ bleiben.
| Lint | Anzahl | Grund |
|---|---|---|
| clippy::new_without_default | 42 | API 1:1 zu C++-Konstruktor |
| clippy::manual_range_contains | 41 | bitgleich: NaN-Verhalten von x<a oder x>b ist ein anderes als !(a..=b).contains |
| clippy::needless_range_loop | 23 | Indexschleife wie Original |
| non_camel_case_types | 9 | Enum-Namen 1:1 zu C++ |
| clippy::too_many_arguments | 9 | Signatur 1:1 zu C++ |
| dead_code | 8 | Teil der 1:1-Uebersetzung, in Rust ungenutzt |
| clippy::field_reassign_with_default | 8 | Ablauf wie C++ |
| clippy::manual_is_multiple_of / manual_div_ceil / manual_rotate | 6 / 1 / 1 | Ganzzahlausdruck wie Original |
| clippy::manual_clamp | 6 | bitgleich: NaN/-0.0 wie std::min/max |
| clippy::module_inception | 5 | Dateistruktur 1:1 zu C++ |
| unused_assignments / unused_variables | 4 / 2 | Zuweisungsfolge wie C++ (drv_*-Treiber, lx_eos, earth_math) |
| clippy::needless_late_init | 4 | Ablauf wie C++ |
| clippy::approx_constant | 4 (+ Dateiebene constants.rs, fast_trig.rs) | Literale exakt wie C++ (math.h bzw. gekuerzte Werte) |
| clippy::excessive_precision | 2 (Dateiebene constants.rs, fast_trig.rs) | generierte Tabellen/Literale exakt wie C++ |
| clippy::large_const_arrays | 2 | Tabellen wie constexpr-Array (basis_core polar/store.rs, fast_trig.rs) |
| clippy::ptr_arg | 3 | Signatur &mut Vec wie C++ |
| clippy::nonminimal_bool | 3 | NaN-Verhalten |
| clippy::if_same_then_else | 3 | Zweige wie Original |
| clippy::manual_checked_ops, len_without_is_empty, assign_op_pattern | je 2 | Ablauf/API wie C++ |
| je 1: non_snake_case, reserve_after_initialization, new_ret_no_self, never_loop, neg_cmp_op_on_partial_ord, mixed_case_hex_literals, manual_ignore_case_cmp, identity_op, eq_op, collapsible_match | 10 | Ausdruck/Struktur wie C++ |
Hinweis: Die allows sind per Skript am umschliessenden Item eingefuegt (Zaehlung: `git diff 1c29ed5 | grep allow`). Fuer `drv_engine_task.rs` liegen die Zuweisungs-/late_init-allows auf `fn main`.
Kein globales `#![allow(clippy::all)]`, nichts in Cargo.toml, kein `-A` im Workflow.

## Gegenprobe Schranke
In geo_core/src/lib.rs `pub fn gegenprobe_clippy() { let ungenutzt = 1; }` angehaengt -> `cargo clippy --workspace --all-targets -- -D warnings` meldet `error: unused variable: ungenutzt`, `could not compile geo_core`, ROT. Danach entfernt (Datei identisch zu master).

## Workflow
`.github/workflows/rust.yml`: alter Matrix-Schritt "Clippy" mit `continue-on-error: true` entfernt, sonst nichts geaendert.

## NICHT erledigt: ci_gesamt vorher/nachher und `cargo test --workspace`
Grund: /Volumes/Arbeit fiel waehrend des Laufs unter 2 GB frei (1,97 GB, durch fremde Prozesse) und war E/A-blockiert (git checkout und rm hingen ueber 10 Minuten im Zustand U). Gemaess Auftrag angehalten. ci_gesamt auf master wurde gestartet (C++-Referenz-Bau), wieder abgebrochen, ohne Ergebnis. Die Aenderungen sind ausser den oben genannten Zeilen nur Attribute/Zeilenumbrueche; der Beleg "ohne Verhaltensaenderung" per ci_gesamt (erwartet.txt, SUMME 0) und cargo test muss auf einer Maschine mit Platz nachgeholt werden (z. B. GitHub Actions, Zweig clippy pushen).
