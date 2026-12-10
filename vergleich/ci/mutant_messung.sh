#!/bin/bash
# Misst EINEN Mutanten gegen die C++-Referenz und prueft die Erwartung (CI gegenversuch.yml, Schritt Messung).
# Aufruf: mutant_messung.sh <id> <modul> <rot|gleich> <baustatus> [anzahl]
#   baustatus aus dem Bau-Job: gebaut | BINAERGLEICH | PATCH | BAUFEHLER | NICHT_GEBAUT | KEIN_BAU
# Umgebung: REF_DIR (C++-Treiber), RS_DIR (Ordner mit dem MUTIERTEN drv_<modul>), EIN_DIR (Eingaben des Basislaufs),
#           VGL_TMP, ERG_DIR, HINWEIS (optional, Text aus dem Bau-Job)
# Schreibt ${ERG_DIR:-.}/<id>.txt:  id|modul|abweichungen|erwartung|ok oder FEHLER|hinweis[|abstand (nur mit toleranz/<modul>.tsv)]     Rueckgabe 1, wenn Erwartung verletzt.
# Grundwert = erwartet_android.txt (sonst 0). "rot" ist erfuellt, wenn die Zahl vom Grundwert abweicht oder der Mutant
# im Vorlauf abbricht (Absturz, Zeitgrenze); "gleich" nur, wenn die Zahl genau der Grundwert bleibt.
# Fehlt das Binaer, fehlen die Eingaben oder liefert der Vergleich keine SUMME, ist das Ergebnis immer FEHLER (nie "erkannt").
set -u
ID=$1; M=$2; ERW=$3; BAU=$4; N=${5:-2000}; V=$(cd "$(dirname "$0")/.." && pwd); E=${ERG_DIR:-.}; mkdir -p "$E"; L=$E/$ID.log
g=$(awk -v m="$M" '$1==m{print $2}' "$V/ci/erwartet_android.txt"); g=${g:-0}
hin=${HINWEIS:-}; abw="-"; ok=FEHLER; ab=""
case "$BAU" in
  gebaut)
    EIN=${EIN_DIR:-}/ein_$M.txt; P=$(mktemp -d "${VGL_TMP:-/tmp}/vor.XXXXXX") || P=""
    if [ -z "$P" ]; then hin="kein Arbeitsordner (VGL_TMP). $hin"
    elif [ ! -x "$RS_DIR/drv_$M" ]; then hin="mutiertes Binaer drv_$M fehlt. $hin"
    elif [ ! -s "$EIN" ]; then hin="Eingaben des Grundlaufs fehlen ($EIN). $hin"
    else
      # Vorlauf nur mit dem Mutanten: ein Abbruch hier stammt sicher vom Mutanten (der Grundlauf lief mit denselben Eingaben durch)
      (cd "$V" && { ulimit -v "${MESS_SPEICHER_KB:-14000000}" 2>/dev/null || true; } && TMPDIR=$P timeout "${MESS_ZEIT:-30m}" "$RS_DIR/drv_$M" < "$EIN" > /dev/null 2> "$P/err"); rc=$?
      if [ $rc != 0 ]; then
        [ $rc = 124 ] && abw="Zeitgrenze" || abw="Absturz($rc)"; tail -3 "$P/err" | cut -c1-300 | sed 's/^/LOG: /'
        [ "$ERW" = rot ] && ok=ok || hin="$hin Mutant bricht ab, erwartet war gleich"
      else
        timeout "${MESS_ZEIT:-30m}" "$V/vergleich.sh" "$M" "$N" > "$L" 2>&1
        z=$(grep 'SUMME' "$L" | tail -1 | grep -oE '[0-9]+' | head -1)
        if [ -z "$z" ]; then hin="Vergleich ohne Ergebnis (kein Fehler des Mutanten, Lauf pruefen). $hin"; tail -8 "$L" | cut -c1-300 | sed 's/^/LOG: /'
        else abw=$z
          if [ "$ERW" = rot ]; then [ "$z" != "$g" ] && ok=ok || hin="$hin TESTLUECKE: Mutant wird nicht erkannt (Grundwert $g)"
          else [ "$z" = "$g" ] && ok=ok || hin="$hin nicht gleichwertig (Grundwert $g)"; fi
          grep -A2 '^ABWEICHUNG' "$L" | head -9 | cut -c1-300
          # tol1: Abstand des Mutanten zur Toleranz (nur mit Schema toleranz/<modul>.tsv; ohne Schema bleibt alles wie vorher)
          if [ -s "$V/toleranz/$M.tsv" ]; then
            ab=$(timeout "${MESS_ZEIT:-30m}" python3 "$V/ci/abstand.py" "$ID" "$M" "$EIN" "${REF_DIR:-$V/../ref}/drv_$M" "$RS_DIR/drv_$M" "$V/toleranz/$M.tsv" 2>&1 | tee -a "$L" | grep '^ABSTAND' | tail -1 | sed 's/^ABSTAND [^|]*|[^|]*|//' | tr '|' ' ')
            [ -n "$ab" ] || ab="ohne Ergebnis"
            echo "Abstand zur Toleranz (Faktor Status): $ab"
          fi
        fi
      fi
    fi; [ -n "$P" ] && [ -d "$P" ] && { find "$P" -mindepth 1 -delete; rmdir "$P"; };;
  BINAERGLEICH) abw=$g; ok=ok; hin="$hin Binaer gleich dem unmutierten Bau, nicht gemessen";;
  PATCH) hin="Patch laesst sich nicht anwenden. $hin";;
  BAUFEHLER) hin="Mutant uebersetzt nicht. $hin";;
  NICHT_GEBAUT) hin="Mutant nicht gebaut: Binaer gleich dem unmutierten Bau. $hin";;
  *) hin="kein Ergebnis aus dem Bau-Job ($BAU). $hin";;
esac
hin=$(echo "$hin" | tr '|\n' '/ ' | sed 's/^ *//;s/ *$//' | cut -c1-200)
echo "$ID|$M|$abw|$ERW|$ok|$hin${ab:+|$ab}" > "$E/$ID.txt"
echo "$ID ($M): Abweichungen $abw, erwartet $ERW -> $ok ${hin:+($hin)}"
[ "$ok" = ok ]
