# grz3 – Grenzwerte engine_task + contest (04.12.2026)

Neue Generatorblöcke (eigene Zufallsströme Random(70933)/Random(70934)); alte Ausgabe bytegleich
(engine_task 163796 → 164039 Zeilen, contest 5180 → 5580).

## Portfehler (am Original bestätigt): unsigned-Überlauf vor der Wandlung nach double
- TaskManager.cpp:126 – `aat_min_time + optimise_targets_margin` (beide `std::chrono::duration<unsigned>`, Settings.hpp:18, TaskBehaviour.hpp:69)
- OrderedTask.cpp:633 – dieselbe Summe vor `calc_min_target`
- StartConstraints.cpp:59/61 – `max_height + margin` (`unsigned max_height`, StartConstraints.hpp:22)
Rust jetzt `u32::wrapping_add`, dann `as f64`.

## Messung (2000, Mac, Referenz -O2 NDEBUG)
- engine_task 0, contest 0
- Gegenversuch ohne TaskManager-Fix: 19 Abweichungen (rot)
- Gegenversuch ohne StartConstraints-Fix: 4 Abweichungen (rot)
- nach Rückbau + erzwungenem Neubau: 0
