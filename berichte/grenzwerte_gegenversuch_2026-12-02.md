# Grenzwerte nach Uebersetzer-Gegenversuch (02.12.2026)

Anlass: Gegenversuch des Uebersetzers (Zweig uebersetzer, f3179b2) liess 4 von 16 Mutationen gruen.
Neue feste Faelle in gen_geo/gen_math/gen_math2 (59ba158). Gegenversuch am handportierten Rust (cova2, je Mutation cargo build --release, danach zurueckgebaut, sauber = 0):

| Mutation (Rust-Port) | vorher | mit Grenzfaellen | Einordnung |
|---|---|---|---|
| geo_clip.rs clip_encode_x `>` -> `>=` (x == width) | gruen | rot, 2 | war Testluecke, geschlossen |
| angle.rs compare_roughly `>=` -> `>` (delta == -threshold) | gruen | rot, 4 | war Testluecke, geschlossen |
| geo_clip.rs clip_encode_x `<` -> Vorzeichenbit (-0.0) | gruen | gruen | (C) gleichwertig: x kommt aus ImportLongitude = AsDelta(); AsDelta liefert fuer !isnormal (±0, NaN, subnormal) Zero() = +0.0 (Original Math/Angle.cpp:91), sonst Ergebnis einer Subtraktion != 0 -> nie -0.0 |
| arange.rs extend `<` -> total_cmp (-0.0 gegen 0.0) | gruen | gruen | (C) gleichwertig: start_delta/end_delta aus AsBearing(), gleiche Normierung (Math/Angle.cpp:67) -> weder -0.0 noch NaN |

Hinweis: vergleich.sh baut Rust NICHT neu; Gegenversuche immer mit cargo build --release je Mutation.
