#!/usr/bin/env python3
# SPDX-License-Identifier: GPL-2.0-or-later
# w13: Fehler je Planer gegen die EXAKTE Loesung desselben Modells (Referenz: engine_route::reward::referenz).
# Benutzt Felderzeugung und Eichung aus reward_vergleich.py (lokal, nicht im Repo) mit denselben 9 Klassen und festen Seeds.
#   Aufruf: reward_genau.py <drv_reward_cpp> <drv_reward_rust> [N=400] [Ausgabe.json] [Klassen,...] [Konfig,...]
import json, os, subprocess, sys, statistics as st
sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
_argv = sys.argv[:]
import reward_vergleich as rv   # liest ALT, NEU, N aus sys.argv
ALT, NEU, N = rv.ALT, rv.NEU, rv.N
AUS = _argv[4] if len(_argv) > 4 else None
NUR = _argv[5].split(',') if len(_argv) > 5 else None
KON = _argv[6].split(',') if len(_argv) > 6 else None

# Konfigurationen: name -> (Modus plane|ref|alt, OPT-Text, Hoehenstufe, Umgebung, Referenzschluessel)
# Referenzschluessel: Modell, gegen das der Fehler gemessen wird.
MOD_NEU = '0 0 0 0 0'          # exakt direkt delfin luft zeitexakt: Modell des neuen Planers (8 Nachbarn, Gitterweg, kein Delfin)
MOD_ALT = '0 1 1 1 0'          # Modell des alten Planers (Direktkante, Delfin, Luftlinie)
KONFIG = {
    'alt':         ('alt', None, None, {}, 'ref_alt'),
    'neu_w12':     ('plane', '0 0 0 0 0', 100.0, {}, 'ref_neu'),
    'neu_w12_25':  ('plane', '0 0 0 0 0', 25.0, {}, 'ref_neu'),
    'ref_neu':     ('ref', MOD_NEU, 100.0, {}, None),
    'ref_alt':     ('ref', MOD_ALT, 100.0, {}, None),
    'exakt_neu':   ('plane', '1 0 0 0 0', 100.0, {}, 'ref_neu'),
    'exakt_alt':   ('plane', '1 1 1 1 0', 100.0, {}, 'ref_alt'),
    # Hebel c/e/Reserve einzeln: Modellaenderung gegenueber M_neu (exakte Zeit je Modellvariante, Fehler = Zeitgewinn)
    'm_direkt':    ('ref', '0 1 0 0 0', 100.0, {}, 'ref_neu'),
    'm_delfin':    ('ref', '0 0 1 0 0', 100.0, {}, 'ref_neu'),
    'm_luft':      ('ref', '0 0 0 1 0', 100.0, {}, 'ref_neu'),
    # Klasse zeit: keine exakte Referenz moeglich; Naeherung = Stufenplaner D mit feinen Stufen (nur dort verwendet)
    'zeit_exakt':    ('plane', '0 0 0 0 1', 100.0, {}, 'ref_neu'),   # Hebel a: nur Klasse zeit
    'zeit_exakt_25': ('plane', '0 0 0 0 1', 25.0, {}, 'ref_neu'),
    'zeit_exakt_z30': ('plane', '0 0 0 0 1', 100.0, {'ZS': 30}, 'ref_neu'),
    'ref_zeit':    ('plane', '0 0 0 0 0', 10.0, {'ZS': 5}, None),
}
try:
    exec(open(os.path.join(os.path.dirname(os.path.abspath(__file__)), 'reward_genau_konfig.py')).read()) if os.path.exists(os.path.join(os.path.dirname(os.path.abspath(__file__)), 'reward_genau_konfig.py')) else None
except Exception as e:
    print('Konfig-Erweiterung fehlgeschlagen', e, file=sys.stderr)


def lies2(out):
    erg = {}; cur = None
    for l in out.split('\n'):
        w = l.split()
        if not w: continue
        if w[0] == 'E':
            cur = dict(found=int(w[2]) == 1, zeit=float(w[3]), exp=int(w[4]), n=int(w[5]), us=int(w[6]),
                       voll=(int(w[7]) == 1) if len(w) > 7 and w[7] != '#' else True, pfad=[])
            erg[int(w[1])] = cur
        elif w[0] == 'P' and cur is not None:
            cur['pfad'].append((float(w[1]), float(w[2]), float(w[3]), float(w[4])))
    return erg


def laufe(name, cs, cal, G, text):
    modus, opt, dh, env, _ = KONFIG[name]
    if modus == 'alt':
        return lies2(rv.lauf(ALT, text))
    kal = 'CAL %r %r %r %r\n' % (cal['fahrt'], cal['gleitzahl'], G, dh)
    e = dict(os.environ); e.update({k: str(v) for k, v in env.items()})
    eingabe = 'OPT %s\nMODUS %s\n' % (opt, 'ref' if modus == 'ref' else 'plane') + kal + text
    r = subprocess.run([NEU], input=eingabe, capture_output=True, text=True, timeout=36000, env=e)
    erg = lies2(r.stdout)
    if modus != 'ref':
        for e in erg.values(): e['voll'] = True   # Spalte 8 der Planerzeilen ist keine Vollstaendigkeitsangabe
    return erg


def stat(xs):
    if not xs: return dict(n=0)
    xs = sorted(xs)
    q = lambda p: xs[min(len(xs) - 1, int(p * (len(xs) - 1) + 0.5))]
    return dict(n=len(xs), mittel=st.mean(xs), median=q(0.5), p90=q(0.9), max=xs[-1], min=xs[0])


def fehler(erg, ref, G=None, feld=None):
    """Fehler eines Planers gegen die Referenz je Fall."""
    rel = []; verfehlt = 0; nur_planer = 0; beide = 0; refgesamt = 0; unvoll = 0; us = []
    aussen = 0
    for i, r in ref.items():
        e = erg.get(i)
        if e is None: continue
        if feld and any(not (-1e-6 <= x <= (feld[0] - 1) * G + 1e-6 and -1e-6 <= y <= (feld[1] - 1) * G + 1e-6) for x, y, _, _ in e['pfad']):
            aussen += 1; continue   # Pfad verlaesst das Feld (der alte Planer darf das, Modell kennt es nicht)
        if not r['voll']: unvoll += 1; continue
        us.append(e['us'])
        if r['found']:
            refgesamt += 1
            if e['found']:
                beide += 1; rel.append((e['zeit'] - r['zeit']) / r['zeit'] if r['zeit'] > 0 else 0.0)
            else: verfehlt += 1
        elif e['found']: nur_planer += 1
    return dict(rel=stat(rel), absrel=stat([abs(x) for x in rel]), lösbar=refgesamt, verfehlt=verfehlt, nur_planer=nur_planer, beide=beide,
                ref_unvollstaendig=unvoll, ausserhalb=aussen, us=stat(us))


def hauptlauf():
    cal = rv.eichung(); G = cal['gitter']
    res = {'eichung': cal, 'n': N, 'klassen': {}}
    namen = [k for k in KONFIG if (KON is None or k in KON or any(KONFIG[k][4] == x or x == KONFIG[k][4] for x in (KON or [])) or k in ('ref_neu', 'ref_alt', 'ref_zeit'))]
    for klasse in (NUR or rv.KLASSEN):
        cs = [rv.erzeuge(klasse, i, G) for i in range(N)]
        text = ''.join(rv.als_text(c, G) for c in cs)
        out = {}
        for n in namen:
            if klasse == 'zeit' and (KONFIG[n][0] == 'ref' or n.startswith('exakt')): continue
            if klasse != 'zeit' and (n == 'ref_zeit' or n.startswith('zeit_exakt')): continue
            out[n] = laufe(n, cs, cal, G, text)
            print('  %s %s fertig' % (klasse, n), file=sys.stderr)
        zeile = {}
        for n in namen:
            if n not in out: continue
            rk = KONFIG[n][4]
            if klasse == 'zeit' and rk: rk = 'ref_zeit'
            if rk and rk in out:
                zeile[n] = fehler(out[n], out[rk], G, (rv.NX, rv.NY))
        # Erfolgsvergleich alt/neu direkt ("neu findet jede Loesung, die alt findet")
        if 'alt' in out:
            for n in namen:
                if n in out and KONFIG[n][0] == 'plane':
                    nuralt = sum(1 for i, a in out['alt'].items() if a['found'] and not out[n][i]['found'])
                    zeile.setdefault(n, {})['nur_alt_findet'] = nuralt
        res['klassen'][klasse] = zeile
        res.setdefault('roh', {})[klasse] = {n: {str(i): (e['found'], e['zeit'], e['us']) for i, e in o.items()} for n, o in out.items()}
        print('Klasse %s fertig' % klasse, file=sys.stderr)
    if AUS: json.dump(res, open(AUS, 'w'))
    drucke(res)


def drucke(res):
    print('Eichung', res['eichung'], 'N', res['n'])
    for klasse, z in res['klassen'].items():
        print('\n== %s' % klasse)
        print('%-12s %8s %8s %8s %8s | %5s %7s %5s %5s | %9s %4s' % ('Planer', 'med%', 'p90%', 'max%', 'min%', 'loesb', 'verfehlt', 'nurP', 'nurAlt', 'us med', 'auss'))
        for n, x in z.items():
            if 'rel' not in x: continue
            a = x['absrel']; r = x['rel']
            print('%-12s %8.3f %8.3f %8.3f %8.3f | %5d %7d %5d %5s | %9s %4s' % (n, 100 * a.get('median', 0), 100 * a.get('p90', 0), 100 * a.get('max', 0), 100 * r.get('min', 0),
                  x['lösbar'], x['verfehlt'], x['nur_planer'], x.get('nur_alt_findet', '-'), x['us'].get('median'), x.get('ausserhalb')))


if __name__ == '__main__':
    hauptlauf()
