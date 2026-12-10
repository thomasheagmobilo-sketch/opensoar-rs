# tempo4: Suche nach dem naechsten langsamen Kern - Ergebnis: nichts geaendert

## Stand
Master 915ab74. Benchmarks gibt es nur fuer das Gelaende (`vergleich/bench/terrain.arten`).

## Messweg
Mac M4, Lastmittel 35-80 (fremde Laeufe), Swap fast voll: Zeiten kaum brauchbar. Gemessen: Instruktionen und Takte je
Einheit mit `/usr/bin/time -l` (Lauf mit Messung minus Lauf nur mit Aufbau bzw. `matgen`), Mediane, Reihenfolge wechselnd.
C++-Treiber frisch aus diesem Baum gegen die vorhandene libref_mac.a gebaut (nur gelesen).

**Falle:** `/Volumes/Arbeit/bau/opensoar_rs/ref/drv_terrain` (6.12. 20:15) ist veraltet (kennt `matgen` nicht). `bench.sh` dagegen
meldete ovtile Faktor 61 und tdata 2,4 Mio. C++-Instruktionen. `bench.sh` merkt einen veralteten Treiber nicht.

## Rust gegen C++ (Takte je Einheit)
| Art | C++ | Rust | Runden |
|---|---|---|---|
| scan | 50634 | 38849 | 15 |
| hm | 1364547 | 1225051 | 15 |
| interp | 109 | 87 | 15 |
| mheight | 122 | 120 | 15 |
| ovtile | 7376 | 5057 | 3 |
| tdata | 12135 | 14042 | 3 |
| height (alter C++-Treiber, Kern unveraendert) | 97 | 100 | 5 |

Instruktionen: Rust mehr bei scan (144783 gegen 138398, +5 %) und ovtile (1921 gegen 1424), dort aber weniger Takte.
tdata: Takte +16 % bei nur 3 Runden, Instruktionen weniger (6745 gegen 7452); `bench.sh` (7 Runden, Zeit, interner
Zeitnehmer im selben Prozess, noch alter C++-Treiber) ergab 6396 gegen 6386 ns. Kein belastbarer Rueckstand.

## Grenzpruefungen in der heissen Schleife: geprobt, verworfen
`RasterBuffer::scan_line` (2D interpoliert): je Punkt 5 Grenzvergleiche und je Achse die Abfrage `Dda::fast`.
- P1: eine Teil-Slice-Pruefung vor den vier Lesezugriffen in `interp_raw`.
- P2: P1 plus `fast` einmal vor der Schleife.

| Art | vorher Instr / Takte | P1 | P2 |
|---|---|---|---|
| scan | 144783 / 38849 | 134712 / 38185 | 128511 / 38573 |
| hm | 4104696 / 1225051 | 3813188 / 1189889 | 3793305 / 1157789 |
| interp | 119,6 / 87,2 | 113,1 / 77,2 | 114,0 / 94,1 |
| mheight | 150,5 / 120,3 | 144,3 / 127,5 | 145,5 / 124,0 |

7-11 % weniger Instruktionen, aber Takte nur -1 bis -6 % (scan, hm), bei interp/mheight Streuung (P2 aendert den interp-Weg
gegenueber P1 nicht und streut trotzdem 77 -> 94). Pruefsummen gleich. Nicht uebernommen; Quellen unveraendert,
daher kein Differenztest und keine Gegenversuche.

## Offen
- Auf In-Order-Kernen (Cortex-A55) koennten die Instruktionen mehr zaehlen; nicht gemessen. P1 waere dann der Kandidat
  (3 Zeilen).
- Wegfindung/Gelaendeschnitt (`intersection.rs`) und Reach haben keinen Benchmark; dort ist nichts gemessen.
- Neuen C++-Treiber vor jeder bench-Messung bauen (oder `bench.sh` den Stand pruefen lassen).
