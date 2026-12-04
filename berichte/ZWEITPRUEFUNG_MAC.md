# Zweitprüfung Mac + Android (Apple arm64, clang/libc++/Apple-libm) – 30.11.2026

Grundlage: Pi-Stand cdfdf3a plus Mac-Commit 673c861. Referenz gebaut mit `vergleich/bau_ref_mac.sh` (172 Original-Objekte, -O2 -ffp-contract=off, 0 FAIL).

## Ergebnis von pruefe.sh (Mac)
| Vergleich | Abweichende Zeilen | Ursache |
|---|---|---|
| math, math2 | 0 | – |
| geo | 0 (80 046 Zeilen) | erst nach Treiber-Fix (s. 1) |
| basis_core | 1108 | Uhr µs/ns (s. 2) |
| engine_glide | C++ bricht nach 611 Zeilen ab, davon 27 abweichend | `__sincos` nur auf Apple (s. 3), assert (s. 4) |
| engine_task | 2 (incspeed) | nur im Gesamtlauf, einzeln 0 (s. 5) |

## 1. drv_geo.cpp war nicht übersetzbar (behoben)
Zeile 349 benutzte `gq` ohne Deklaration. `GeoPoint gq = GP();` ist ergänzt. Auf dem Pi geprüft: Der neue Treiber, die alte ref/drv_geo und Rust sind bytegleich (80 046 Zeilen). ref/drv_geo stammte also aus einem nicht eingecheckten Stand.

## 2. std::chrono::system_clock: libstdc++ ns, libc++ µs (GESICHERT)
Belegt durch die Mac-Linkersymbole `duration<long long, ratio<1,1000000>>`. libstdc++ (Pi/glibc) rechnet in ns, libc++ in µs. libc++ verwenden Mac und **Android-NDK**. Der Rust-Port (basis_core/time) bildet das ns-Verhalten nach, also Linux. Für die Zielplattform Android ist voraussichtlich µs richtig → am Poco prüfen.
Die Folgeabweichungen bei julian/bdate (Tagesdifferenzen) entstehen vermutlich durch Überlauf beim ns-Zählwert für Jahre ausserhalb von ±292 (int64 ns) – Vermutung, nicht belegt.

## 3. sin_cos: Quelltext verzweigt je Plattform (GESICHERT, Math/Trig.hpp:12–24)
```
#ifdef __APPLE__   __sincos(x,&s,&c)
#elif __clang__    s=sin(x); c=cos(x)      // gilt für Android-NDK
#else              sincos(x,&s,&c)         // g++/glibc, Pi
```
- Mac-C++ ruft `__sincos`, Mac-Rust ruft getrennt sin/cos → 27/611 Zeilen mit 1 ULP Abstand in engine_glide.
- Gegenprobe mit `-fno-builtin`: weiter 27/611. Die Abweichung liegt also nicht am Compiler, sondern an diesem `#ifdef`.
- Pi: glibc `sincos` ist bitgleich mit glibc sin/cos, deshalb dort 0.
- **Android: clang ohne __APPLE__ → getrennt sin/cos aus bionic.** Das entspricht genau dem Rust-Port. Erwartung: bytegleich, am Poco zu belegen.
- Pi-C++ gegen Mac-C++: 93 Zeilen, Pi-C++ gegen Mac-Rust: 66 Zeilen (Bibliotheken glibc gegen Apple-libm).

## 4. assert ThermalEncounterBand.cpp:83 (`dt_comp.count() > 0`)
Schlägt nur auf dem Mac an, bei der Eingabe thermalencounterband nach Zeile 611. Wahrscheinlichste Ursache sind die ULP-Unterschiede aus 3, die einen anderen Zweig auslösen (Rundtisch/Gemini schätzt das genauso, das ist kein Beleg). Wird mit dem Android-Lauf überprüft.

## 5. engine_task incspeed (2 Zeilen)
Nur die incspeed-Eingaben laufen gelassen: Pi-C++ = Mac-C++ = Rust (0). Erst im Gesamtlauf weicht Mac-C++ ab. Verdacht: Der Treiber liest Zustand oder uninitialisierten Speicher aus einem früheren Befehl. Offen, Prüfung mit ASan/valgrind folgt.

## Folgerung / Vorschlag
Maßstab für „bytegleich“ ist die Zielplattform **Android (NDK-clang, libc++, bionic-libm)**, am Poco F5 per adb. Pi und Mac sind Zusatzplattformen, ihre Abweichungen werden nur dokumentiert. (Vorschlag Pi stimmt überein.)

---
## NACHTRAG 18:55 – Android-Lauf auf dem Poco F5, Ursachen geklärt (ersetzt Vermutungen in 3–5)
**Ergebnis `vergleich/pruefe_android.sh 2000`: alle 6 Module 0 Abweichungen, 422 249 Zeilen** (basis_core 84 057, engine_glide 44 019, engine_task 102 127, geo 80 046, math 40 000, math2 72 000). Unit-Tests 7/7.

Korrekturen:
- **Zu 3 (sincos) – Vermutung WIDERLEGT.** Die 27 Mac-Zeilen lagen alle bei thermalencounterband, nicht bei sin/cos. `Trig.hpp` verzweigt zwar je Plattform, das ergab hier aber keine messbare Abweichung. Nach dem Treiber-Fix ist auch der Mac in engine_glide 0.
- **Zu 4 (assert) – Treiberfehler auf BEIDEN Seiten.** Der C++-Treiber legte `TestEncounterBand` ohne `Reset()` an, `h_min` und `time_start` waren Stack-Müll (auf Android sichtbar als 0x7d7fd915a8). Der Rust-Treiber hat den Müllzustand des Pi über `last_other` (h_min/dh des vorigen Befehls) **absichtlich nachgebaut**. Fix: C++ `band.Reset()`, Rust nur `ThermalEncounterBand::new()`. Die Bibliothek war in beiden Sprachen korrekt.
- **Zu 5 (incspeed) – latente Lücke im Original.** `IncrementalSpeedComputer` initialisiert `last_time` im Konstruktor nicht (`TimeStamp() = default`). Die App ist sicher, weil sie vorher Reset aufruft, der Treiber tat das nicht. Fix: `c.Reset(s)` im C++-Treiber.
- **Zu 2 (Uhr) – bestätigt.** Rust jetzt `SYSTEM_CLOCK_TICKS_PER_SEC = 1_000_000` (libc++). Damit sind auch DaysSince und wrapclock richtig: Bei 1800→2500 liefert C++ −256 034 Tage, der alte Rust-Port −42 530, weil er den ns-Überlauf (±292 Jahre) nachgebaut hat.

Plattformstand jetzt:
| Plattform | Stand |
|---|---|
| Android (Poco, maßgeblich) | 0 |
| Mac | basis_core weicht ab, weil Apple-`timegm` vor 1901 −1 liefert (1690 Zeilen bei 2000). Sonst 0 |
| Pi | basis_core weicht ab (ns statt µs, gewollt). Übrige Module noch auf dem Pi nachzuprüfen |

Lehre für die nächsten Wellen: Ein grüner Differenztest auf einer einzigen Plattform kann versteckten Speichermüll „bestehen“. Deshalb wird jede Welle auf Android geprüft, und Treiber dürfen UB nicht nachbilden (Regel in AGENTS.md).

## Kreuzvergleich Rust gegen Rust (30.11.2026, 19:55)
Ergebnis in `_mac_zweitport/kreuz/ERGEBNIS.md` (Sonnet nach abgebrochenem Gemini-Lauf).
- atmosphere 1411 Zeilen, polar 1868 Zeilen: 0 Abweichungen.
- math_filter: Der Kreuzvergleich deckte 2 echte Fehler im HAUPTPORT auf, die unser Differenztest nicht fand:
  1. DifferentialWindowFilter hielt N statt N-1 Einträge (C++ OverwritingRingBuffer.hpp:10 „up to size-1“). Testlücke: Generator schob nur 5 Werte in Puffer 10.
  2. Histogram: Sonderfall für den ersten Punkt bei x_min/x_max, C++ startet bei 0 (Histogram.cpp, Reset/Clear). Testlücke: Treiber gab nur GetPercentile aus.
  Beide behoben. Test verschärft (1–25 Werte, rein positive/negative Bereiche, Ausgabe empty/min/max/maxY) und vor der Korrektur rot nachgewiesen (diffwindowfilter 1336, histogram 4002), danach Mac 1 (s. u.), Android 0.
- Mac-Rest math2 vector 1 ULP: Math/Trig.hpp:14 nimmt unter __APPLE__ `__sincos`, unter Android/clang sin+cos einzeln wie Rust → nur Mac.
- Im Hauptport fehlen: LeastSquares has_result/get_middle_x/get_min_y/get_max_y, ConvexFilter::get_gradient, update_with_timing → nachtragen.
