
## Nachbesserung (Sonnet)

Ausgangslage: `vergleich.sh engine_task 300` zeigte ~1734 Abweichungen in 7 Befehlen. Ergebnis jetzt: `vergleich.sh engine_task 2000` -> SUMME Abweichungen: 0 (102127 Zeilen, zweimal mit anderem Zufall wiederholt), `pruefe.sh` alle Crates 0.

Wichtigster Befund: Es fehlte KEINE Rust-Logik. Alle sieben Abweichungen waren Fehler im C++-Referenztreiber (Lesen nicht initialisierter Werte bzw. vom Compiler weg-optimierte Aufrufe). Rust-Logik wurde nicht geaendert; Rust-Treiber nur dort angepasst, wo der Treiber das gleiche Vorab-Setzen braucht.

- sampled (Spalte 10): `SampledTaskPoint::search_max_total` ist im C++-Konstruktor nicht initialisiert, der Treiber las ihn. Treiber setzt jetzt vor dem Lesen `SetSearchMaxTotal(SearchPoint(sample))` (C++ und Rust).
- taskleg (Spalte 3): gleiche Ursache (`ScanDistanceMaxTotal` ueber nicht initialisierte `search_max_total`). Treiber setzt es fuer alle 3 Punkte (C++ und Rust).
- orderedpoint (Spalten 9-12): `TaskLeg::ScanDistancePlanned()` ist in der Originalheader `[[gnu::pure]]`, schreibt aber `vector_planned`; der Treiber verwarf das Ergebnis, GCC entfernte den Aufruf, `vector_planned` blieb uninitialisiert (Wert variierte je Build). Treiber haelt das Ergebnis jetzt per `asm volatile` am Leben. Rust war richtig.
- windowstatscomputer / taskstatscomputer / incspeed: `WindowStats::Reset()` setzt nur `duration`; `distance`/`speed` blieben uninitialisiert (`TaskStats`/`WindowStats` sind trivial). Treiber initialisiert jetzt mit `{}` (Null). incspeed war eine Folgeabweichung desselben Typs bzw. vom frischen Build behoben (keine Abweichung mehr).
- keyhole: `KeyholeZone`-Konstruktor ruft nie `UpdateSector()` auf, daher sind die zwei letzten Listeneintraege von `GetBoundary()` (Sektor-Start/-Ende) uninitialisierter Speicher (ASCII-Muell im C++-Lauf, 0 in Rust). Beide Treiber geben nur die gueltigen Bogenpunkte aus (Anzahl = n-2).
- Bau: `vergleich/build_ref_engine_task.sh` baut `ref/drv_engine_task` (Objekte gecacht in `ref/objt/`, Quellenliste `ref/engine_task_srcs.txt`, Stub `ref/egm_stub.cpp` fuer `egm96s_dem`). `Shapes/FAITriangleSettings.cpp` bleibt draussen (der Treiber definiert `GetThreshold` selbst).

Offen/Hinweis: Die Treiber-Eingaben wurden nicht abgeschwaecht, keine Befehle/Ausgaben entfernt. Unit-Tests: 7 bestanden, 0 fehlgeschlagen.
