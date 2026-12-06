#!/usr/bin/env python3
# SPDX-License-Identifier: GPL-2.0-or-later
# Abstand eines Mutanten zur Toleranz (Welle tol1, Entwurf Abschnitt 5): Ausschlag je Feldregel in Einheiten der Grenze.
# Aufruf: abstand.py <id> <modul> <ein> <ref-binaer> <rs-binaer> <toleranz.tsv>
# Laeuft beide Treiber selbst (Arbeitsordner = vergleich/, wie mutant_messung.sh). Ausgabe:
#   <id>|<modul>|<feldregel>|<max_faktor>|<zeilen_ueber_grenze>       je Regel mit Ausschlag
#   ABSTAND <id>|<modul>|<bester_faktor>|<status>                      letzte Zeile
# Status: ok (>= 100 x Grenze oder in einem exakten Feld erkannt), WARNUNG (10 x ... < 100 x), FEHLER (< 10 x: die
# Toleranz verdeckt den Mutanten), keine (keine Abweichung, z. B. gleichwertiger Mutant).
# Rueckgabe 0 (Anzeige, kein Abbruchkriterium); 2 bei Schema-/Aufruffehler.
import os
import subprocess
import sys
import tempfile

HIER = os.path.dirname(os.path.abspath(__file__))
V = os.path.dirname(HIER)
sys.path.insert(0, V)
import toleranz as T  # noqa: E402


def bewerte(E):
    """Ergebnis von toleranz.auswerten -> {'faktor', 'status', 'felder'}"""
    felder = {k: f for k, f in E.felder.items()}
    best = max([f['max_verh'] for f in felder.values()], default=0.0)
    if E.exakt_zeilen > 0:
        best = float('inf')
    if best == 0.0 and E.hart == 0 and E.tol_zeilen == 0 and not felder:
        status = 'keine'
    elif best >= 100:
        status = 'ok'
    elif best >= 10:
        status = 'WARNUNG'
    else:
        status = 'FEHLER'
    return {'faktor': best, 'status': status, 'felder': felder}


def fmt(x):
    return 'inf' if x == float('inf') else '%.4g' % x


def lauf(binaer, ein):
    with tempfile.TemporaryDirectory(dir=os.environ.get('VGL_TMP') or None) as d:
        r = subprocess.run([binaer], stdin=open(ein, 'rb'), stdout=subprocess.PIPE, stderr=subprocess.DEVNULL,
                           cwd=V, env=dict(os.environ, TMPDIR=d), timeout=int(os.environ.get('ABSTAND_ZEIT', '1800')))
    z = r.stdout.decode('utf-8', 'surrogateescape').split('\n')
    if z and z[-1] == '':
        z.pop()
    return z


def main(argv):
    if len(argv) != 7:
        print('Aufruf: abstand.py id modul ein ref-binaer rs-binaer toleranz.tsv', file=sys.stderr)
        return 2
    i, m, ein, rb, sb, tsv = argv[1:]
    try:
        regeln = T.lade_schema(tsv)
        eing = T.lies(ein)
        E = T.auswerten(eing, lauf(rb, ein), lauf(sb, ein), regeln)
    except (T.Konfig, OSError, subprocess.SubprocessError) as ex:
        print('FEHLER abstand: %s' % ex, file=sys.stderr)
        return 2
    b = bewerte(E)
    for k, f in sorted(b['felder'].items()):
        print('%s|%s|%s|%s|%d' % (i, m, k, fmt(f['max_verh']), f['ueber']))
    if E.exakt_zeilen:
        print('%s|%s|(exakte Felder/Format)|inf|%d' % (i, m, E.exakt_zeilen))
    print('ABSTAND %s|%s|%s|%s' % (i, m, fmt(b['faktor']), b['status']))
    return 0


if __name__ == '__main__':
    sys.exit(main(sys.argv))
