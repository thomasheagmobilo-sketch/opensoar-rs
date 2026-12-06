#!/usr/bin/env python3
# SPDX-License-Identifier: GPL-2.0-or-later
# Übersetzt aus OpenSoar/XCSoar (Copyright The XCSoar Project)
# Erzeuger für drv_k2b_wp: Wegpunktdateien aller Leserformate, CUP-Schreiber, CUP-Spalten, Details, Filter/Liste, LastUsed, Dateityp.
import re
import random, struct, sys

N = int(sys.argv[1]) if len(sys.argv) > 1 else 2000
rnd = random.Random(20261204)
BLOCK = 16384


def hx(b):
    if isinstance(b, str):
        b = b.encode('latin-1', 'replace') if False else b.encode('utf-8')
    return 'x' + b.hex()


def fb(d):
    return struct.pack('>d', d).hex()


def pick(*a):
    return rnd.choice(a)


def maybe(p):
    return rnd.random() < p


WORDS = ['Alpha', 'Brno', 'Cham', 'Dorf', 'Eiger', 'Foehn', 'Gipfel', 'Hohe', 'Isen', 'Jura', 'Kamm', 'Lenz',
         'Mont', 'Nord', 'Ober', 'Pass', 'Quelle', 'Ries', 'See', 'Tal', 'Uetli', 'Vogel', 'Wald', 'Zug']
NONASCII = ['Zürich', 'Köln', 'Wörth', 'Straße', 'Český', 'Ångström', 'Ñandú']


def name(allow_special=True):
    s = ' '.join(rnd.choice(WORDS) for _ in range(rnd.randint(1, 3)))
    if allow_special and maybe(0.15):
        s = rnd.choice(NONASCII)
    return s


# ---------------------------------------------------------------- Koordinaten
def lat_deg():
    return rnd.choice([rnd.uniform(-90, 90), rnd.uniform(40, 55), 0.0, 90.0, -90.0, 47.5])


def lon_deg():
    return rnd.choice([rnd.uniform(-180, 180), rnd.uniform(5, 15), 0.0, 180.0, -180.0, 8.25])


def cup_angle(v, lat):
    # DDMM.mmm(+Hemisphäre)
    neg = v < 0
    a = abs(v)
    d = int(a)
    m = (a - d) * 60
    mm = int(m)
    f = int(round((m - mm) * 1000))
    if f == 1000:
        f = 999
    deg = '%02d' % d if lat else '%03d' % d
    s = '%s%02d.%03d' % (deg, mm, f)
    h = ('S' if neg else 'N') if lat else ('W' if neg else 'E')
    r = rnd.random()
    if r < 0.04:
        h = h.lower()
    elif r < 0.07:
        h = ''
    elif r < 0.09:
        h = 'X'
    elif r < 0.12:
        s = s[:-1]          # nur 2 Nachkommastellen
    elif r < 0.14:
        s = s + '5'         # 4 Nachkommastellen
    elif r < 0.16:
        s = s.replace('.', ',')
    elif r < 0.18:
        s = '-' + s
    elif r < 0.20:
        s = s.replace(s[-3:], 'abc')
    elif r < 0.22:
        s = '9999.999' if lat else '99999.999'
    return s + h


def winpilot_angle(v, lat):
    neg = v < 0
    a = abs(v)
    d = int(a)
    m = (a - d) * 60
    mm = int(m)
    h = ('S' if neg else 'N') if lat else ('W' if neg else 'E')
    kind = rnd.random()
    if kind < 0.45:
        f = int(round((m - mm) * 1000))
        if f == 1000:
            f = 999
        s = '%d:%02d.%03d' % (d, mm, f) if lat else '%03d:%02d.%03d' % (d, mm, f)
    elif kind < 0.65:
        sec = int((m - mm) * 60)
        s = '%d:%02d:%02d' % (d, mm, sec) if lat else '%03d:%02d:%02d' % (d, mm, sec)
    elif kind < 0.72:
        s = '%d:%02d.%d' % (d, mm, rnd.randint(0, 99999))
    elif kind < 0.78:
        s = '%d:%02d.%02d' % (d, rnd.randint(55, 70), rnd.randint(0, 99))
    elif kind < 0.82:
        s = '%d:%02d:%02d' % (d, mm, rnd.randint(55, 70))
    elif kind < 0.86:
        s = '%d:%02d' % (d, mm)
    elif kind < 0.9:
        s = '%d%02d.%03d' % (d, mm, 123)
    elif kind < 0.93:
        s = ':%02d.%03d' % (mm, 12)
    elif kind < 0.96:
        s = '%d:%02d.%03d' % (rnd.randint(91, 400), mm, 5)
    else:
        s = rnd.choice(['%d:%02d:%02d' % (d, mm, 3), '%d:%02d:%d' % (d, mm, rnd.randint(0, 9)), '%d:%02d:%d' % (d, mm, rnd.randint(100, 999)),
                        '%d:%02dx%02d' % (d, mm, 12), '%d:%02d %02d' % (d, mm, 12), '%d:%02d' % (d, mm) + '\xe4' * 3])
    r = rnd.random()
    if r < 0.05:
        h = ''
    elif r < 0.08:
        h = h.lower()
    return s + h


def zander_angle(v, lat):
    # DDMMSS bzw. DDDMMSS (ganze Zahl) + Hemisphäre
    neg = v < 0
    a = abs(v)
    d = int(a)
    m = (a - d) * 60
    mm = int(m)
    ss = int((m - mm) * 60)
    n = d * 10000 + mm * 100 + ss
    r = rnd.random()
    if r < 0.05:
        ss = rnd.randint(60, 99)
        n = d * 10000 + mm * 100 + ss
    elif r < 0.09:
        mm = rnd.randint(60, 99)
        n = d * 10000 + mm * 100 + ss
    elif r < 0.12:
        n = -n
    elif r < 0.15:
        n = rnd.randint(0, 99999999)
    h = ('S' if neg else 'N') if lat else ('W' if neg else 'E')
    r = rnd.random()
    if r < 0.1:
        h = h.lower()
    elif r < 0.14:
        h = ' '
    elif r < 0.17:
        h = ''
    return ('%07d' % n if lat else '%07d' % n) + h


def ozi_angle(v):
    r = rnd.random()
    if r < 0.5:
        return '%.6f' % v
    if r < 0.7:
        return '%.3f' % v
    if r < 0.8:
        return '%d' % int(v)
    if r < 0.85:
        return ''
    if r < 0.9:
        return 'abc'
    if r < 0.95:
        return '  %.5f ' % v
    return '1e1'


def fs_angle(v, lat):
    neg = v < 0
    a = abs(v)
    d = int(a)
    m = (a - d) * 60
    mm = int(m)
    sec = (m - mm) * 60
    h = ('S' if neg else 'N') if lat else ('W' if neg else 'E')
    r = rnd.random()
    if r < 0.06:
        h = h.lower()
    elif r < 0.09:
        h = 'X'
    return '%s%s %d %d %.2f' % (h, '' if rnd.random() < 0.5 else ' ', d, mm, sec)


def compe_angle(v, lat):
    r = rnd.random()
    neg = v < 0
    h = ('S' if neg else 'N') if lat else ('W' if neg else 'E')
    a = abs(v)
    if r < 0.05:
        return '%.6f' % a
    if r < 0.1:
        h = h.lower()
    if r < 0.12:
        return 'x%.4f%s' % (a, h)
    deg = rnd.choice(['', 'º', '°', 'o'])
    return '%.8f%s%s' % (a, deg, h)


# ---------------------------------------------------------------- Dateikörper
def to_bytes(s):
    if isinstance(s, bytes):
        return s
    return s.encode('utf-8')


def eol():
    return b'\r\n' if maybe(0.2) else b'\n'


def encode_text(s):
    # UTF-8 oder Latin-1 (StringConverter erkennt selbst)
    if maybe(0.25):
        return s.encode('latin-1', 'replace')
    return s.encode('utf-8')


def csv_field(s, force_quote=False):
    if force_quote or ',' in s or '"' in s:
        return '"' + s.replace('"', '""') + '"'
    return s


def seeyou_elev():
    r = rnd.random()
    v = rnd.choice([0, 1, 123, 456, 1500, 4000, -50, 9999])
    if r < 0.3:
        return '%dm' % v
    if r < 0.45:
        return '%dft' % v
    if r < 0.5:
        return '%dFT' % v
    if r < 0.55:
        return '%dM' % v
    if r < 0.6:
        return '%d' % v
    if r < 0.65:
        return ''
    if r < 0.7:
        return '%.1fm' % (v / 3.0)
    if r < 0.74:
        return 'abcm'
    if r < 0.78:
        return '%d m' % v
    if r < 0.82:
        return 'm'
    if r < 0.86:
        return '-%dm' % abs(v)
    if r < 0.9:
        return '%dmm' % v
    if r < 0.94:
        return '+%dm' % v
    return '0x10m'


def seeyou_len():
    r = rnd.random()
    v = rnd.choice([0, 1, 500, 800, 1000, 1234, 2500, 30000, 30001, 99999])
    if r < 0.25:
        return '%dm' % v
    if r < 0.35:
        return '%dM' % v
    if r < 0.45:
        return '%dft' % v
    if r < 0.55:
        return '%.1fnm' % (v / 1852.0 if v else 0.5)
    if r < 0.65:
        return '%.2fml' % (v / 1609.0 if v else 0.5)
    if r < 0.7:
        return '%dNM' % rnd.randint(1, 20)
    if r < 0.74:
        return '%dML' % rnd.randint(1, 20)
    if r < 0.77:
        return '%dFT' % v
    if r < 0.8:
        return ''
    if r < 0.85:
        return 'abc'
    if r < 0.9:
        return '%d' % v
    if r < 0.95:
        return '%.3fm' % (v + 0.5)
    return '1,5m'


def seeyou_dir():
    r = rnd.random()
    if r < 0.5:
        return '%03d' % rnd.choice([0, 1, 90, 180, 270, 359, 360])
    if r < 0.6:
        return str(rnd.randint(0, 400))
    if r < 0.7:
        return ''
    if r < 0.8:
        return 'abc'
    if r < 0.9:
        return '361'
    return '%03d.5' % rnd.randint(0, 359)


def seeyou_freq():
    r = rnd.random()
    f = rnd.choice(['122.800', '122.8', '122800', '118.000', '136.975', '117.9', '137.0', '12.5', '', 'abc', '122.8000', '122,800', '121.5', '123.45', ' 122.8'])
    if r < 0.15:
        return '"' + f + '"'
    return f


def seeyou_style():
    r = rnd.random()
    if r < 0.8:
        return str(rnd.randint(0, 21))
    return rnd.choice(['', 'x', '22', '99', '-1', ' 5', '5 ', '0x5', '007', '1000'])


def seeyou_desc():
    r = rnd.random()
    if r < 0.15:
        return 'Hotspot ' + name(False)
    if r < 0.25:
        return ''
    if r < 0.3:
        return 'hotspot lower case'
    return 'Beschreibung ' + name()


def seeyou_row(wide):
    lat, lon = lat_deg(), lon_deg()
    nm = name()
    if maybe(0.1):
        nm = 'Na,me "q" ' + nm
    elif maybe(0.05):
        nm = ''
    cells = [csv_field(nm, force_quote=maybe(0.7)), csv_field(name(False)[:8].replace(' ', ''), maybe(0.5)), pick('DE', 'CH', 'AT', ''),
             cup_angle(lat, True), cup_angle(lon, False), seeyou_elev(), seeyou_style(), seeyou_dir(), seeyou_len()]
    if wide:
        cells += [pick('', '18', '30', 'x'), seeyou_freq(), csv_field(seeyou_desc(), True), csv_field(pick('', 'Nutzer "x"', 'Details a, b'), maybe(0.5)),
                  pick('', 'a.jpg', 'a.jpg;b.png', 'a.jpg;;b.png', ';a', 'a;')]
    else:
        cells += [seeyou_freq(), csv_field(seeyou_desc(), True), csv_field(pick('', 'Nutzer'), maybe(0.5)), pick('', 'pic.jpg')]
    k = rnd.random()
    if k < 0.1:
        cells = cells[:8 if maybe(0.4) else rnd.randint(1, len(cells))]   # genau bis Richtung (8 Spalten): params_num == iRWLen
    if k > 0.97:
        cells = cells + ['extra', 'mehr', 'noch', 'und']
    return cells


def seeyou_file():
    wide = maybe(0.5)
    rows = []
    hdr = maybe(0.8)
    if hdr:
        if wide:
            rows.append(b'name,code,country,lat,lon,elev,style,rwdir,rwlen,rwwidth,freq,desc,userdata,pics')
        else:
            rows.append(pick(b'name,code,country,lat,lon,elev,style,rwdir,rwlen,freq,desc,userdata,pics', b'Title,Code,Country,Latitude,Longitude,Elevation,Style,Direction,Length,Frequency,Description'))
        if maybe(0.1):
            rows[0] = rows[0].replace(b'lat', b'LAT')
    else:
        pass
    for _ in range(rnd.randint(0, 8)):
        r = rnd.random()
        if r < 0.07:
            rows.append(b'*Kommentar, mit Komma')
        elif r < 0.12:
            rows.append(b'')
        elif r < 0.15:
            rows.append(pick(b'-----Related Tasks-----', b'-----related tasks-----'))
            if maybe(0.5):
                rows.append(b'"Task 1","a","b"')
                rows.append(seeyou_bytes(wide))
            if maybe(0.5):
                break
        else:
            rows.append(seeyou_bytes(wide))
    data = eol().join(rows)
    if maybe(0.8):
        data += eol()
    if maybe(0.08):
        data = b'\xef\xbb\xbf' + data
    return data


def seeyou_bytes(wide):
    cells = seeyou_row(wide)
    line = ','.join(cells)
    return encode_text(line)


def winpilot_file():
    rows = []
    if maybe(0.4):
        rows.append(b'*' + pick(b' Zeilenkopf', b' WRITTEN BY WELT2000 2026', b''))
    for _ in range(rnd.randint(0, 8)):
        r = rnd.random()
        if r < 0.06:
            rows.append(b'*comment')
            continue
        if r < 0.1:
            rows.append(b'')
            continue
        lat, lon = lat_deg(), lon_deg()
        el = rnd.choice(['%dM' % rnd.randint(0, 3000), '%dF' % rnd.randint(0, 9000), '%dm' % rnd.randint(-50, 300), '%df' % rnd.randint(0, 100), '',
                         'x', '12', '12.5M', '%dMM' % rnd.randint(1, 5), '-12M', 'M', '99999999999M', '4294967296F', '-99999999999M'])
        fl = ''.join(rnd.choice('ATLHSFRWatlhsfx') for _ in range(rnd.randint(0, 4)))
        com = rnd.choice(['119.750 Airport', '123.50 0927', '0927', '123.5 3600', '123.5 0918', '1827 x', '0000', '1800', '3636', '0 1', '', 'plain text',
                          '12ab', '123.0  0927', ' 0927', '0927 ', '9999', '3700', '3719', '0919', '0037', 'Rwy 0927', 'x 1827'])
        nm = name()
        if maybe(0.05):
            nm = ''
        cells = [str(rnd.randint(1, 999)), winpilot_angle(lat, True), winpilot_angle(lon, False), el, fl, nm, com]
        k = rnd.random()
        if k < 0.08:
            cells = cells[:rnd.randint(1, 6)]
        elif k < 0.11:
            cells = [c.replace(',', ';') if i == 3 else c for i, c in enumerate(cells)]
        rows.append(encode_text(','.join(cells)))
    data = eol().join(rows) + (eol() if maybe(0.8) else b'')
    return data


def zander_file():
    rows = []
    for _ in range(rnd.randint(0, 8)):
        r = rnd.random()
        if r < 0.06:
            rows.append(b'*Kommentar')
            continue
        if r < 0.1:
            rows.append(b'')
            continue
        lat, lon = lat_deg(), lon_deg()
        nm = name()
        nmf = (nm + '\t' + 'xx' if maybe(0.1) else nm)
        nmb = encode_text(nmf)[:12].ljust(13)
        alt = rnd.choice(['%d' % rnd.randint(0, 3000), '%.1f' % rnd.uniform(0, 3000), 'abc', '', '-12', '1e3', ' 120'])
        desc = rnd.choice(['1', '0', 'Landeplatz', '', 'Hbf', 'x\tyz', '1abcdefg'])
        flags = rnd.choice(['WP', 'HA', 'WA', 'LF', 'WL', 'wp', 'ha', 'wa', 'lf', 'wl', 'XX', '', 'W', 'H', 'L', 'Wl', 'hA'])
        line = bytearray(nmb)
        line += zander_angle(lat, True).encode() + b' '
        line += zander_angle(lon, False).encode()
        line = line.ljust(30)
        line += alt.encode().ljust(5)[:5] if maybe(0.8) else alt.encode()
        line = line.ljust(35)
        line += encode_text(desc).ljust(10)[:10]
        line += flags.encode()
        k = rnd.random()
        if k < 0.1:
            line = line[:rnd.randint(0, len(line))]
        elif k < 0.2:
            line = line.rstrip()
        rows.append(bytes(line))
    return eol().join(rows) + (eol() if maybe(0.8) else b'')


def ozi_file():
    rows = [b'OziExplorer Waypoint File Version 1.1', b'WGS 84', b'Reserved 2', b'Reserved 3']
    if maybe(0.1):
        rows = rows[:rnd.randint(0, 3)]
    for _ in range(rnd.randint(0, 8)):
        r = rnd.random()
        if r < 0.06:
            rows.append(b'')
            continue
        lat, lon = lat_deg(), lon_deg()
        el = rnd.choice(['%d' % rnd.randint(0, 9000), '-777', '', 'x', '-12', '12.5', ' 300 '])
        cells = [rnd.choice(['1', '2', '', 'x', '77', '-3', ' 5 ', '180.000', '12abc', '99999999999', '4294967295', '4294967296', '0']), name(), ozi_angle(lat), ozi_angle(lon), '40000.0', '0', '1', '3', '0', '65535',
                 rnd.choice(['Kommentar', '', 'k\xf6ln']), '0', '0', '0', el, '6', '0', '17', '0', '10.0', '2', '', '', '']
        k = rnd.random()
        if k < 0.1:
            cells = cells[:rnd.randint(1, len(cells))]
        rows.append(encode_text(','.join(cells)))
    return eol().join(rows) + (eol() if maybe(0.8) else b'')


def utm_fields(lat, lon):
    zone = int((lon + 180) / 6) % 60 + 1
    letter = rnd.choice('CDEFGHJKLMNPQRSTUVWX' + ('abn' if maybe(0.2) else ''))
    e = rnd.randint(100000, 899999)
    n = rnd.randint(0, 9999999)
    return zone, letter, e, n


def fs_file():
    utm = maybe(0.3)
    rows = []
    if maybe(0.85):
        rows.append(pick(b'$FormatUTM', b'$FormatGEO', b'$FormatUTM extra', b'$Other') if True else b'')
        if rows[0].startswith(b'$FormatUTM'):
            utm = True
        else:
            utm = False
    for _ in range(rnd.randint(0, 8)):
        r = rnd.random()
        if r < 0.06:
            rows.append(b'$comment')
            continue
        if r < 0.1:
            rows.append(b'')
            continue
        lat, lon = lat_deg(), lon_deg()
        nm = encode_text(name())[:8].ljust(8)
        alt = rnd.choice(['%d' % rnd.randint(0, 3000), '', 'abc', '-12', '12.5', '+7'])
        desc = rnd.choice(['', 'Beschreibung', 'k\xf6ln'])
        if utm:
            z, l, e, n = utm_fields(lat, lon)
            body = bytearray(nm + b' ')
            loc = ('%02d%s %d %d ' % (z, l, e, n)).encode()
            body += loc
            body = body.ljust(32)
            body += alt.encode().ljust(6)[:6]
            body = body.ljust(38)
            body += encode_text(desc)
        else:
            body = bytearray(nm + b' ' + b' ')
            la = fs_angle(lat, True).encode()
            lo = fs_angle(lon, False).encode()
            body += la.ljust(17)
            body += lo.ljust(14)
            body += alt.encode().ljust(6)[:6]
            body = body.ljust(47)
            body += encode_text(desc)
        line = bytes(body)
        k = rnd.random()
        if k < 0.12:
            line = line[:rnd.randint(0, len(line))]
        elif k < 0.16:
            line = line.rstrip()
        rows.append(line)
    return eol().join(rows) + (eol() if maybe(0.8) else b'')


def compe_file():
    utm = maybe(0.3)
    rows = []
    if maybe(0.5):
        rows.append(b'B  Version')
    rows.append(b'G  WGS 84')
    rows.append(pick(b'U  1', b'U  0', b'U  1'))
    if rows[-1] == b'U  0':
        utm = True
    else:
        utm = False
    for _ in range(rnd.randint(0, 8)):
        r = rnd.random()
        if r < 0.08:
            rows.append(b'w  Waypoint,0,-1.0,16777215,255,0,0,7,,0.0,')
            continue
        if r < 0.12:
            rows.append(b'')
            continue
        if r < 0.15:
            rows.append(b'U  0' if maybe(0.5) else b'G x')
            continue
        lat, lon = lat_deg(), lon_deg()
        shortn = rnd.choice(['IT05FC', 'A', 'KAMPLI', 'x1', '', 'Ab_c'])
        alt = rnd.choice(['%d.000000' % rnd.randint(0, 3000), '0', '1425.5', 'abc', '', '-12'])
        com = rnd.choice(['Ahornach Sand, Ahornach LP', '', 'Kommentar', 'k\xf6ln', '  spaces'])
        sp = ' ' * rnd.choice([1, 1, 1, 2, 3])
        if utm:
            z, l, e, n = utm_fields(lat, lon)
            loc = '%d%s %d %d' % (z, l, e, n)
            if maybe(0.1):
                loc = loc.replace(' ', '', 1)
        else:
            loc = 'A%s%s %s' % (' ' if maybe(0.8) else '', compe_angle(lat, True), compe_angle(lon, False))
            if maybe(0.06):
                loc = loc[1:]
        pre = rnd.choice(['W', 'W', 'W', 'W ', 'w', ' W', 'X'])
        line = '%s%s%s%s%s%s 27-MAR-62 00:00:00 %s %s' % (pre, sp if pre != 'W ' else '', shortn, sp, loc, '', alt, com)
        if maybe(0.05):
            line = line.replace(' 27-MAR-62', '')
        if maybe(0.05):
            line = line.replace(' 00:00:00', '')
        b = encode_text(line)
        if maybe(0.1):
            b = b[:rnd.randint(0, len(b))]
        rows.append(b)
    return eol().join(rows) + (eol() if maybe(0.8) else b'')


FILES = {
    1: winpilot_file, 2: seeyou_file, 3: zander_file, 4: ozi_file, 5: fs_file, 6: compe_file,
}


def mutate(b):
    # Loeschen eines Leerzeichens zwischen zwei Zahlen kann eine 13-stellige UTM-Ostzahl erzeugen; Angle::AsDelta schleift dann
    # im Original (und in Rust) Milliarden Male -> kein Fehler der Portierung, nur ein Hänger des Prüfstands. Solche Ergebnisse verwerfen.
    out = mutate_roh(b)
    if re.search(rb'\d{11,}', out) and not re.search(rb'\d{11,}', b or b''):
        return b
    return out


def mutate_roh(b):
    if not b:
        return b
    b = bytearray(b)
    for _ in range(rnd.randint(1, 3)):
        k = rnd.random()
        i = rnd.randrange(len(b)) if b else 0
        if k < 0.4 and b:
            b[i] = rnd.choice([0x20, 0x2c, 0x22, 0x2e, 0x3a, 0x4e, 0x45, 0x30, 0x39, 0x80, 0xe4, 0xff, 0x41, 0x6d, 0x0d, 0x0a, 0x09, 0x2a, 0x5d, 0x5b, 0x2d, 0x7f])
        elif k < 0.6 and b:
            del b[i]
        elif k < 0.8:
            b.insert(i, rnd.choice([0x20, 0x2c, 0x22, 0x0a, 0x2e, 0x30, 0x80, 0xc3, 0xa4]))
        else:
            b = b[:i]
    return bytes(b)


def with_boundary(kind, body):
    """Fülle mit Leerzeilen so auf, dass die erste Datenzeile die Blockgrenze (16384) überspannt."""
    k = rnd.choice(list(range(0, 40)) + [100, 200, 500, 1000])
    lines = body.split(b'\n') if b'\n' in body else [body]
    # Kopf (Ozi 4 Zeilen, Zander/... keiner): Leerzeilen hinter dem Kopf einfügen
    head = 0
    if kind == 4:
        head = 4
    elif kind == 6:
        head = 2
    elif kind == 2 or kind == 5:
        head = 1
    head_b = b'\n'.join(lines[:head]) + (b'\n' if head else b'')
    rest = b'\n'.join(lines[head:])
    pad = BLOCK - k - len(head_b)
    if pad < 0:
        return body
    return head_b + b'\n' * pad + rest


def case_rd():
    ty = rnd.choice([1, 1, 2, 2, 2, 2, 3, 3, 4, 4, 5, 5, 6, 6, 1, 2, 2, 0])
    if ty == 0:
        body = seeyou_file()
    else:
        body = FILES[ty]()
    r = rnd.random()
    if r < 0.35:
        body = mutate(body)
    elif r < 0.5 and ty:
        body = with_boundary(ty, body)
    elif r < 0.53:
        # lange Zeile (über Pufferverdopplung), Namen mit 17000 Zeichen
        body = body + b'\n' + b'x' * rnd.choice([16383, 16384, 16385, 20000, 40000, 600000]) + b'\n'
        if maybe(0.5) and ty == 2:
            body = b'"' + b'A' * rnd.choice([16380, 16384, 30000]) + b'",c,d,4700.000N,00800.000E,1m,1,,,,\n'
    elif r < 0.55:
        body = b''
    mode = rnd.choice([0, 0, 0, 1, 2, 3, 4])
    origin = rnd.choice([0, 1, 2, 3, 4, 5])
    return 'rd %d %d %d %s' % (ty, origin, mode, hx(body))


def case_ft():
    name_ = rnd.choice(['a.dat', 'A.DAT', 'a.xcw', 'b.cup', 'b.CUP', 'c.wpz', 'c.WPZ', 'd.wpt', 'd.WPT', 'e.txt', 'noext', 'x.dat.bak', 'wpt', '.wpt',
                        'a.da', 'a.xcwz', 'f.Cup', 'g.wPt', 'g.wpT'])
    r = rnd.random()
    if r < 0.15:
        return 'ft %s -' % hx(name_)
    head = rnd.choice([b'OziExplorer Waypoint File Version 1.1\n', b'$FormatUTM\n', b'$FormatGEO\n', b'G  WGS 84\n', b'B  x\nG  WGS 84\n', b'B  x', b'B \nG  WGS 84',
                       b'junk', b'', b'$Format', b'G  WGS 8', b'B x\r\nG  WGS 84\r\n', b'\xef\xbb\xbfG  WGS 84', b' G  WGS 84'])
    c = head
    if maybe(0.1):
        c = b'\n' * rnd.choice([4090, 4095, 4096, 4100]) + head
    if maybe(0.1):
        c = b'B  ' + b'x' * rnd.choice([4090, 4093, 4094, 4096, 5000]) + b'\nG  WGS 84\n'
    return 'ft %s %s' % (hx(name_), hx(c))


def sp_text():
    """Freitext mit CR, LF, Anfuehrungszeichen und Komma (haeufig), fuer Namen/Code/Kommentar (CupWriter, CupParser)"""
    teile = ['A', 'b', 'x', ' ', '"', '"', '\r', '\n', '\r\n', ',', ',', '\u00fc']
    return ''.join(rnd.choice(teile) for _ in range(rnd.randint(0, 7)))


def wp_fields(allow_nonascii=False):
    lat, lon = lat_deg(), lon_deg()
    # Winkel als Bogenmaß (nativ)
    import math
    latn, lonn = math.radians(lat), math.radians(lon)
    if maybe(0.1):
        latn = rnd.choice([0.0, -0.0, 1e-9, 1.5707963267948966, -1.5707963267948966])
    elev = rnd.choice([0.0, 123.4, 1500.9, -50.7, 2147483.0, -2147483.0, 0.5, 99999.99, rnd.uniform(-500, 5000)])
    typ = rnd.randint(0, 19)
    org = rnd.randint(0, 5)
    nm = sp_text() if maybe(0.5) else rnd.choice([name(), 'Na"me', 'Na\r\nme', '"', '', 'Zürich', 'A, B'])
    sn = sp_text() if maybe(0.5) else rnd.choice([name(False)[:8], '', 'sh"ort'])
    cm = sp_text() if maybe(0.5) else rnd.choice(['', 'Kommentar', 'a"b', 'x\ny', 'Zeile\r\n', 'köln'])
    flags = rnd.randint(0, 31)
    rwd = rnd.choice([-1, -1, 0, 1, 90, 180, 270, 359])
    rwl = rnd.choice([-1, -1, 0, 1, 99, 800, 1000, 2500, 12345])
    fr = rnd.choice([-1, -1, 0, 118000, 122800, 136975, 121500, 117999, 137001, 122805])
    det = rnd.choice(['', 'Details'])
    oid = rnd.randint(0, 99999)
    return '%s %s %s %d %d %d %s %s %s %d %d %d %d %s %d' % (fb(lonn), fb(latn), fb(elev), rnd.randint(0, 1), typ, org, hx(nm), hx(sn), hx(cm), flags, rwd, rwl, fr, hx(det), oid)


def case_cw():
    n = rnd.randint(0, 6)
    return 'cw %d %d %s' % (n, rnd.randint(0, 5), ' '.join(wp_fields() for _ in range(n)))


def case_cp():
    cols = rnd.choice([1, 2, 5, 11, 14, 20])
    parts = []
    for _ in range(rnd.randint(0, 14)):
        r = rnd.random()
        nm = name()
        if r < 0.5:
            parts.append('"' + nm + '"')
        elif r < 0.6:
            parts.append('"Na,me"')
        elif r < 0.7:
            parts.append('"a""b"')
        elif r < 0.75:
            parts.append('')
        elif r < 0.8:
            parts.append('"unclosed')
        elif r < 0.85:
            parts.append('"x"y')
        elif r < 0.9:
            parts.append('  "sp"  ')
        else:
            parts.append(nm)
    line = ','.join(parts)
    if maybe(0.1):
        line = ''
    if maybe(0.1):
        line += ','
    return 'cp %d %s' % (cols, hx(line.encode('utf-8')))


def case_lu():
    n = rnd.randint(0, 12)
    return 'lu %d %s' % (n, ' '.join(str(rnd.randint(0, 6)) for _ in range(n)))


def simple_cup(count):
    rows = [b'name,code,country,lat,lon,elev,style,rwdir,rwlen,freq,desc']
    for i in range(count):
        lat, lon = rnd.uniform(46, 49), rnd.uniform(7, 11)
        nm = rnd.choice(WORDS) + str(i) + rnd.choice(['', ' x', 'A'])
        rows.append(('"%s",c%d,DE,%s,%s,%dm,%d,%s,%s,%s,desc' % (nm, i, cup_clean(lat, True), cup_clean(lon, False), rnd.randint(0, 2000), rnd.choice([1, 2, 3, 5, 7]),
                                                                 '%03d' % rnd.randint(0, 359), '%dm' % rnd.randint(300, 2000), '122.800')).encode())
    return b'\n'.join(rows) + b'\n'


def cup_clean(v, lat):
    a = abs(v)
    d = int(a)
    m = (a - d) * 60
    mm = int(m)
    f = int((m - mm) * 1000)
    return '%s%02d.%03d%s' % ('%02d' % d if lat else '%03d' % d, mm, f, ('S' if v < 0 else 'N') if lat else ('W' if v < 0 else 'E'))


def case_dt():
    cnt = rnd.randint(0, 5)
    cup = simple_cup(cnt)
    names = []
    for l in cup.split(b'\n')[1:]:
        if l.startswith(b'"'):
            names.append(l.split(b'"')[1].decode())
    lines = []
    if maybe(0.15):
        lines.append('Vorspann ohne Kopf')
    for _ in range(rnd.randint(0, 6)):
        nm = rnd.choice(names) if names and maybe(0.8) else 'Unbekannt'
        r = rnd.random()
        if r < 0.1:
            nm = nm.upper()
        if r > 0.95:
            nm = 'N' * 210
        lines.append('[%s]%s' % (nm, rnd.choice(['', ' x'])))
        for _ in range(rnd.randint(0, 5)):
            k = rnd.random()
            if k < 0.25:
                lines.append(rnd.choice(['image=', 'IMAGE=', 'Image=']) + rnd.choice(['a.jpg', 'b.png', 'köln.jpg', '']))
            elif k < 0.45:
                lines.append(rnd.choice(['file=', 'FILE=', 'File=']) + rnd.choice(['a.pdf', 'b.txt', '']))
            elif k < 0.55:
                lines.append('')
            elif k < 0.6:
                lines.append('images=notprefix')
            elif k < 0.65:
                lines.append('[nochmal]')
            else:
                lines.append(rnd.choice(['Text ', 'Tower 118.1 ', 'Piste 09/27 ']) + name())
    body = (eol().decode().join(lines) + eol().decode() * (1 if maybe(0.8) else 0)).encode('utf-8')
    if maybe(0.12):
        body = body.replace(b'\n', b'\n\n', 1)
    if maybe(0.1):
        # latin-1
        body = body.decode('utf-8').encode('latin-1', 'replace')
    if maybe(0.25):   # Zeilen aus lauter Hochbytes (Latin-1-Umwandlung scheitert) und Kopfzeile ohne ']'
        ex = rnd.choice([b'image=\xe4\xf6\xfc', b'file=\xe4\xf6\xfc', b'\xe4\xf6\xfc', b'[offen', b'[' + b'z' * 250, b'IMAGE=\xe4', b'File=\xe4\xe4'])
        body = (body + b'\n' + ex + b'\n') if maybe(0.5) else (ex + b'\n' + body)
    if maybe(0.1):   # UTF-8-Kennung (BOM) legt die Zeichenkodierung fest, danach ungueltiges UTF-8 in Bild-/Datei-/Textzeile
        body = b'\xef\xbb\xbf' + rnd.choice([b'', b'[x]\n']) + rnd.choice([b'image=', b'file=', b'']) + rnd.choice([b'\xe4\xf6', b'a\xffb', b'ok']) + b'\n' + body
    if maybe(0.08) and body:
        # Blockgrenze: Details-Datei mit Leerzeilen davor
        k = rnd.randint(0, 30)
        body = b'\n' * (BLOCK - k) + body
    return 'dt %s %s' % (hx(cup), hx(body))


def ftype_pre():
    return rnd.random() < 0.6


FLC = [0]


def case_fl():
    cnt = rnd.randint(0, 12)
    cup = simple_cup(cnt)
    if maybe(0.5):
        cup = b'WP\n' + winpilot_file()   # k2e2: Start-/Zielpunkt-Flags nur ueber WinPilot setzbar
    # Typen / Flags über Stil: bereits in simple_cup (1,2,3,5,7) - turn_point immer gesetzt
    nm = rnd.choice(['', '', '', '', 'A', 'a', 'Alpha', 'al', 'Mont', 'x', 'Seeeeeeeeeeeeeeee', 'ob'])
    if ftype_pre():
        nm = ''
    dist = rnd.choice([0.0, 0.0, 0.0, 0.0, 50000.0, 200000.0, 1000000.0, -5.0])
    d = rnd.choice([-1.0] * 8 + [0.0, 0.5, 1.5, 3.0, 6.0, 0.3, 1.0, 2.0, 4.0, 5.0])
    ftype = rnd.choice(list(range(0, 13)) + [0] * 8 + [3] * 3 + [2, 2, 1] + [4] * 5 + [6] * 5 + [4] * 6 + [5] * 6 + [12] * 4 + [7] * 3 + [8, 9, 10, 11] * 2)
    FLC[0] += 1
    if FLC[0] % 2 == 0:
        ftype = (FLC[0] // 2) % 13   # k2e2: jeden Typfilter reihum sicher treffen
    lon = rnd.choice([0.15, 0.17, 0.2, 0.14]) if True else 0
    lat = rnd.choice([0.82, 0.8, 0.84])
    return 'fl %s %s %s %s %d %s %s %d %d %d' % (hx(cup), hx(nm), fb(dist), fb(d), ftype, fb(lon), fb(lat), rnd.randint(0, 2), rnd.randint(0, 1), rnd.randint(0, 3))


def sc_text():
    r = rnd.random()
    base = rnd.choice(['', 'abc', 'K\u00f6ln', 'Z\u00fcrich 1', '\u20ac x', 'plain ascii text'])
    if r < 0.25:
        return base.encode('utf-8')
    if r < 0.45:
        return b'\xef\xbb\xbf' + base.encode('utf-8')
    if r < 0.65:
        return base.encode('latin-1', 'replace')
    if r < 0.75:
        return base.encode('latin-1', 'replace') + bytes([rnd.randint(0x80, 0xff)])
    if r < 0.85:
        return b'ab\x00' + base.encode('utf-8')
    if r < 0.92:
        return b'\xff\xfe' + base.encode('latin-1', 'replace')
    return bytes(rnd.randint(0, 255) for _ in range(rnd.randint(0, 12)))


def case_sc():
    return 'sc %d %d %s %s' % (rnd.randint(0, 2), rnd.randint(0, 1), hx(sc_text()), hx(sc_text()))


def case_rwlen():
    rows = [b'name,code,country,lat,lon,elev,style,rwdir,rwlen,freq,desc']
    for k in range(rnd.randint(1, 6)):
        ln = '%s%s' % (rnd.choice(['10', '3.5', '0', '250', '1']), rnd.choice(['m', 'M', 'ft', 'FT', 'nm', 'NM', 'ml', 'ML', 'Ft', 'x', '']))
        el = '%s%s' % (rnd.choice(['100', '5.5', '0', '-3']), rnd.choice(['m', 'M', 'ft', 'FT', 'x']))
        if maybe(0.4):
            rows.append(('"N%d","c","DE",5000.000N,00800.000E,%s,5,%s' % (k, el, rnd.choice(['090', '360', '0', '45']))).encode())   # genau 8 Spalten, Richtung als letzte
        else:
            rows.append(('"N%d","c","DE",5000.000N,00800.000E,%s,5,090,%s,122.800,"d"' % (k, el, ln)).encode())
    return 'rd 2 %d 0 %s' % (rnd.randint(0, 5), hx(b'\n'.join(rows) + b'\n'))


import k2e_fehlerproben
PROBEN = k2e_fehlerproben.proben()


def case_hand():
    """Handgebaute Randfaelle der Dateileser (Zweige, die Zufall kaum trifft)."""
    k = rnd.randrange(10)
    if k == 9:   # Namens-/Kommentarfeld aus Hochbytes: Latin-1-Umwandlung meldet einen Fehler (je Format)
        ty, _, body = rnd.choice(PROBEN)
        return 'rd %d %d %d %s' % (ty, rnd.randint(0, 5), rnd.choice([0, 0, 1]), hx(body))
    if k == 8:   # Latin-1 aus lauter Hochbytes: der Puffer (2 * Laenge) reicht nicht fuer das NUL der Quelle
        t = bytes(rnd.randint(0x80, 0xff) for _ in range(rnd.randint(1, 6)))
        return 'sc 2 1 %s %s' % (hx(t), hx(rnd.choice([t, b'a' + t, t + b'a'])))
    if k == 0:   # SeeYou: Breite ohne Grad/Minuten, Bruchteil mit Nichtziffern, Stil nicht numerisch
        lat = rnd.choice(['.123N', '5000.abcN', '5000.12N', 'xx00.000N', '5000.000N'])
        sty = rnd.choice(['x', '5', '', '4x'])
        rows = [b'name,code,country,lat,lon,elev,style,rwdir,rwlen,freq,desc',
                ('"A","c","DE",%s,00800.000E,100m,%s,090,800m,122.800,"d"' % (lat, sty)).encode(),
                ('"B","c","DE",5000.000N,%s,100m,%s' % (rnd.choice(['.123E', '00800.abcE']), sty)).encode()]
        return 'rd 2 %d 0 %s' % (rnd.randint(0, 5), hx(b'\n'.join(rows) + b'\n'))
    if k == 1:   # FS Grad: Minuten bzw. Sekunden keine Zahl
        a = rnd.choice(['N50 xx 00.0', 'N50 30 xx', 'Nxx 30 00.0', 'X50 30 00.0', 'N50', 'N50 30'])
        line = b'NAME     ' + (a.encode()).ljust(17) + b'E008 00 00.0'.ljust(14) + b'100'
        return 'rd 5 %d 0 %s' % (rnd.randint(0, 5), hx(b'$FormatGEO\n' + line + b'\n'))
    if k == 2:   # FS UTM: Zone keine Zahl, Ost-/Nordwert keine Zahl
        loc = rnd.choice(['xx N 1 2 ', '32U x 2 ', '32U 500000 x ', '32U 500000 5000000 ', '32'])
        line = b'NAME      ' + loc.encode() + b'      100'
        return 'rd 5 %d 0 %s' % (rnd.randint(0, 5), hx(b'$FormatUTM\n' + line + b'\n'))
    if k == 3:   # WinPilot: Bruchteil mit Nichtziffern
        lat = rnd.choice(['47:30.ab', '47:30.0x0', '47:30.000', '47:x0.000', 'x:30.000', '47:30.12345', '47:30:5x'])
        line = ('1,%sN,008:00.000E,100M,A,Name,0927' % lat).encode()
        return 'rd 1 %d 0 %s' % (rnd.randint(0, 5), hx(line + b'\n'))
    if k == 4:   # CompeGPS: Name nur Leerzeichen, kein Leerzeichen, UTM-Teile fehlen
        rows = [b'G  WGS 84', b'U  %d' % rnd.randint(0, 2), rnd.choice([b'W ', b'W  ', b'W   x', b'Wname', b'W name', b'W  name  '])]
        return 'rd 6 %d 0 %s' % (rnd.randint(0, 5), hx(b'\n'.join(rows) + b'\n'))
    if k == 5:   # Ozi: Hoehe -777, riesig, leer
        el = rnd.choice(['-777', '99999999999', '', '-1', '1e3', '4294967296', '-2147483648', '2147483648'])
        cells = ['1', 'N', '47.5', '8.5', '40000.0', '0', '1', '3', '0', '65535', 'k', '0', '0', '0', el, '6']
        rows = [b'OziExplorer Waypoint File Version 1.1', b'WGS 84', b'Reserved 2', b'Reserved 3', ','.join(cells).encode()]
        return 'rd 4 %d 0 %s' % (rnd.randint(0, 5), hx(b'\n'.join(rows) + b'\n'))
    if k == 6:   # Zander: Namen genau 12, kurze Zeilen
        nm = rnd.choice([b'abcdefghijkl', b'abcdefghijklm', b'a\tb', b'   ', b'\t'])
        line = (nm.ljust(13) + b'N 47 30 00 E 008 00 00 ').ljust(30) + b'1000 ' + b'x'
        return 'rd 3 %d 0 %s' % (rnd.randint(0, 5), hx(line + b'\n'))
    nm = rnd.choice(['', 'a', 'x' * 30])
    return 'rd 2 %d 0 %s' % (rnd.randint(0, 5), hx(('"%s","c","DE",5000.000N,00800.000E,100m,1' % nm).encode() + b'\n'))


GEN = [(case_hand, 0.05), (case_rd, 0.49), (case_rwlen, 0.04), (case_ft, 0.06), (case_cw, 0.08), (case_cp, 0.07), (case_lu, 0.02), (case_dt, 0.08), (case_fl, 0.07), (case_sc, 0.04)]

for i in range(N):
    x = rnd.random()
    acc = 0.0
    for g, p in GEN:
        acc += p
        if x < acc:
            break
    print(g())
