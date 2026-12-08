#!/usr/bin/env python3
# SPDX-License-Identifier: GPL-2.0-or-later
# Toleranz-Vergleicher C++ gegen Rust (Welle tol1, Entwurf /Volumes/Arbeit/bau/tmp/toleranz_entwurf.md, Abschnitte 1-3).
# Aufruf: toleranz.py <ein> <ref> <rs> <toleranz/modul.tsv>
# Nur Standardbibliothek. Gedacht fuer vergleich.sh, das dieses Werkzeug NUR aufruft, wenn toleranz/<modul>.tsv existiert.
#
# Schema (eine Zeile je Regel, Spalten durch Leerraum getrennt, "-" = leer, Begruendung = Rest der Zeile, PFLICHT):
#   typ  feld  art  grenze  einheit  grenzfeld  kodierung  begruendung
#   typ       erstes Wort der Eingabezeile oder * (alle)
#   feld      * | k | a..b | s*.k | s*.a..b | sN.k | end.k    (k = Token ab 1; ";" trennt Schritte, Abschnitt 0 = Kopf vor dem ersten ";")
#   art       exakt | ulp | abs | rel | drift | pix
#   grenze    Zahl; drift: g_schritt:g_gesamt (Huellkurve min(g_schritt*sqrt(k), g_gesamt), k = Schrittnummer)
#   grenzfeld nur pix, Pflicht: <feldindex>@<eps>  (Kippen nur erlaubt, wenn |Wert in Referenzzeile| <= eps)
#   kodierung f64 (16 Hex) | f32 (8 Hex) | int | enum | text | -  (- = f64 fuer ulp/abs/rel/drift, int fuer pix, text fuer exakt)
# Regel-Vorrang: konkretes typ vor *, dann spezifischeres feld (Einzelfeld/Schritt-Feld vor Bereich vor *).
# Zwei Regeln gleicher Spezifitaet fuer dieselbe Kombination = Konfigurationsfehler (Abbruch Rueckgabe 2).
# Kein Eintrag = exakt (Bit/Text gleich). NaN: beidseitig NaN = gleich (Bits egal). Inf: nur exakt. +0/-0: abs/rel lassen sie zu,
# exakt nicht, ulp zaehlt sie als Abstand 1. Ungleiche Tokenzahl/Strukturbruch/Formatbruch = hart.
# Zeilen, die als Text gleich sind, werden nicht weiter geprueft (SUMME-Gleichheit zum alten awk-Weg).
import math
import re
import struct
import sys

HEX64 = re.compile(r'^[0-9a-f]{16}$')
HEX32 = re.compile(r'^[0-9a-f]{8}$')
INT = re.compile(r'^-?[0-9]+$')
ARTEN = ('exakt', 'ulp', 'abs', 'rel', 'drift', 'pix')
KODS = ('f64', 'f32', 'int', 'enum', 'text')


class Konfig(Exception):
    pass


# ---------------------------------------------------------------- Schema
class Regel:
    def __init__(self, typ, feld, art, grenze, einheit, grenzfeld, kod, grund, ort):
        if art not in ARTEN:
            raise Konfig('%s: unbekannte Art %r' % (ort, art))
        self.typ, self.feldtext, self.art, self.einheit, self.grund = typ, feld, art, einheit, grund
        if kod == '-':
            kod = {'exakt': 'text', 'pix': 'int'}.get(art, 'f64')
        if kod not in KODS:
            raise Konfig('%s: unbekannte Kodierung %r' % (ort, kod))
        if art in ('ulp',) and kod not in ('f64', 'f32'):
            raise Konfig('%s: ulp braucht f64 oder f32' % ort)
        if art in ('abs', 'rel', 'drift') and kod not in ('f64', 'f32', 'int'):
            raise Konfig('%s: %s braucht f64, f32 oder int' % (ort, art))
        if art == 'pix' and kod != 'int':
            raise Konfig('%s: pix braucht int' % ort)
        self.kod = kod
        self.gesamt = None
        try:
            if art == 'drift':
                g = grenze.split(':')
                self.grenze = float(g[0])
                self.gesamt = float(g[1]) if len(g) > 1 else float('inf')
            elif art == 'exakt':
                self.grenze = 0.0
            else:
                self.grenze = float(grenze)
        except ValueError:
            raise Konfig('%s: Grenze %r keine Zahl' % (ort, grenze))
        if art != 'exakt' and not self.grenze >= 0:
            raise Konfig('%s: Grenze muss >= 0 sein' % ort)
        self.gf = None
        if art == 'pix':
            m = re.match(r'^(\d+)@([0-9.eE+-]+)$', grenzfeld)
            if not m:
                raise Konfig('%s: pix braucht grenzfeld <feldindex>@<eps>, steht %r' % (ort, grenzfeld))
            self.gf = (int(m.group(1)), float(m.group(2)))
        elif grenzfeld != '-':
            raise Konfig('%s: grenzfeld nur bei pix' % ort)
        self.feld = parse_feld(feld, ort)
        self.rang = self.feld[0]
        self.schluessel = '%s %s %s' % (typ, feld, art)

    def trifft(self, g, sec, k, last):
        """g = Token-Index ab 1 (ohne ';'), sec = Abschnitt (0 Kopf), k = Index im Abschnitt, last = letzter Abschnitt."""
        kind, a, b, c = self.feld[1]
        if kind == '*':
            return True
        if kind == 'g':
            return a <= g <= b
        if sec < 1:
            return False
        if kind == 's*':
            return a <= k <= b
        if kind == 'sN':
            return sec == c and a <= k <= b
        if kind == 'end':
            return sec == last and a <= k <= b
        return False


def parse_feld(t, ort):
    def rng(x):
        m = re.match(r'^(\d+)(?:\.\.(\d+))?$', x)
        if not m:
            raise Konfig('%s: Feld %r nicht lesbar' % (ort, t))
        a = int(m.group(1)); b = int(m.group(2)) if m.group(2) else a
        if b < a or a < 1:
            raise Konfig('%s: Feld %r: Bereich ungueltig' % (ort, t))
        return a, b, m.group(2) is not None
    if t == '*':
        return (0, ('*', 0, 0, 0))
    m = re.match(r'^(s\*|s(\d+)|end)\.(.+)$', t)
    if m:
        a, b, _ = rng(m.group(3))
        if m.group(1) == 's*':
            return (2, ('s*', a, b, 0))
        if m.group(1) == 'end':
            return (3, ('end', a, b, 0))
        return (3, ('sN', a, b, int(m.group(2))))
    a, b, istbereich = rng(t)
    return (1 if istbereich else 2, ('g', a, b, 0))


def lade_schema(pfad):
    regeln = []
    with open(pfad, encoding='utf-8') as f:
        for n, zeile in enumerate(f, 1):
            z = zeile.strip()
            if not z or z.startswith('#'):
                continue
            sp = re.split(r'\s+', z, maxsplit=7)
            ort = '%s:%d' % (pfad, n)
            if len(sp) < 8 or not sp[7].strip():
                raise Konfig('%s: 8 Spalten noetig (typ feld art grenze einheit grenzfeld kodierung begruendung), Begruendung ist Pflicht' % ort)
            regeln.append(Regel(*sp[:7], sp[7].strip(), ort))
    seen = {}
    for r in regeln:
        k = (r.typ, r.feldtext)
        if k in seen:
            raise Konfig('doppelte Regel fuer typ %s feld %s' % k)
        seen[k] = r
    return regeln


# ---------------------------------------------------------------- Zerlegen
def zerlege(zeile):
    """-> Liste (token, sec, k, g); ';' erscheint als Token ';' mit g=0. Rueckgabe (tokens, letzter_abschnitt)."""
    out = []
    sec = k = g = 0
    for t in zeile.replace(';', ' ; ').split():
        if t == ';':
            sec += 1; k = 0
            out.append((';', sec, 0, 0))
            continue
        k += 1; g += 1
        out.append((t, sec, k, g))
    return out, sec


def f_wert(tok, kod):
    if kod == 'f64':
        if not HEX64.match(tok):
            return None
        return struct.unpack('>d', bytes.fromhex(tok))[0], int(tok, 16), 64
    if kod == 'f32':
        if not HEX32.match(tok):
            return None
        return struct.unpack('>f', bytes.fromhex(tok))[0], int(tok, 16), 32
    if kod == 'int':
        if not INT.match(tok):
            return None
        return float(int(tok)), int(tok), 0
    return None


def ordnung(bits, breite):
    m = (1 << (breite - 1)) - 1
    return -(bits & m) - 1 if bits >> (breite - 1) else bits


# ---------------------------------------------------------------- Vergleich eines Tokens
def vergleiche(r, a, b, sec, kz, refzeile_tokens):
    """a = Referenzwert (C++), b = Rust. Rueckgabe (status, mass, verhaeltnis, text, kipp)
    status: 'gleich' | 'tol' | 'hart'; mass = Abweichung in der Einheit der Art; verhaeltnis = mass/Grenze."""
    if a == b:
        return 'gleich', 0.0, 0.0, '', False
    if r is None or r.art == 'exakt':
        return 'hart', None, None, 'exakt: %s != %s' % (a, b), False
    if r.art == 'pix':
        if not (INT.match(a) and INT.match(b)):
            return 'hart', None, None, 'Formatbruch (int erwartet): %s / %s' % (a, b), False
        d = abs(int(a) - int(b))
        if d > r.grenze:
            return 'hart', d, d / max(r.grenze, 1e-300), 'pix: Ausschlag %d > %g' % (d, r.grenze), False
        idx, eps = r.gf
        gt = refzeile_tokens.get(idx)
        gv = None
        if gt is not None:
            w = f_wert(gt, 'f64')
            if w is not None:
                gv = w[0]
            else:
                try:
                    gv = float(gt)
                except ValueError:
                    gv = None
        if gv is None or not abs(gv) <= eps:   # NaN: Vergleich ist falsch -> hart
            return 'hart', d, d / max(r.grenze, 1e-300), 'pix: Kippen ohne Grenzfeld (Feld %d = %s, erlaubt |x| <= %g)' % (idx, gt, eps), False
        return 'tol', float(d), d / max(r.grenze, 1e-300), '', True
    wa, wb = f_wert(a, r.kod), f_wert(b, r.kod)
    if wa is None or wb is None:
        return 'hart', None, None, 'Formatbruch (%s erwartet): %s / %s' % (r.kod, a, b), False
    va, vb = wa[0], wb[0]
    na, nb = math.isnan(va), math.isnan(vb)
    if na or nb:
        if na and nb:
            return 'gleich', 0.0, 0.0, '', False
        return 'hart', None, None, 'NaN nur auf einer Seite: %s / %s' % (a, b), False
    if math.isinf(va) or math.isinf(vb):
        return 'hart', None, None, 'Inf nur exakt: %s / %s' % (a, b), False
    if r.art == 'ulp':
        d = abs(ordnung(wa[1], wa[2]) - ordnung(wb[1], wb[2]))
        m, grenze = float(d), r.grenze
    elif r.art == 'abs':
        m, grenze = abs(va - vb), r.grenze
    elif r.art == 'rel':
        s = max(abs(va), abs(vb))
        m, grenze = (abs(va - vb) / s if s else 0.0), r.grenze
    else:  # drift: Huellkurve
        m = abs(va - vb)
        grenze = min(r.grenze * math.sqrt(max(sec, 1)), r.gesamt)
    verh = m / grenze if grenze > 0 else (0.0 if m == 0 else float('inf'))
    if m <= grenze:
        return 'tol', m, verh, '', False
    return 'hart', m, verh, '%s: %.6g > Grenze %.6g (%s)' % (r.art, m, grenze, r.einheit if r.einheit != '-' else '-'), False


def perzentil(werte, p):
    s = sorted(werte)
    if not s:
        return 0.0
    i = min(len(s) - 1, max(0, int(math.ceil(p / 100.0 * len(s))) - 1))
    return s[i]


def regel_fuer(regeln, typ, g, sec, k, last):
    best = None
    for r in regeln:
        if r.typ != '*' and r.typ != typ:
            continue
        if not r.trifft(g, sec, k, last):
            continue
        rang = (r.typ != '*', r.rang)
        if best is None or rang > best[0]:
            best = (rang, r)
    return best[1] if best else None


# ---------------------------------------------------------------- Kern
class Ergebnis:
    def __init__(self):
        self.hart = 0
        self.zeilen = 0
        self.tol_zeilen = 0
        self.bloecke = []        # (typ, text)
        self.je_typ_hart = {}
        self.stat = {}           # schluessel -> {'m': [], 'v': [], 'grenze': r.grenze, 'art': ..}
        self.kipp = {}           # (typ, schluessel) -> Zeilen mit Kippen
        self.typ_n = {}          # typ -> Zeilenzahl
        self.quote_fehler = []
        self.warnungen = []
        self.exakt_zeilen = 0    # Zeilen mit Abweichung in exakten Feldern/ohne Regel/Formatbruch
        self.felder = {}         # schluessel -> {'max_verh': .., 'ueber': Zeilen mit Verh > 1, 'regel': r}


def auswerten(ein, ref, rs, regeln, max_bloecke=3):
    """ein/ref/rs = Listen von Zeilen. Rueckgabe Ergebnis."""
    E = Ergebnis()
    n = max(len(ein), len(ref), len(rs))
    zeigen = {}
    for i in range(n):
        e = ein[i] if i < len(ein) else ''
        a = ref[i] if i < len(ref) else ''
        b = rs[i] if i < len(rs) else ''
        typ = e.split(None, 1)[0] if e.split() else ''
        E.typ_n[typ] = E.typ_n.get(typ, 0) + 1
        if a == b:
            continue
        gruende = []
        ta, sa = zerlege(a)
        tb, sb = zerlege(b)
        kipp_hier = set()
        toleriert = False
        exakt_hier = False
        if len(ta) != len(tb) or sa != sb or [t[0] == ';' for t in ta] != [t[0] == ';' for t in tb]:
            gruende.append('Formatbruch: Tokenzahl/Struktur ungleich (%d gegen %d Tokens)' % (len(ta), len(tb)))
            exakt_hier = True
        else:
            gtok = {x[3]: x[0] for x in ta if x[3]}
            for (xa, sec, k, g), (xb, _, _, _) in zip(ta, tb):
                if xa == xb:
                    continue
                r = regel_fuer(regeln, typ, g, sec, k, sa)
                st, m, v, text, kipp = vergleiche(r, xa, xb, sec, k, gtok)
                if r is not None and m is not None and r.art != 'exakt':
                    s = E.stat.setdefault(r.schluessel, {'m': [], 'v': [], 'r': r})
                    s['m'].append(m); s['v'].append(v)
                    f = E.felder.setdefault(r.schluessel, {'max_verh': 0.0, 'ueber': 0, 'r': r})
                    f['max_verh'] = max(f['max_verh'], v)
                if st == 'hart':
                    gruende.append('Feld %d (Abschnitt %d): %s' % (g, sec, text))
                    if r is not None and v is not None and r.art != 'exakt':
                        E.felder[r.schluessel]['ueber'] += 1
                    else:
                        exakt_hier = True
                elif st == 'tol':
                    toleriert = True
                    if kipp:
                        kipp_hier.add(r.schluessel)
        if gruende:
            E.hart += 1
            E.exakt_zeilen += exakt_hier
            E.je_typ_hart[typ] = E.je_typ_hart.get(typ, 0) + 1
            if zeigen.get(typ, 0) < max_bloecke:
                zeigen[typ] = zeigen.get(typ, 0) + 1
                E.bloecke.append('ABWEICHUNG: %s\n   C++ : %s\n   Rust: %s\n   Grund: %s' % (e, a, b, '; '.join(gruende[:4])))
        else:
            if toleriert:
                E.tol_zeilen += 1
            for sk in kipp_hier:
                E.kipp[(typ, sk)] = E.kipp.get((typ, sk), 0) + 1
    for (typ, sk), z in sorted(E.kipp.items()):
        q = z / max(E.typ_n.get(typ, 1), 1)
        if q > 0.01:
            E.quote_fehler.append('KIPPQUOTE: typ %s Regel "%s": %d von %d Zeilen (%.2f %%) > 1 %%' % (typ, sk, z, E.typ_n[typ], 100 * q))
            E.hart += 1
            E.je_typ_hart[typ] = E.je_typ_hart.get(typ, 0) + 1
    return E


def ausgabe(E, out=sys.stdout):
    for b in E.bloecke:
        print(b, file=out)
    for q in E.quote_fehler:
        print(q, file=out)
    for k in sorted(E.je_typ_hart):
        print('  %s: %d Abweichungen' % (k, E.je_typ_hart[k]), file=out)
    print('SUMME Abweichungen: %d' % E.hart, file=out)
    print('TOLERIERT: %d' % E.tol_zeilen, file=out)
    for sk in sorted(E.stat):
        s = E.stat[sk]; r = s['r']
        m = s['m']; maxv = max(s['v'])
        print('STAT %s n>0=%d max=%.6g p50=%.6g p99=%.6g p99.9=%.6g grenze=%s ausnutzung=%.1f%%' % (
            sk, len(m), max(m), perzentil(m, 50), perzentil(m, 99), perzentil(m, 99.9), '%g' % r.grenze, 100 * maxv), file=out)
        if 0.5 < maxv <= 1.0:
            print('WARNUNG: %s: Grenze zu %.0f %% ausgeschoepft (> 50 %%)' % (sk, 100 * maxv), file=out)


def lies(p):
    with open(p, encoding='utf-8', errors='surrogateescape') as f:
        z = f.read().split('\n')   # wie paste/awk: nur \n trennt Zeilen
    if z and z[-1] == '':
        z.pop()
    return z


def main(argv):
    if len(argv) != 5:
        print('Aufruf: toleranz.py ein ref rs toleranz.tsv', file=sys.stderr)
        return 2
    try:
        regeln = lade_schema(argv[4])
    except (Konfig, OSError) as ex:
        print('FEHLER Schema: %s' % ex, file=sys.stderr)
        return 2
    sys.stdout.reconfigure(errors='surrogateescape')
    ein, ref, rs = lies(argv[1]), lies(argv[2]), lies(argv[3])
    E = auswerten(ein, ref, rs, regeln)
    ausgabe(E)
    return 0


if __name__ == '__main__':
    sys.exit(main(sys.argv))
