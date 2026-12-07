# Gegenversuche (Mutanten) auf GitHub statt lokal

Ein Gegenversuch baut absichtlich einen Fehler in den Rust-Port ein. Der Vergleich gegen die C++-Referenz muss ihn
finden (rot), sonst ist das eine Testlücke. Bisher lief das lokal mit `vergleich/gegenversuch.sh` (Bau + Messung je
Mutant auf dem eigenen Rechner). Ab jetzt: Mutant als Patch ablegen, pushen, GitHub rechnet
(`.github/workflows/gegenversuch.yml`). Lokal wird dafür nichts mehr gebaut oder gemessen.

## Ablage

    vergleich/mutanten/<welle>/<name>.patch     ein Mutant = ein Patch
    vergleich/mutanten/<welle>/erwartung.txt    eine Zeile je Mutant

`<welle>` = Name der Welle (z. B. `k2d`), `<name>` frei; beide nur Buchstaben, Ziffern, `_ . -`.

`erwartung.txt`:

    # Kommentar
    <name> <modul> rot
    <name> <modul> gleich <Begründung, Pflicht>

- `<modul>` = Vergleichsmodul wie bei `vergleich.sh <modul>` (es gibt `vergleich/gen_<modul>.py` und das Rust-Binär
  `drv_<modul>`). Gebaut wird je Mutant nur dieses eine Binär.
- `rot` = der Mutant muss erkannt werden: Zahl der abweichenden Zeilen ungleich Grundwert (0), oder der mutierte
  Treiber bricht ab. Bleibt die Zahl beim Grundwert, wird der Auftrag rot mit „TESTLUECKE“ - dann Test erweitern.
- `gleich` = begründet gleichwertiger Mutant: die Zahl muss beim Grundwert bleiben. Die Begründung steht in der Zeile.
- Jede `.patch`-Datei braucht ihre Zeile und umgekehrt, sonst bricht der Lauf sofort ab.

## Patch erzeugen (ohne Bau)

    # Fehler in die Rust-Datei eintragen, dann vom Wurzelordner aus:
    git diff -- <crate>/src/<datei>.rs > vergleich/mutanten/<welle>/<name>.patch
    git checkout -- <crate>/src/<datei>.rs
    git apply --check vergleich/mutanten/<welle>/<name>.patch     # muss still durchlaufen

- Der Patch gilt gegen den Stand des Zweigs, der gepusht wird. Ändert sich die Stelle später, Patch neu erzeugen.
- Ein Mutant = eine Änderung. Nur Rust-Quellen des Ports ändern (keine Treiber, Erzeuger oder Skripte unter
  `vergleich/`; die Messung läuft ohnehin in einem frischen, ungepatchten Auschecken).
- Der Mutant muss übersetzen; ein Übersetzungsfehler macht den Auftrag rot („BAUFEHLER“).
- Dateien mit O2-Block: Der öffentliche Stand enthält diese Blöcke nicht. Ein Patch darf weder im Block liegen noch
  Zeilen daraus als Umgebung enthalten (sonst passt er öffentlich nicht oder trägt Gesperrtes hinaus). Solche Mutanten
  bleiben lokal (`vergleich/gegenversuch.sh`).

## Auslösen und lesen

- Push auf `welle/**`, der etwas unter `vergleich/mutanten/` ändert: es laufen die Ordner, die der Push geändert hat.
- Von Hand: Actions → „Gegenversuch (Mutanten)“ → Run workflow, Eingaben `welle` (Ordner, leer = alle) und `anzahl`
  (Fälle je Modul, Vorgabe 2000).
- Ergebnis: Tabelle `Mutant | Modul | Abweichungen | Erwartung | ok | Hinweis` in der Zusammenfassung des Laufs.
  Der Lauf ist nur grün, wenn jede Erwartung erfüllt ist.

| Meldung | Bedeutung | Was tun |
|---|---|---|
| TESTLUECKE | `rot` erwartet, Mutant nicht erkannt | Erzeuger/Treiber erweitern, bis der Mutant rot wird |
| nicht gleichwertig | `gleich` erwartet, aber Abweichungen | Begründung war falsch: Zeile auf `rot` oder Mutant streichen |
| Mutant nicht gebaut | Binär gleich dem unmutierten (Prüfsumme) | Patch trifft keinen Code dieses Binärs: Modul oder Stelle prüfen |
| Patch lässt sich nicht anwenden | `git apply --check` scheitert | Patch gegen den aktuellen Zweigstand neu erzeugen |
| BAUFEHLER | Mutant übersetzt nicht | Patch berichtigen |

## Ablauf und Maßstab

1. `bau` (ubuntu-latest): C++-Referenz und Rust unmutiert, beides statisch für Android arm64 (NDK, wie `android.yml`);
   das Rust-`target` geht in den Zwischenspeicher.
2. `basis` (ubuntu-24.04-arm): unmutierte Messung je beteiligtem Modul muss den Grundwert liefern
   (`vergleich/ci/erwartet_android.txt`, sonst 0); die Eingaben gehen als Artefakt an alle Mutanten.
3. `mutant` (ubuntu-latest, je Mutant, bis 16 gleichzeitig): `target` nur lesend zurückholen, `git apply`,
   `cargo build --release -p <crate> --bin drv_<modul>`, Prüfsumme gegen das unmutierte Binär.
4. `messung` (ubuntu-24.04-arm, je Mutant): `vergleich/ci/mutant_messung.sh` gegen die Referenz, Erwartung prüfen.
5. `auswertung`: Tabelle.

Maßstab ist die Android-Referenz (bionic, `-DANDROID`), nicht die Mac-Referenz: im Port sind die Zweige
`cfg!(target_os = "android")` aktiv, `nmea` läuft mit `NMEA_ANDROID=1`. Ein Mutant, der nur einen Mac-Zweig trifft,
ist hier nicht messbar („Mutant nicht gebaut“ oder Testlücke) und bleibt lokal.

Beispiel: `vergleich/mutanten/beispiel/` (zwei Mutanten in `math_core`, Modul `math`, beide `rot`).
