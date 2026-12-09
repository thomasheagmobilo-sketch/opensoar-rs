# Toleranzen C++/Rust (Welle tol1, Stand 06.12.2026)

Seit dem 06.12.2026 darf der Rust-Port eigene schnellste Wege gehen (FMA, SIMD, Tabellen) und wird gegen die C++-Referenz
**mit Toleranz** geprüft, nicht mehr nur bitgleich. Dieses Dokument ist die Quelle der Festlegungen. Werkzeug:
`vergleich/toleranz.py` (Vergleicher), `vergleich/ci/abstand.py` (Mutant-Abstand), Selbsttests `vergleich/toleranz_test.py`.

## Festlegungen (Eigentümer, 06.12.2026)

**EXAKT bleiben immer** (kein Schema-Eintrag erlaubt, nur `exakt`):
Luftraum-Treffer und -Warnungen, Geländewarnung, „Wendepunkt erreicht“, Wertung, IGC-Ausgaben, Gerätetreiber-Ausgaben.

**Grenzen (fachliche Obergrenzen, nur Obergrenzen; gemessen wird später, Eintrag in der Tabelle unten):**

| Größe | Grenze | Art im Schema |
|---|---|---|
| Höhe | 1 cm | `abs 0.01` (m) |
| Position | 1 mm | `abs 0.001` (m) |
| Zeit | 1 ms | `abs 0.001` (s) |
| Geschwindigkeit | 1 mm/s | `abs 0.001` (m/s) |
| Mathe-Kerne (sin/cos/atan2/sqrt …) | höchstens 4 ULP | `ulp 4` |
| Pixel | ±1, nur mit Grenzfeld | `pix 1` mit `grenzfeld <feld>@<eps>` |

Diskrete Kippfelder (Pixel, Index, Bool) dürfen nur kippen, wenn der Treiber den Grenzabstand mitliefert (`grenzfeld`) und dieser
innerhalb von ε liegt; zusätzlich Kippquote höchstens 1 % der Zeilen eines Typs, sonst hart. Feste Grenzfälle der Generatoren
(Typ `grenz`) bleiben `exakt`.

## Regel für Änderungen

**Jede Änderung an `vergleich/toleranz/*.tsv` (neue Datei, neue Zeile, größere Grenze, neue Art) braucht
(1) einen Eintrag in der Tabelle unten und (2) die Zustimmung von Eigentümer.** Ohne beides nicht committen. Eine tsv-Datei gilt
nur für ein Modul; ohne `toleranz/<modul>.tsv` läuft unverändert der bitgleiche awk-Vergleich. Abnahme jeder tsv: alle
vorhandenen Mutanten des Moduls laufen weiter und bleiben rot (`gegenversuch.yml`, Spalte „Abstand“: WARNUNG unter 100×
Grenze, FEHLER unter 10×).

## Schema `vergleich/toleranz/<modul>.tsv`

Spalten (Leerraum, `-` = leer, Begründung = Rest der Zeile, **Pflicht**):
`typ feld art grenze einheit grenzfeld kodierung begruendung`

- `typ`: erstes Wort der Eingabezeile oder `*`. `feld`: `*`, `k`, `a..b` (Token ab 1), `s*.k`/`s*.a..b` (jeder `;`-Schritt),
  `sN.k`, `end.k` (letzter Schritt). `;` zählt nicht als Token; Abschnitt 0 ist der Kopf vor dem ersten `;`.
- `art`: `exakt` | `ulp` | `abs` | `rel` (|Δ| ≤ g·max(|a|,|b|)) | `drift` (`g_schritt:g_gesamt`, Hüllkurve
  min(g_schritt·√k, g_gesamt), k = Schrittnummer) | `pix`.
- `grenzfeld` (nur `pix`, Pflicht): `<Feldindex>@<eps>`: Kippen nur, wenn |Wert dieses Feldes (Referenzzeile)| ≤ eps.
- `kodierung`: `f64` (16 Hex), `f32` (8 Hex), `int`, `enum`, `text`, `-` (Standard je Art).
- Vorrang: konkretes `typ` vor `*`, dann Einzelfeld/Schrittfeld vor Bereich vor `*`. Standard ohne Eintrag: `exakt`.
- NaN auf beiden Seiten = gleich; NaN einseitig, Inf (nur exakt) und Formatbruch (Token passt nicht zur Kodierung),
  ungleiche Tokenzahl oder Strukturbruch (`;`) = hart. ±0: `abs`/`rel` erlauben, `exakt` nicht, `ulp` zählt Abstand 1.
- Textgleiche Zeilen werden nicht weiter geprüft (SUMME identisch zum alten Weg).

Ausgabe: `ABWEICHUNG`-Blöcke (höchstens 3 je Typ, mit Grund), `SUMME Abweichungen: <harte Zeilen + Kippquoten>`,
`TOLERIERT: <Zeilen>`, `STAT typ feld art n>0 max p50 p99 p99.9 grenze ausnutzung%`, `WARNUNG` bei Ausnutzung > 50 %.

## Tabelle der Toleranz-Dateien

| Modul | Datei | Zeile (Größe, Grenze, Einheit) | Gemessen p99.9 | Datum | Commit | Zustimmung Eigentümer |
|---|---|---|---|---|---|---|
| (noch keine; tol1 liefert nur das Werkzeug) | | | | | | |

## Offen (nicht Teil von tol1)

- Hash-Ausgaben (terrain, topo, k1_wind, vlimi, profile, weather) müssen vor einer Lockerung durch Werte ersetzt werden.
- Invarianten auf der Rust-Seite allein (Windbetrag ≥ 0, Kovarianz positiv semidefinit, Zeit monoton).
- Pflicht-Mutant je toleriertem Feld automatisch erzeugen (`mutanten_plan.py`).
