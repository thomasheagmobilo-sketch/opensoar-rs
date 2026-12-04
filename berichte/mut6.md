# mut6: Sicherheitshoehe und weitere Konfigurationswerte jenseits des UI-Bereichs (04.12.2026)

Anlass: Widerleger mut4/mut5 widerlegte die Aequivalenzbehauptung fuer route_planner.rs:149 (`set_config` in update_polar). `initialise` liest die Sicherheitshoehe (route_polars.rs:64, Original RoutePolars.cpp:35). Profile/RouteProfile.cpp laedt `safety_height_terrain` (double) per ProfileMap::Get ohne Bereichspruefung; das UI begrenzt nur auf 0..1000.

## Neue Faelle (vergleich/gen_route.py, Block "mut6" am Ende, eigener Zufallsstrom)
- Die ersten 30556 Zeilen (N=2000) sind byteweise unveraendert, belegt per cmp gegen die Ausgabe vor der Aenderung. Gesamt jetzt 33225 Zeilen.
- 1400 Szenenzeilen (troute, aroute, reach, troute2, aroute2, rpolars, areach). Die Sicherheitshoehe stammt aus: 0, 1, 999, 1000, 1001, 10000, -1, -100, -500, -1000, -5000, +-1e5, +-1e9, -0.0, 1e-9, 5e-324, +-1e300, +-0.5, 250.5, Zufall -1500..1500. In 3 % der Zeilen NaN, +Inf, -Inf.
- Typ im Original: double (Config.hpp:34). Daher Gleitkomma. NaN/Inf sind ueber ParseDouble (strtod) aus dem Profil erreichbar und wurden deshalb aufgenommen.
- Auf 30 % der Zeilen zusaetzlich MC und MC der Sicherheitspolare 0..50, auf 10 % bugs 0.2..0.99 und ballast 1.5..5. Der Planungsmodus kommt aus der bestehenden Streuung.
- 300 rpolarx-Zeilen mit Polarkoeffizienten weit jenseits der Handelspolaren (a 1e-9..10, b -1e-6..-100, c 1e-6..1000) und Windbetrag bis 400.
- Negatives MC (auch der Sicherheitspolare) ist ausgeschlossen: Das Original bricht dort ab (GlidePolar.cpp:176 `assert(mc >= 0)`, ref/drv_route hat Assertions). Auch bugs <= 0 und ballast < 0 sind Vorbedingungs-Asserts (GlidePolar.cpp:41/73/79).

## Portfehler gefunden und behoben
Erstlauf: 21 Abweichungen, nur bei Sicherheitshoehe <= -2^31 (-1e300, -Inf, -2147483648, -2147483649, -1e10). Ursache: route_polars.rs `intersection` rechnete `(origin.altitude as i32).wrapping_sub(safety)` (int-Arithmetik). Im Original ist `AGeoPoint::altitude` ein double (GeoPoint.hpp:276), also `double - int = double` und erst danach die Umwandlung nach int (RoutePolars.cpp:210). Folgen: bei Saettigung (INT_MIN) lieferte der Port gewrappte Werte statt INT_MAX, und bei nicht ganzzahligen Hoehen kuerzt der Port vorher. Die Korrektur steht in route_polars.rs, jetzt `(origin.altitude - safety as f64) as i32`; Rust `as i32` saettigt wie fcvtzs auf arm64 (NaN gibt 0). Danach: 0 Abweichungen.
- Eine erste Vermutung (max(0, x - s) im Original durch LLVM umgeformt) war falsch. Das Disassembly von RoutePolars::Initialise zeigt eine normale max-Folge. Die Umformung wurde zurueckgenommen.
- Einschraenkung: nicht ganzzahlige Hoehen sind im Treiber nicht erzeugbar (Hoehen sind int im Eingabeformat). Die Korrektur ist am Quelltext belegt, nicht per Messung.
- Das Verhalten bei |Sicherheitshoehe| >= 2^31 ist im Original formal Undefined Behavior (double->int ausserhalb des Bereichs). Der Vergleich gilt fuer die arm64-Uebersetzung der Referenz. Dazu passt die Saettigung.

## Gegenversuch route_planner.rs:149
Zeile geloescht, `cargo build --release -q --bin drv_route`: 17 Abweichungen (troute 7, aroute 1, aroute2 3, troute2 5, areach 1). Danach zurueckgebaut, `git diff` der Datei leer, neu gebaut, `vergleich.sh route 2000` = 0. Die Mutante ist getoetet und keine Aequivalenz. Die mut4-Begruendung "initialise nutzt config nicht" war falsch.

## Mutanten-Neulauf (gleiche Seeds wie mut4: 11 route_planner.rs, 12 airspace_route.rs; je 32 Mutanten)
| Lauf | vorher ueberlebt | jetzt ueberlebt |
|---|---|---|
| route_planner.rs (Seed 11) | 9 | 4 (:189, :254 Argument, :254 `if false &&`, :137) |
| airspace_route.rs (Seed 12) | 3 | 1 (:223) |

Neu rot: :149, :403 (max zu min), :135, :140, :90 und :298. Nichts ist umgekippt. Alle 5 verbleibenden Ueberlebenden sind schon in mut4/mut5 belegt aequivalent oder unwirksam (:189 toter Rueckgabewert, :254 beide Varianten, :223, :137). mut5.py (7 Mutanten): :90 73, :135 343, :140 405, :298 1, :403 22 Abweichungen (rot); :137 und :254 `if false &&` 0 (wie vorher, nach Beleg aequivalent). Der Rueckbau war leer. Der Mutantenlauf nutzte den Generator vor dem rpolarx-Zusatzblock (der Block betrifft nur rpolarx).

## Andere Konfigurationswerte im Treiber
- `mode`, `reach_calc_mode`, `reach_polar_mode`: Im Original per GetEnum ohne Bereichspruefung (Profile/Map.hpp:161, Umwandlung int nach uint8-Enum). Werte ausserhalb 0..3 / 0..2 / 0..1 sind per Profil moeglich. Der Rust-Port hat geschlossene Enums, und der Treiber bildet Fremdwerte per `_ =>` auf einen benannten Wert ab (drv_route.rs:134-149), die C++-Seite kennt sie als unbenannte uint8-Werte. Ein Vergleich waere nur ein Test der Treiberabbildung und wurde nicht aufgenommen. Das ist offen. Eine echte Pruefung braeuchte einen Profil-Lader mit Bereichsklemmung oder offene Enums im Port.
- MC/Sicherheits-MC, bugs, ballast, Windbetrag und Polarkoeffizienten: oben abgedeckt, bitgleich. Die Gleitzahl ist im Treiber die feste Referenzpolare (0.00157, -0.0734, 1.48), ueber rpolarx variiert.
- Hoehen-Eingaben (oa, da, hm, hceil) liegen im Generator bereits bei -2800..5000.

## mac_gesamt
`mac_gesamt.sh` (Log /Volumes/Arbeit/bau/mut6_gesamt.log): 29 SUMME-Zeilen, alle 0 ausser basis_core 1690, dann FERTIG.
