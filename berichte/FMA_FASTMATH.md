# FMA und -ffast-math: Was „bitgleich“ bedeutet (30.11.2026, Hauptfenster)

## Befund
- Das echte OpenSoar wird IMMER mit `-ffast-math` gebaut: `build/debug.mk:27` (`OPTIMIZE += -ffast-math`), eingebunden in `Makefile:145`.
- Die Referenz-APK (`referenz_cpp/OpenSoar-debug_682414863d_2026-09-17.apk`) ist ein DEBUG-Bau (`-Og`, Asserts an); `libOpenSoar.so` enthält 2894 FMA-Befehle (fmadd/fmsub/fnmadd/fnmsub, gezählt mit llvm-objdump).
- Unser Differenztest baut das Original mit `-O2 -ffp-contract=off` (strenges IEEE). Rust bildet genau diese Semantik nach.

## Messung am Mac (Original mit anderen Flags gegen Rust, je 2000 Fälle, Klassifizierer /Volumes/Arbeit/bau/fma_klassen.py)
„nur ULP“ = alle abweichenden Werte sind Gleitkommazahlen mit ≤1000 ULP Abstand; „diskret/groß“ = Ganzzahl/Flag/Zählung anders oder großer relativer Abstand (oft exakt 0 gegen Rest ~1e-11).

| Modul | Zeilen | -ffp-contract=on: Abw. / davon diskret | -ffast-math: Abw. / davon diskret |
|---|---|---|---|
| airspace | 309 977 | 23 707 / 1 331 (+78 andere Länge) | 24 277 / 2 288 |
| basis_core* | 84 057 | 12 071 / 3 527 | 19 051 / 3 556 |
| contest | 2 000 | 1 026 / 195 (+79) | 987 / 197 |
| engine_glide | 44 019 | 14 522 / 2 199 | 19 458 / 2 883 |
| engine_task | 108 130 | 29 388 / 858 | 31 271 / 406 |
| geo | 80 046 | 14 962 / 2 024 | 22 710 / 53 |
| igc | 2 000 | 0 | 7 / 0 |
| math | 40 000 | 969 / 0 (max 53 ULP) | 969 / 0 |
| math2 | 96 005 | 30 101 / 13 629 | 38 671 / 13 681 |
| nmea | 2 000 | 0 | 263 / 2 |
| rtree | 514 529 | 0 | 0 |
| trace_wp | 4 000 | 1 483 / 990 | 1 486 / 1 005 |

*basis_core enthält die bekannten 1690 Mac-timegm-Zeilen (Daten vor 1901), unabhängig von FMA.

Gegenprobe: derselbe Arbeitsbaum, neu gebaut mit `-ffp-contract=off` → math, engine_task, contest, geo je 0.

## Regel von clang (NDK, aarch64, geprüft an Beispielen)
- `-ffp-contract=on` (Standard): Fusion nur innerhalb EINES Ausdrucks: `a*b+c` → fmadd, `a*b+c*d` → fma(a,b,c*d); Zwischenvariable oder Funktionsgrenze verhindert Fusion. Wäre in Rust per mul_add nachbildbar.
- `-ffast-math` (echte App): zusätzlich Umstellen, Kehrwert-Näherung, Fusion über Anweisungen, Annahme „kein NaN/Inf“. Ergebnis hängt von Optimierer-Entscheidungen ab → NICHT nachbildbar.

## Folgerung
- Bitgleichheit mit der echten Binärdatei ist für keine Übersetzung erreichbar (auch nicht für denselben C++-Code mit anderem Compiler/anderer Stufe).
- Maßstab „bitgleich“ = Original-Quelltext mit strengem IEEE (wie bisher). Rust erfüllt ihn in allen Modulen (Mac und Poco).
- Gegen die echte App ist nur ein Verhaltensvergleich mit Toleranz sinnvoll (Wertungen, Warnungen, Routen gleich bis auf Randfälle in derselben Größenordnung, in der sich C++ selbst zwischen Bauarten unterscheidet).
- Offene Entscheidung (Eigentümer): Maßstab so bestätigen, oder zusätzlich eine FMA-Variante (cargo feature) gegen `-ffp-contract=on` bauen.

## Flug-Endvergleich (30.11.2026, master 0541331)
- Mac: 6 echte Flüge × 60 Fälle: 0 Abweichungen.
- Poco F5 (Android, über poco_mit_sperre.sh): 6 Flüge × 60 Fälle: 0 Abweichungen, C-rc=0/R-rc=0.
