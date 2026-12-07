# SPDX-License-Identifier: GPL-2.0-or-later
# Uebersetzt aus OpenSoar/XCSoar (Copyright The XCSoar Project)
# Handgebaute Dateien je Format, deren Namens-/Kommentarfeld nur aus Hochbytes besteht: die Latin-1-Umwandlung
# (std::string_view-Fassung, Puffer 2 * Laenge) meldet dann "Latin-1 to UTF-8 conversion failed". So wird jede
# Fehlerweitergabe (`?`) der Dateileser erreicht. Rueckgabe: Liste (Dateityp 1..6, Endung, Bytes).
H = b'\xe4\xf6\xfc'


def proben():
    out = []
    wp = b'1,4730:30.000N,00800:00.000E,100M,A,%s,0927\n'
    out.append((1, b'.dat', wp % H))
    out.append((1, b'.dat', b'1,4730:30.000N,00800:00.000E,100M,A,Name,' + H + b'\n'))
    hdr = b'name,code,country,lat,lon,elev,style,rwdir,rwlen,rwwidth,freq,desc,userdata,pics\n'
    cells = [b'N', b'c', b'DE', b'5000.000N', b'00800.000E', b'100m', b'5', b'090', b'800m', b'30', b'122.800', b'd', b'u', b'a.jpg']
    for i in (0, 1, 11, 12, 13):
        c = list(cells)
        c[i] = H if i != 13 else b'a.jpg;' + H
        out.append((2, b'.cup', hdr + b','.join(c) + b'\n'))
    for i, v in ((5, b'1' + H + b'm'), (5, b'1' + H), (8, b'8' + H + b'm'), (8, b'8' + H), (3, b'5' + H + b'N')):   # Hoehe mit Nicht-UTF-8-Bytes (parse_decimal)
        c = list(cells)
        c[i] = v
        out.append((2, b'.cup', hdr + b','.join(c) + b'\n'))
    # Zander: Feld nur aus Hochbytes laesst Convert scheitern, ParseString ist im Original noexcept -> std::terminate; nicht vergleichbar, daher keine Probe.
    ozi = [b'OziExplorer Waypoint File Version 1.1', b'WGS 84', b'Reserved 2', b'Reserved 3']
    oc = [b'1', b'N', b'47.500000', b'8.500000', b'40000.0', b'0', b'1', b'3', b'0', b'65535', b'k', b'0', b'0', b'0', b'100', b'6']
    for i in (1, 10):
        c = list(oc)
        c[i] = H
        out.append((4, b'.wpt', b'\n'.join(ozi + [b','.join(c)]) + b'\n'))
    c = list(oc)
    c[2] = b'47.' + b'5' * 45   # Spalte mit mindestens 40 Zeichen
    out.append((4, b'.wpt', b'\n'.join(ozi + [b','.join(c)]) + b'\n'))
    out.append((5, b'.wpt', b'$FormatGEO\n' + b'\xe4' * 8 + b'  ' + b'N  47 30 0.00'.ljust(17) + b'e 8 15 0.00'.ljust(14) + b'100'.ljust(6) + b'x\n'))
    out.append((5, b'.wpt', b'$FormatGEO\n' + b'Name'.ljust(8) + b'  ' + b'N  47 30 0.00'.ljust(17) + b'e 8 15 0.00'.ljust(14) + b'100'.ljust(6) + H + b'\n'))
    out.append((5, b'.wpt', b'$FormatUTM\n' + b'Name'.ljust(8) + b' 32D 264470 1899280 '.ljust(24) + b'100'.ljust(6) + H + b'\n'))
    geo = b'Name      %s  %s' + b'100'.ljust(6) + b'x\n'
    for la in (b'N  47x30 0.00', b'N  47 30x0.00', b'N  47 30 0.00x', b'N  x7 30 0.00', b'X  47 30 0.00', b'N  47 30 0.0 ', b'N 47 30 0.00 '):
        out.append((5, b'.wpt', b'$FormatGEO\n' + b'Name      ' + la.ljust(17) + b'e 8 15 0.00'.ljust(14) + b'100'.ljust(6) + b'x\n'))
    utm = lambda z: b'$FormatUTM\n' + b'Name     ' + z.ljust(25) + b'100'.ljust(6) + b'x\n'
    for z in (b'32D 264470 1899280 ', b'32D 26x470 1899280 ', b'32D 264470 18992x0 ', b'32D x 1899280 ', b'x2D 264470 1899280 ', b'32D 264470 ', b'32D 264470 1899280'):
        out.append((5, b'.wpt', utm(z)))
    # Winkel mit Zeichen vor dem Hemisphaerenbuchstaben (Grad-Zeichen als Latin-1 bzw. UTF-8)
    for tl in (b'N\xb0', b'Nx'):   # Zeichen hinter dem Hemisphaerenbuchstaben (found schon gesetzt)
        out.append((6, b'.wpt', b'G  WGS 84\nU  1\nW  Name A 47.500000' + tl + b' 8.250000E 27-MAR-62 00:00:00 100.000000 K\n'))
    for dg in (b'\xb0', b'\xc2\xba', b'x'):
        out.append((6, b'.wpt', b'G  WGS 84\nU  1\nW  Name A 47.500000' + dg + b'N 8.250000' + dg + b'E 27-MAR-62 00:00:00 100.000000 K\n'))
    out.append((6, b'.wpt', b'G  WGS 84\nU  1\nW  ' + H + b' A 47.500000N 8.250000E 27-MAR-62 00:00:00 100.000000 Kommentar\n'))
    out.append((6, b'.wpt', b'G  WGS 84\nU  1\nW  Name A 47.500000N 8.250000E 27-MAR-62 00:00:00 100.000000 ' + H + b'\n'))
    return out
