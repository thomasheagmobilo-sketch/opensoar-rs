# kal1 – SelfTimingKalmanFilter1d::Update deterministisch differenzgetestet (03.12.2026)

Original: OpenSoar/src/Math/SelfTimingKalmanFilter1d.cpp (Update, Zeile 9-24; kein skysight-Treffer), Port: math_core/src/self_timing_kalman_filter_1d.rs.
Zeitquelle im Original: `Clock::now()` = std::chrono::steady_clock (SelfTimingKalmanFilter1d.hpp:17). device_drivers ruft den Filter nirgends auf (grep), "Gerätecrate" hat also noch keinen Aufrufer.

## Lösung
- Neuer Treiber `vergleich/drv_kal1.cpp`: bindet die ORIGINAL-.cpp unveraendert per #include ein; davor wird nur der Name `steady_clock` auf eine Uhr `vt_steady` (nanoseconds, int64, fester Zaehler) umgebogen. Kein Linker-Wrapper noetig, kein Originalcode geaendert, kein Port-Code geaendert. Das Archiv-Objekt der echten Uhr wird nicht eingebunden (Symbol schon definiert).
- Rust-Gegenstueck `math_core/src/bin/drv_kal1.rs` ruft `update_at(z,v,t)` (die gesamte Rechenlogik von `update`), dazu Reset und SetAccelerationVariance zwischendurch.
- Erzeuger `vergleich/gen_kal1.py`: max_dt 0 / 1e9 s / 2 s / Duration::max, var_accel 0..1e9/NaN, Zeitspruenge (0, 1 ns, 999/1000/1001 ns, 2 s +-1 ns, 1e18 ns), Zeit rueckwaerts (negativ, Start bei -2^60), Nullintervall, NaN/inf/-0 bei Messwert und Varianz. |t| < 2^61 (kein int64-Ueberlauf im Original).
- Ergebnis: `vergleich.sh kal1 2000` = 0 Abweichungen (bitgleich, auch NaN-Muster; keine Normalisierung).

## Abdeckung (covmess.sh math_core 2000 math math2 kal1)
- self_timing_kalman_filter_1d.rs: Regionen 72/72, Zeilen 37/37 = 100 %.
- kalman_filter_1d.rs: Regionen 64/64, Zeilen 46/46 = 100 %.
- kal1 allein deckt kalman_filter_1d.rs und update_at/new voll; update() (echte Uhr, via stre in math2), update_with_dt und Getter kommen aus math/math2.
- Keine Rest-Stelle (A/B/C-Liste leer).

## Gegenversuche (je eigener cargo build, vergleich kal1 2000; alle rot, danach git checkout)
1. `.max(1000)` -> `.max(1001)`: 1074 Abweichungen
2. `dt_ns > max_dt` -> `>=`: 149
3. `last_update_ns = now_ns` entfernt: 1169
4. `/ 1.0e9` -> `* 1.0e-9`: 1110
5. kalman_filter_1d.rs `dt3 / 2.0` -> `/ 2.5`: 1309
Nach Rueckname wieder 0.

## Offen / Hinweis
- `update()` (echte Uhr) zaehlt ab Prozessstart statt ab Boot (steady_clock-Epoche). Nur wirksam beim ersten Aufruf, wenn max_dt zwischen Prozess- und Bootzeit liegt. Der echte `update()` ist nur durch stre (var_accel=0, dt-unabhaengig) abgedeckt; ein bitgleicher Test dieser Epoche ist ohne Port-Aenderung nicht moeglich. Loesung bleibt wie in covc.md: im spaeteren Aufrufer `update_at(clock_gettime(CLOCK_MONOTONIC))` verwenden.
