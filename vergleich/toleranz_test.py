#!/usr/bin/env python3
# SPDX-License-Identifier: GPL-2.0-or-later
# Selbsttests fuer toleranz.py und ci/abstand.py (nur stdlib). Aufruf: cd vergleich && python3 -m unittest -v toleranz_test
# Rot-Nachweis: Klasse Mutationsnachweis baut Kopien von toleranz.py mit je EINEM absichtlichen Logikfehler und laesst
# die uebrigen Tests dagegen laufen - jede Kopie MUSS rot werden, sonst ist der Test blind.
# Mit TOLERANZ_PFAD=<datei> laeuft die Suite gegen eine andere toleranz.py (so arbeitet der Nachweis).
import importlib.util
import io
import math
import os
import struct
import subprocess
import sys
import tempfile
import unittest

HIER = os.path.dirname(os.path.abspath(__file__))
PFAD = os.environ.get('TOLERANZ_PFAD', os.path.join(HIER, 'toleranz.py'))
_sp = importlib.util.spec_from_file_location('toleranz_unter_test', PFAD)
T = importlib.util.module_from_spec(_sp)
_sp.loader.exec_module(T)


def h64(x):
    return struct.pack('>d', x).hex()


def h32(x):
    return struct.pack('>f', x).hex()


def bits64(b):
    return '%016x' % b


def plus_ulp(x, n):
    return struct.unpack('>d', struct.pack('>q', struct.unpack('>q', struct.pack('>d', x))[0] + n))[0]


def schema(*zeilen):
    p = tempfile.NamedTemporaryFile('w', suffix='.tsv', delete=False)
    p.write('\n'.join(zeilen) + '\n'); p.close()
    try:
        return T.lade_schema(p.name)
    finally:
        os.unlink(p.name)


def lauf(regeln, paare, typ='t'):
    """paare = Liste (ref, rs) einzelner Zeilen; Eingabezeile 'typ n'."""
    ein = ['%s %d' % (typ, i) for i in range(len(paare))]
    return T.auswerten(ein, [a for a, _ in paare], [b for _, b in paare], regeln)


def ausgabe(E):
    s = io.StringIO(); T.ausgabe(E, s); return s.getvalue()


def sum_aus(txt):
    return int([z for z in txt.splitlines() if z.startswith('SUMME')][-1].split(':')[1])


class Arten(unittest.TestCase):
    def test_exakt_standard_ohne_regel(self):
        E = lauf([], [('1 2 3', '1 2 3'), ('1 2 3', '1 2 4')])
        self.assertEqual(E.hart, 1)
        self.assertEqual(E.tol_zeilen, 0)

    def test_exakt_ausdrueckliche_regel_gleich_standard(self):
        R = schema('* * exakt 0 - - - Standard')
        self.assertEqual(lauf(R, [(h64(1.0) + ' x', h64(plus_ulp(1.0, 1)) + ' x')]).hart, 1)

    def test_ulp_innerhalb_und_ausserhalb_beide_richtungen(self):
        R = schema('t 1 ulp 4 - - f64 Tabelle')
        x = 1.2345
        for n in (1, 4, -4):
            E = lauf(R, [(h64(x), h64(plus_ulp(x, n)))]); self.assertEqual(E.hart, 0, n); self.assertEqual(E.tol_zeilen, 1)
            E = lauf(R, [(h64(plus_ulp(x, n)), h64(x))]); self.assertEqual(E.hart, 0, n)
        for n in (5, -5, 100):
            self.assertEqual(lauf(R, [(h64(x), h64(plus_ulp(x, n)))]).hart, 1, n)
            self.assertEqual(lauf(R, [(h64(plus_ulp(x, n)), h64(x))]).hart, 1, n)

    def test_ulp_ueber_null_und_vorzeichen(self):
        R = schema('t 1 ulp 4 - - f64 Test')
        tiny = struct.unpack('>d', struct.pack('>Q', 1))[0]      # kleinste Denormale
        self.assertEqual(lauf(R, [(h64(tiny), h64(-tiny))]).hart, 0)    # Abstand 3 (+tiny, +0, -0, -tiny)
        self.assertEqual(lauf(R, [(h64(2 * tiny), h64(-2 * tiny))]).hart, 1)

    def test_plus_minus_null(self):
        self.assertEqual(lauf(schema('t 1 exakt 0 - - - e'), [(h64(0.0), h64(-0.0))]).hart, 1)
        self.assertEqual(lauf(schema('t 1 abs 1e-9 m - f64 e'), [(h64(0.0), h64(-0.0))]).hart, 0)
        self.assertEqual(lauf(schema('t 1 rel 1e-9 - - f64 e'), [(h64(0.0), h64(-0.0))]).hart, 0)
        self.assertEqual(lauf(schema('t 1 ulp 0 - - f64 e'), [(h64(0.0), h64(-0.0))]).hart, 1)
        self.assertEqual(lauf(schema('t 1 ulp 1 - - f64 e'), [(h64(0.0), h64(-0.0))]).hart, 0)

    def test_abs(self):
        R = schema('t 1 abs 1e-3 m - f64 Position')
        self.assertEqual(lauf(R, [(h64(100.0), h64(100.0009))]).hart, 0)
        self.assertEqual(lauf(R, [(h64(100.0009), h64(100.0))]).hart, 0)
        self.assertEqual(lauf(R, [(h64(100.0), h64(100.002))]).hart, 1)
        self.assertEqual(lauf(R, [(h64(100.002), h64(100.0))]).hart, 1)

    def test_rel_skaliert_mit_betrag(self):
        R = schema('t 1 rel 1e-9 - - f64 Polare')
        self.assertEqual(lauf(R, [(h64(1e9), h64(1e9 + 0.9))]).hart, 0)      # rel 9e-10 bei 1e9 (abs waere 0.9 > 1e-9)
        self.assertEqual(lauf(R, [(h64(1e9), h64(1e9 + 1.5))]).hart, 1)
        self.assertEqual(lauf(R, [(h64(1e-9), h64(1e-9 * (1 + 5e-10)))]).hart, 0)
        self.assertEqual(lauf(R, [(h64(1e-9), h64(1e-9 * (1 + 5e-9)))]).hart, 1)

    def test_f32(self):
        R = schema('t 1 ulp 2 - - f32 f32test')
        a = struct.unpack('>I', struct.pack('>f', 1.5))[0]
        self.assertEqual(lauf(R, [(h32(1.5), '%08x' % (a + 2))]).hart, 0)
        self.assertEqual(lauf(R, [(h32(1.5), '%08x' % (a + 3))]).hart, 1)
        self.assertEqual(lauf(R, [(h32(1.5), h64(1.5))]).hart, 1)       # 16 Stellen statt 8 = Formatbruch

    def test_int_abs(self):
        R = schema('t 1 abs 2 - - int Ganzzahl')
        self.assertEqual(lauf(R, [('10', '12')]).hart, 0)
        self.assertEqual(lauf(R, [('10', '13')]).hart, 1)
        self.assertEqual(lauf(R, [('10', 'zz')]).hart, 1)


class Formatbruch(unittest.TestCase):
    def test_kein_hex_unter_ulp(self):
        R = schema('t 1 ulp 4 - - f64 x')
        self.assertEqual(lauf(R, [('abc', 'abd')]).hart, 1)
        self.assertEqual(lauf(R, [('3ff0000000000000', '3ff000000000000')]).hart, 1)      # 15 Stellen
        self.assertEqual(lauf(R, [('3ff0000000000000', '3FF0000000000001')]).hart, 1)     # Grossbuchstaben
        self.assertIn('Formatbruch', ausgabe(lauf(R, [('abc', 'abd')])))

    def test_ungleiche_laenge(self):
        R = schema('* * ulp 1000 - - f64 alles locker')
        self.assertEqual(lauf(R, [(h64(1.0) + ' ' + h64(2.0), h64(1.0))]).hart, 1)
        self.assertEqual(lauf(R, [(h64(1.0), h64(1.0) + ' ' + h64(2.0))]).hart, 1)

    def test_strukturbruch_semikolon(self):
        R = schema('* * ulp 1000 - - f64 alles locker')
        a = '%s ; %s %s' % (h64(1.0), h64(1.0), h64(2.0))
        b = '%s %s ; %s' % (h64(1.0), h64(1.0), h64(2.0))
        self.assertEqual(lauf(R, [(a, b)]).hart, 1)

    def test_fehlende_zeile(self):
        R = schema('* * ulp 1000 - - f64 x')
        E = T.auswerten(['t 1', 't 2'], [h64(1.0)], [h64(1.0), h64(2.0)], R)
        self.assertEqual(E.hart, 1)

    def test_schema_fehler(self):
        with self.assertRaises(T.Konfig):
            schema('t 1 ulp 4 - - f64')                      # Begruendung fehlt
        with self.assertRaises(T.Konfig):
            schema('t 1 pix 1 px - int Kipp')                # grenzfeld fehlt
        with self.assertRaises(T.Konfig):
            schema('t 1 ulp 4 - - int falsch')               # ulp mit int
        with self.assertRaises(T.Konfig):
            schema('t 1 ulp 4 - - f64 a', 't 1 abs 1 m - f64 b')   # doppelt
        with self.assertRaises(T.Konfig):
            schema('t 1 gleichwohl 4 - - f64 a')             # unbekannte Art


class NaNundInf(unittest.TestCase):
    def test_nan_beidseitig_egal_welche_bits(self):
        R = schema('t 1 ulp 4 - - f64 n')
        self.assertEqual(lauf(R, [('7ff8000000000000', 'fff8000000000123')]).hart, 0)

    def test_nan_einseitig_hart(self):
        R = schema('t 1 abs 1 m - f64 n')
        self.assertEqual(lauf(R, [('7ff8000000000000', h64(1.0))]).hart, 1)
        self.assertEqual(lauf(R, [(h64(1.0), '7ff8000000000000')]).hart, 1)

    def test_inf_nur_exakt(self):
        R = schema('t 1 abs 1e300 m - f64 n')
        self.assertEqual(lauf(R, [('7ff0000000000000', h64(1e308))]).hart, 1)
        self.assertEqual(lauf(R, [('7ff0000000000000', 'fff0000000000000')]).hart, 1)
        self.assertEqual(lauf(R, [('7ff0000000000000', '7ff0000000000000')]).hart, 0)
        R = schema('t 1 ulp 4 - - f64 n')           # Inf und groesste endliche Zahl liegen 1 ULP auseinander: trotzdem hart
        self.assertEqual(lauf(R, [('7ff0000000000000', '7fefffffffffffff')]).hart, 1)

    def test_nan_unter_exakt_bitgleich(self):
        self.assertEqual(lauf([], [('7ff8000000000000', 'fff8000000000000')]).hart, 1)


class Grenzfeld(unittest.TestCase):
    # Feld 1 = Pixel (pix 1), Feld 2 = Grenzfeld (f64, Abstand zur Rundungskante), nur |x| <= 1e-6 darf kippen
    R = ('t 1 pix 1 px 2@1e-6 int Pixelrundung', 't 2 exakt 0 - - - Grenzabstand selbst exakt')

    def test_kippen_mit_grenzfeld_ok(self):
        R = schema(*self.R)
        fuell = [('7 ' + h64(1.0), '7 ' + h64(1.0))] * 300      # Kippquote <= 1 %
        E = lauf(R, [('100 ' + h64(5e-7), '101 ' + h64(5e-7)), ('100 ' + h64(-5e-7), '99 ' + h64(-5e-7))] + fuell)
        self.assertEqual(E.hart, 0); self.assertEqual(E.tol_zeilen, 2)

    def test_kippen_ohne_grenzfeld_hart(self):
        R = schema(*self.R)
        E = lauf(R, [('100 ' + h64(0.3), '101 ' + h64(0.3))] + [('7 ' + h64(1.0), '7 ' + h64(1.0))] * 300)
        self.assertEqual(E.hart, 1); self.assertIn('Grenzfeld', ausgabe(E))

    def test_ausschlag_zwei_hart_auch_mit_grenzfeld(self):
        R = schema(*self.R)
        fuell = [('7 ' + h64(1.0), '7 ' + h64(1.0))] * 300
        self.assertEqual(lauf(R, [('100 ' + h64(0.0), '102 ' + h64(0.0))] + fuell).hart, 1)
        self.assertEqual(lauf(R, [('100 ' + h64(0.0), '101 ' + h64(0.0))] + fuell).hart, 0)

    def test_grenzfeld_nan_hart(self):
        R = schema(*self.R)
        fuell = [('7 ' + h64(1.0), '7 ' + h64(1.0))] * 300
        self.assertEqual(lauf(R, [('100 7ff8000000000000', '101 7ff8000000000000')] + fuell).hart, 1)

    def test_grenze_genau_eps_erlaubt_knapp_darueber_hart(self):
        R = schema(*self.R)
        self.assertEqual(lauf(R, [('7 ' + h64(1e-6), '8 ' + h64(1e-6))] + [('7 ' + h64(1.0), '7 ' + h64(1.0))] * 200).hart, 0)
        self.assertEqual(lauf(R, [('7 ' + h64(2e-6), '8 ' + h64(2e-6))] + [('7 ' + h64(1.0), '7 ' + h64(1.0))] * 200).hart, 1)

    def test_kippquote(self):
        R = schema(*self.R)
        gut = [('7 ' + h64(1.0), '7 ' + h64(1.0))] * 98
        kipp = ('7 ' + h64(0.0), '8 ' + h64(0.0))
        E = lauf(R, gut + [kipp] + [gut[0]])             # 1 von 100 = 1 %: noch erlaubt
        self.assertEqual(E.hart, 0, ausgabe(E))
        E = lauf(R, gut[:97] + [kipp, kipp] + [gut[0]])  # 2 von 100 = 2 %: hart
        self.assertEqual(E.hart, 1); self.assertIn('KIPPQUOTE', ausgabe(E))

    def test_kippquote_je_typ(self):
        R = schema(*self.R)
        kipp = ('7 ' + h64(0.0), '8 ' + h64(0.0))
        E = T.auswerten(['t 1', 'u 1'] * 5, [kipp[0]] * 10, [kipp[1]] * 10, R)   # typ u hat keine Regel -> exakt, hart
        self.assertEqual(E.je_typ_hart.get('u'), 5)


class Zeitreihe(unittest.TestCase):
    # Zeile: Kopf, dann Schritte mit je 1 Feld
    def reihe(self, werte):
        return 'kopf ' + ' '.join('; ' + h64(w) for w in werte)

    def test_zufaelliges_wachsen_wurzel_k_ok(self):
        R = schema('z s*.1 drift 1e-6:1e-3 m/s - f64 Huellkurve')
        n = 400
        ref = [1.0] * n
        rs = [1.0 + 0.9e-6 * math.sqrt(k) for k in range(1, n + 1)]    # genau an der Huellkurve
        E = lauf(R, [(self.reihe(ref), self.reihe(rs))], typ='z')
        self.assertEqual(E.hart, 0, ausgabe(E))

    def test_systematisch_linear_wird_rot(self):
        R = schema('z s*.1 drift 1e-6:1e-3 m/s - f64 Huellkurve')
        n = 400
        ref = [1.0] * n
        rs = [1.0 + 0.5e-6 * k for k in range(1, n + 1)]               # linear: ueberholt sqrt(k)*1e-6 ab k > 4
        E = lauf(R, [(self.reihe(ref), self.reihe(rs))], typ='z')
        self.assertEqual(E.hart, 1)

    def test_gesamtdeckel(self):
        R = schema('z s*.1 drift 1e-6:2e-5 m/s - f64 Huellkurve')
        ref = [1.0] * 1000
        rs = [1.0 + 2.5e-5] * 1000     # sqrt(k)*1e-6 erreicht 2e-5 bei k=400, Fehler 2.5e-5 ab Schritt 1 ... k=1 ist zu gross
        E = lauf(R, [(self.reihe(ref), self.reihe(rs))], typ='z')
        self.assertEqual(E.hart, 1)
        rs = [1.0] * 999 + [1.0 + 2.5e-5]   # nur der letzte Schritt (k=1000): Huellkurve 3.2e-5, Deckel 2e-5 -> hart
        self.assertEqual(lauf(R, [(self.reihe(ref), self.reihe(rs))], typ='z').hart, 1)
        rs = [1.0] * 999 + [1.0 + 1.9e-5]   # unter dem Deckel
        self.assertEqual(lauf(R, [(self.reihe(ref), self.reihe(rs))], typ='z').hart, 0)

    def test_schrittmuster_und_ende(self):
        R = schema('z * exakt 0 - - - Standard', 'z s*.2 abs 1e-3 m - f64 nur Feld 2 je Schritt',
                   'z end.1 abs 1 m - f64 Ende')
        a = 'k %s %s ; %s %s ; %s %s' % (h64(1), h64(2), h64(3), h64(4), h64(5), h64(6))
        # Feld 2 jedes Schritts tolerant, Feld 1 des letzten Schritts (end.1) bis 1, Feld 1 des ersten Schritts exakt
        b = 'k %s %s ; %s %s ; %s %s' % (h64(1), h64(2), h64(3), h64(4.0005), h64(5.5), h64(6.0005))
        self.assertEqual(lauf(R, [(a, b)], typ='z').hart, 0)
        b = 'k %s %s ; %s %s ; %s %s' % (h64(1), h64(2), h64(3.0005), h64(4), h64(5), h64(6))      # s1.1 ist exakt
        self.assertEqual(lauf(R, [(a, b)], typ='z').hart, 1)
        b = 'k %s %s ; %s %s ; %s %s' % (h64(1), h64(2), h64(3), h64(4.01), h64(5), h64(6))        # s*.2 ueber Grenze
        self.assertEqual(lauf(R, [(a, b)], typ='z').hart, 1)

    def test_typ_regel_schlaegt_stern_regel_gleicher_feldart(self):
        R = schema('* 1 exakt 0 - - - Standard erste Zeile', 't 1 abs 1 m - f64 typ-spezifisch')
        self.assertEqual(lauf(R, [(h64(1.0), h64(1.5))]).hart, 0)
        self.assertEqual(lauf(R, [(h64(1.0), h64(1.5))], typ='u').hart, 1)

    def test_bereich_und_vorrang(self):
        R = schema('t * exakt 0 - - - S', 't 2..3 abs 1 m - f64 Bereich', 't 3 exakt 0 - - - Einzel schlaegt Bereich')
        a = '%s %s %s' % (h64(1), h64(2), h64(3)); b = '%s %s %s' % (h64(1), h64(2.5), h64(3))
        self.assertEqual(lauf(R, [(a, b)]).hart, 0)
        b = '%s %s %s' % (h64(1), h64(2), h64(3.5))
        self.assertEqual(lauf(R, [(a, b)]).hart, 1)      # Feld 3: Einzelregel exakt gewinnt


class Ausgabe(unittest.TestCase):
    def test_summe_tolerierte_stat_warnung(self):
        R = schema('t 1 ulp 4 - - f64 x')
        x = 2.0
        paare = [(h64(x), h64(plus_ulp(x, 3))), (h64(x), h64(plus_ulp(x, 1))), (h64(x), h64(x))]
        txt = ausgabe(lauf(R, paare))
        self.assertEqual(sum_aus(txt), 0)
        self.assertIn('TOLERIERT: 2', txt)
        self.assertIn('STAT t 1 ulp n>0=2 max=3 ', txt)
        self.assertIn('ausnutzung=75.0%', txt)
        self.assertIn('WARNUNG', txt)
        txt = ausgabe(lauf(R, [(h64(x), h64(plus_ulp(x, 1)))]))       # 25 %: keine Warnung
        self.assertNotIn('WARNUNG', txt)

    def test_bloecke_hoechstens_drei_je_typ(self):
        E = lauf([], [('1', '2')] * 10)
        self.assertEqual(sum(1 for b in E.bloecke if b.startswith('ABWEICHUNG')), 3)
        self.assertEqual(E.hart, 10)

    def test_summe_zeilenweise(self):
        R = schema('t * abs 1e-3 m - f64 a')
        a = h64(1.0) + ' ' + h64(2.0); b = h64(2.0) + ' ' + h64(3.0)
        self.assertEqual(lauf(R, [(a, b)]).hart, 1)     # zwei Felder falsch = eine Zeile

    def test_gleiche_dateien_summe_null(self):
        R = schema('t * ulp 4 - - f64 x')
        self.assertEqual(lauf(R, [(h64(1.0), h64(1.0))] * 5).hart, 0)

    def test_cli_ende_zu_ende(self):
        with tempfile.TemporaryDirectory() as d:
            for n, t in (('ein', 't 1\nt 2\n'), ('ref', h64(1.0) + '\n' + h64(2.0) + '\n'),
                         ('rs', h64(1.0) + '\n' + h64(plus_ulp(2.0, 9)) + '\n'), ('s.tsv', 't 1 ulp 4 - - f64 x\n')):
                with open(os.path.join(d, n), 'w') as f:
                    f.write(t)
            r = subprocess.run([sys.executable, PFAD] + [os.path.join(d, n) for n in ('ein', 'ref', 'rs', 's.tsv')],
                               capture_output=True, text=True)
            self.assertEqual(r.returncode, 0); self.assertEqual(sum_aus(r.stdout), 1)
            with open(os.path.join(d, 's.tsv'), 'w') as f:
                f.write('t 1 ulp 4 - - f64\n')                  # kaputtes Schema
            r = subprocess.run([sys.executable, PFAD] + [os.path.join(d, n) for n in ('ein', 'ref', 'rs', 's.tsv')],
                               capture_output=True, text=True)
            self.assertEqual(r.returncode, 2); self.assertNotIn('SUMME', r.stdout)


class Abstand(unittest.TestCase):
    def setUp(self):
        sp = importlib.util.spec_from_file_location('abstand_unter_test', os.path.join(HIER, 'ci', 'abstand.py'))
        self.A = importlib.util.module_from_spec(sp); sp.loader.exec_module(self.A)

    def test_faktor_und_status(self):
        R = schema('t 1 ulp 4 - - f64 x')
        x = 2.0
        # Mutant: 1000 ULP daneben = Faktor 250 -> ok
        E = lauf(R, [(h64(x), h64(plus_ulp(x, 1000)))])
        b = self.A.bewerte(E)
        self.assertEqual(b['status'], 'ok'); self.assertAlmostEqual(b['faktor'], 250.0)
        # 100 ULP = Faktor 25 -> WARNUNG (< 100)
        self.assertEqual(self.A.bewerte(lauf(R, [(h64(x), h64(plus_ulp(x, 100)))]))['status'], 'WARNUNG')
        # 20 ULP = Faktor 5 -> FEHLER (< 10)
        self.assertEqual(self.A.bewerte(lauf(R, [(h64(x), h64(plus_ulp(x, 20)))]))['status'], 'FEHLER')
        # innerhalb der Toleranz: Faktor <= 1 -> FEHLER (verdeckt)
        self.assertEqual(self.A.bewerte(lauf(R, [(h64(x), h64(plus_ulp(x, 2)))]))['status'], 'FEHLER')
        # exaktes Feld abweichend (Faktor unendlich) -> ok
        R2 = schema('t 1 ulp 4 - - f64 x')
        self.assertEqual(self.A.bewerte(lauf(R2, [(h64(x) + ' 5', h64(x) + ' 6')]))['status'], 'ok')
        # keine Abweichung (gleichwertiger Mutant) -> keine
        self.assertEqual(self.A.bewerte(lauf(R, [(h64(x), h64(x))]))['status'], 'keine')


MUTATIONEN = [
    # (Name, alter Text, neuer Text) - je Eintrag EIN Logikfehler in toleranz.py
    ('ulp_grenze_zu_weit', "    if m <= grenze:\n        return 'tol'", "    if m <= grenze * 1000:\n        return 'tol'"),
    ('ulp_ohne_betrag', "d = abs(ordnung(wa[1], wa[2]) - ordnung(wb[1], wb[2]))", "d = ordnung(wa[1], wa[2]) - ordnung(wb[1], wb[2])"),
    ('abs_ohne_betrag', "elif r.art == 'abs':\n        m, grenze = abs(va - vb), r.grenze", "elif r.art == 'abs':\n        m, grenze = va - vb, r.grenze"),
    ('rel_ohne_skalierung', "m, grenze = (abs(va - vb) / s if s else 0.0), r.grenze", "m, grenze = abs(va - vb), r.grenze"),
    ('nan_einseitig_ok', "if na and nb:", "if na or nb:"),
    ('inf_wird_toleriert', "if math.isinf(va) or math.isinf(vb):", "if False and (math.isinf(va) or math.isinf(vb)):"),
    ('kippquote_aus', "if q > 0.01:", "if q > 1.5:"),
    ('grenzfeld_ignoriert', "if gv is None or not abs(gv) <= eps:", "if gv is None:"),
    ('grenzfeld_vergleich_umgedreht', "or not abs(gv) <= eps:", "or not abs(gv) >= eps:"),
    ('pix_ausschlag_zu_weit', "if d > r.grenze:\n            return 'hart', d,", "if d > r.grenze + 5:\n            return 'hart', d,"),
    ('huellkurve_linear', "math.sqrt(max(sec, 1))", "max(sec, 1)"),
    ('huellkurve_zu_weit', "math.sqrt(max(sec, 1))", "1e6"),
    ('gesamtdeckel_weg', "grenze = min(r.grenze * math.sqrt(max(sec, 1)), r.gesamt)", "grenze = r.grenze * math.sqrt(max(sec, 1))"),
    ('formatbruch_ignoriert', "if wa is None or wb is None:", "if False:"),
    ('laenge_ignoriert', "if len(ta) != len(tb) or sa != sb or [t[0] == ';' for t in ta] != [t[0] == ';' for t in tb]:", "if False:"),
    ('standard_wird_toleriert', "if r is None or r.art == 'exakt':\n        return 'hart', None, None, 'exakt", "if r is None or r.art == 'exakt':\n        return 'tol', None, None, 'exakt"),
    ('tolerierte_nicht_gezaehlt', "                E.tol_zeilen += 1", "                pass"),
    ('warnung_aus', "if 0.5 < maxv <= 1.0:", "if False:"),
    ('nur_zwei_bloecke', "zeigen.get(typ, 0) < max_bloecke", "zeigen.get(typ, 0) < 2"),
    ('null_vorzeichen_gleich', "return -(bits & m) - 1 if bits >> (breite - 1) else bits", "return -(bits & m) if bits >> (breite - 1) else bits"),
    ('feldvorrang_umgekehrt', "if best is None or rang > best[0]:", "if best is None or rang < best[0]:"),
    ('typ_vorrang_weg', "rang = (r.typ != '*', r.rang)", "rang = (False, r.rang)"),
    ('summe_zaehlt_felder', "            E.hart += 1\n            E.exakt_zeilen += exakt_hier", "            E.hart += len(gruende)\n            E.exakt_zeilen += exakt_hier"),
    ('f32_als_f64', "if not HEX32.match(tok):", "if not HEX64.match(tok):"),
]


@unittest.skipIf(os.environ.get('TOLERANZ_MUT_LAUF') or 'TOLERANZ_PFAD' in os.environ, 'laeuft schon im Rot-Nachweis')
class Mutationsnachweis(unittest.TestCase):
    """Jeder Test oben muss rot werden koennen: je Kopie mit einem Logikfehler MUSS die Suite scheitern."""

    def test_jede_mutation_wird_rot(self):
        with open(os.path.join(HIER, 'toleranz.py'), encoding='utf-8') as f:
            quelle = f.read()
        lebend = []
        with tempfile.TemporaryDirectory() as d:
            for name, alt, neu in MUTATIONEN:
                self.assertEqual(quelle.count(alt), 1, 'Mutation %s: Textstelle nicht eindeutig (%d mal)' % (name, quelle.count(alt)))
                p = os.path.join(d, name + '.py')
                with open(p, 'w', encoding='utf-8') as f:
                    f.write(quelle.replace(alt, neu))
                env = dict(os.environ, TOLERANZ_PFAD=p, TOLERANZ_MUT_LAUF='1')
                r = subprocess.run([sys.executable, '-m', 'unittest', 'toleranz_test'], cwd=HIER, env=env,
                                   capture_output=True, text=True)
                if r.returncode == 0:
                    lebend.append(name)
        self.assertEqual(lebend, [], 'Mutationen, die die Tests NICHT rot machen (Testluecke): %s' % lebend)


if __name__ == '__main__':
    unittest.main()
