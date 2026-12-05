#!/usr/bin/env python3
# Testeingaben fuer drv_k2d_cup (SeeYou-CUP: Wegpunkte + Related Tasks). Aufruf: gen_k2d_cup.py [anzahl]
# Befehle: get (TaskFileSeeYou::GetTask), list (GetList), wps (alle Wegpunkte der Datei)
import sys
from k2d_gen import *
from k2d_gegen import gegen
N = int(sys.argv[1]) if len(sys.argv) > 1 else 2000
def lat_s(v=None, bad=False):
    v = rr() * 170 - 85 if v is None else v
    if rr() < 0.04 and not bad: return ch(["9000.000N", "9500.000N", "9100.000N", "9000.000S", "8959.999N", "8959.999S"])
    s = "N" if v >= 0 else "S"; v = abs(v)
    d = int(v); m = (v - d) * 60; mm = int(m); fr = int((m - mm) * 1000)
    t = "%02d%02d.%03d%s" % (d, mm, fr, s)
    if bad:
        t = ch([t[:-1], t[:-1] + "X", t.replace(".", ""), t[:-4] + "0" + t[-4:], t.replace(".", ".5"), "", "9500.000N", "9000.001N", "0000.0000N", "abc", "-" + t, t + "N", t.lower()])
    return t
def lon_s(v=None, bad=False):
    v = rr() * 350 - 175 if v is None else v
    if rr() < 0.04 and not bad: return ch(["18000.000E", "18500.000E", "18000.000W", "17959.999W", "17959.999E", "18100.000W"])
    s = "E" if v >= 0 else "W"; v = abs(v)
    d = int(v); m = (v - d) * 60; mm = int(m); fr = int((m - mm) * 1000)
    t = "%03d%02d.%03d%s" % (d, mm, fr, s)
    if bad:
        t = ch([t[:-1], t[:-1] + "X", t.replace(".", ""), "18100.000E", "18000.001E", "17959.999W", "00000.000E", "00000.000W", "0000.000E", "", "1x"])
    return t
def alt_s():
    k = ri(0, 9)
    if k == 0: return ""
    if k == 1: return ch(["abc", "m", "ft", "12", "12 m", "1,5m", "-", "5.5.5m", "1e3m"])
    v = rr() * 4000 - 100
    return ch(["%.1fm", "%.1fM", "%.0fft", "%.1fFT", "%.3fm", "%.0fm"]) % v
def dist_s():
    k = ri(0, 8)
    if k == 0: return ""
    if k == 1: return ch(["abc", "m", "0m", "-5m", "30000m", "30001m", "12", "1e3m", "5,5m"])
    v = rr() * 3000
    f = ch(["%.0fm", "%.1fM", "%.2fnm", "%.2fNM", "%.2fml", "%.2fML", "%.0fft", "%.0fFT", "%.3fm"])
    if "nm" in f or "NM" in f or "ml" in f or "ML" in f: v = rr() * 15   # sonst ueber 30000 m und verworfen
    return f % v
def rwdir_s():
    return ch(["", "0", "90", "180", "270", "359", "360", "361", "-1", "abc", "1e2", "45.5", str(ri(0, 400))])
def freq_s():
    return ch(["", "123.500", "122.5", "118.000", "abc", "123", "0", "999.999", "136.975", "123,500", "123.5000"])
def style_s():
    if rr() < 0.4: return ch(["2", "3", "4", "5"])   # landbare Punkte: Bahn, Frequenz
    return ch(["", "0", "1", "2", "3", "4", "5", "6", "7", "8", "9", "10", "11", "12", "13", "14", "15", "16", "17", "18", "19", "20", "21", "22", "99", "x", "-1", str(ri(0, 25))])
def name_s():
    k = ri(0, 12)
    if k == 0: return ""
    if k == 1: return "Ort, Nord"
    if k == 2: return 'Say "hi"'
    if k == 3: return " lead"
    if k == 4: return "trail "
    if k == 5: return "Café"
    if k == 6: return "*komm"
    if k == 7: return "Hotspot x"
    return "".join(ch("ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghij0123456789 -_") for _ in range(ri(1, 12))).strip() or "N"
def quote(s, force=None):
    need = any(c in s for c in ',"') or s != s.strip() or force
    if not need and rr() < 0.8: return s
    return '"' + s.replace('"', '""') + '"'
NAMEPOOL = ["Start", "TP1", "Ziel", "Alpha", "Berg", "Bonn", "X Y", "Landung", "Take Off", "Ort, Nord", "Café", "Ost", "West", "Sued"]
CLEAN = [False]
NT = [0]
def wp_line(name, newfmt, bad=0.08):
    if CLEAN[0]: bad = 0.0
    f = [quote(name), quote(ch(["", "AB1", "Code", "X"])), ch(["", "DE", "FR"]),
         lat_s(None, rr() < bad), lon_s(None, rr() < bad), alt_s(), style_s(), rwdir_s(), dist_s()]
    if newfmt: f.append(ch(["", "18m", "20.0m", "x"]))
    f.append(freq_s())
    f.append(quote(ch(["", "Beschr", "Hotspot", "Hotspot, x", "Text mit \"q\""])))
    if newfmt:
        f.append(quote(ch(["", "u"]))); f.append(quote(ch(["", "a.jpg", "a.jpg;b.png", ";", "x"])))
    elif rr() < 0.3: f.append("extra")
    if rr() < 0.1 and not CLEAN[0]: f = f[:ri(1, len(f))]
    return ",".join(f)
def header(newfmt):
    if newfmt: return "name,code,country,lat,lon,elev,style,rwdir,rwlen,rwwidth,freq,desc,userdata,pics"
    return ch(["name,code,country,lat,lon,elev,style,rwdir,rwlen,freq,desc", "Title,Code,Country,Latitude,Longitude,Elevation,Style,Direction,Length,Frequency,Description", "name,code,country,LAT,lon"])
def oz_preset(i):
    # Standardformen (Keyhole, BGA-Feld, BGA-Option, Sektoren) mit Abweichungen an den Toleranzgrenzen (2.0)
    k = ri(0, 5)
    j = lambda b: b + ch([0, 0, 0, 1, -1, 1.5, -1.5, 2, -2, 2.5, 3])
    if k == 0: a1, r1, a2, r2 = 45, 10000, 180, 500
    elif k == 1: a1, r1, a2, r2 = 45, 20000, 180, 500
    elif k == 2: a1, r1, a2, r2 = 90, 10000, 180, 500
    elif k == 3: a1, r1, a2, r2 = 180, 500, 0, 0
    elif k == 4: a1, r1, a2, r2 = ch([30, 45, 90, 180]), ch([500, 3000, 10000, 20000]), ch([0, 180, 90]), ch([0, 500, 1000])
    else: a1, r1, a2, r2 = 180, 10000, 180, 500
    if k <= 2 and rr() < 0.6:
        # genau EIN Feld an der Toleranzgrenze, alle anderen exakt (trifft die UND-Ketten von Keyhole/BGA einzeln)
        jf = ri(0, 3); jj = lambda b, f: j(b) if f == jf else b
        p = ["Style=%s" % ch(["0", "1", "2", "3", "4"]), "R1=%sm" % jj(r1, 0), "A1=%s" % jj(a1, 1),
             "R2=%sm" % jj(r2, 2), "A2=%s" % jj(a2, 3), "A12=%s" % ch(["0", "90", "180"])]
        if rr() < 0.4: random.shuffle(p)
        return "ObsZone=%s,%s" % (i, ",".join(p))
    p = ["Style=%s" % ch(["0", "1", "2", "3", "4", "1", "2", "3"]),
         "R1=%sm" % j(r1) if rr() < 0.8 else "R1=%s" % j(r1),
         "A1=%s" % (str(j(a1)) if rr() < 0.7 else str(a1)),
         "R2=%sm" % j(r2), "A2=%s" % j(a2), "A12=%s" % ch(["0", "90", "180", "270", "45", "359", "123"])]
    if rr() < 0.3: p.append("Line=%s" % ch(["1", "0"]))
    if rr() < 0.3: p.append("Reduce=%s" % ch(["1", "0"]))
    if rr() < 0.2: p.append("MaxAlt=%s" % ch(["1500m", "5000ft", "300.7m"]))
    if rr() < 0.4: random.shuffle(p)
    return "ObsZone=%s,%s" % (i, ",".join(p))
def ozline(i):
    if rr() < 0.35: return oz_preset(i)
    p = []
    if rr() < 0.8: p.append("Style=%s" % ch(["0", "1", "2", "3", "4", "0", "1", "2", "3", "4", "", "x", "5", "7"]))
    if rr() < 0.8: p.append("R1=%s" % ch(["500m", "500", "10000m", "10000", "20000", "3000m", "m", "", "x", "123456", "1500m", "35000m", "9999m", "10001m", "-5"]))
    if rr() < 0.7: p.append("A1=%s" % ch(["180", "45", "90", "0", "360", "12", "44", "46", "47", "-1", "x", "", "720", "30", "359"]))
    if rr() < 0.5: p.append("R2=%s" % ch(["200m", "500m", "500", "300", "x", "501", "502", "499", "1000m"]))
    if rr() < 0.5: p.append("A2=%s" % ch(["180", "0", "90", "179", "181", "182", "x", "30", "270"]))
    if rr() < 0.7: p.append("A12=%s" % ch(["0", "90", "180", "270", "45", "359", "x", "123"]))
    if rr() < 0.5: p.append("MaxAlt=%s" % ch(["1500m", "1500", "5000ft", "1234.5m", "0", "x", "ft", "m", "-100m", "12000FT", "300.7m"]))
    if rr() < 0.5: p.append("Line=%s" % ch(["1", "0", "", "x", "1x", "true"]))
    if rr() < 0.5: p.append("Reduce=%s" % ch(["1", "0", "", "x"]))
    if rr() < 0.1: p.append(ch(["Foo=1", "style=1", "R1", "Style", ""]))
    random.shuffle(p) if rr() < 0.3 else None
    idx = ch([str(i), str(i), str(i), "x", "", "30", "29", "99", "-1", "0" + str(i), "99999999999999999999", "18446744073709551616"])
    return "ObsZone=%s,%s" % (idx, ",".join(p))
def options():
    p = []
    if rr() < 0.7: p.append("NoStart=%s" % ch(["12:00:00", "00:00", "24:00:00"]))
    if rr() < 0.8: p.append("TaskTime=%s" % ch(["01:30:00", "02:45:17", "00:59:59", "13:07:41", "03:15:30", "00:01:01", "01:30:00", "02:45", "11:23", "01:30:00", "04:05:06", "23:59:59", "05:07:08", "08:53:21"] if CLEAN[0] and rr() < 0.7 else ["01:30:00", "01:ab", "01:30:ab", "01:ab:00", "02:00", "00:00", "99:99:99", "03:15:30", "1:00", "01", "01:3", "01:30:0", "01:30:00x", "01-30", "ab:cd", "23:59:59", "24:00:00", "0130", "", "05:00:00 ", "100:00:00"]))
    if rr() < 0.7: p.append("WpDis=%s" % (ch(["True", "False", "False", "False", "false", "", "x", "False "]) if not CLEAN[0] else ch(["False", "False", "True", "false"])))
    if rr() < 0.3: p.append("MinDis=True")
    if rr() < 0.3: p.append("Foo=1")
    random.shuffle(p) if rr() < 0.3 else None
    return ("Options," if CLEAN[0] and rr() < 0.9 else ch(["Options,", "Options,", "options,", "Options"])) + ",".join(p)
def task_lines(wpnames):
    n = ch([0, 1, 2, 3, 3, 4, 5, 6, 7, 10, 28, 29, 30, 31, 33])
    if CLEAN[0]: n = ch([1, 2, 3, 3, 4, 5, 6, 7, 10, 27, 28])
    names = [ch(wpnames) if (CLEAN[0] or rr() < 0.92) else ch(["Unbekannt", "", " ", "start"]) for _ in range(n + 4)]
    row = [quote(ch(["Task", "Mein Task", "T,1", ""]), True)] + [quote(x, True) if rr() < 0.7 else x for x in names]
    if rr() < 0.15 and not CLEAN[0]:
        k = ri(1, len(row)); row = row[:k]
    if rr() < 0.1 and len(row) > 3 and not CLEAN[0]: row[ri(2, len(row) - 1)] = ""
    out = [",".join(row) if rr() < 0.9 else "," + ",".join(row[1:])]
    if rr() < (0.92 if CLEAN[0] else 0.7): out.append(options())
    for i in range(ri(0, n + 2)):
        out.append(ozline(i))
    random.shuffle(out[1:]) if rr() < 0.2 else None
    if rr() < 0.15: out.insert(ri(1, len(out)), "")
    return out
def doc():
    NT[0] = 0
    CLEAN[0] = rr() < 0.65
    newfmt = rr() < 0.5
    wpn = []
    lines = []
    if rr() < 0.85: lines.append(header(newfmt))
    for _ in range(ri(3, 14) if CLEAN[0] else ri(0, 14)):
        nm = ch(NAMEPOOL) if rr() < 0.6 else name_s()
        if CLEAN[0] and (not nm.strip() or nm.startswith('*')): nm = 'Ort'
        if nm and not nm.startswith("*") and nm not in wpn: wpn.append(nm)
        lines.append(wp_line(nm, newfmt))
        if rr() < 0.08: lines.append(ch(["", "* Kommentar", "*", " ", ",", ",,,"]))
    wpn = wpn or ["Start"]
    if rr() < 0.92:
        lines.append("-----Related Tasks-----" if CLEAN[0] and rr() < 0.9 else ch(["-----Related Tasks-----", "-----Related Tasks-----", "-----related tasks-----", "-----Related Tasks----", '"-----Related Tasks-----"', "-----Related Tasks-----,x"]))
        NT[0] = ch([1, 1, 2, 3, 0]) if not CLEAN[0] else ch([1, 1, 2, 3])
        for _ in range(NT[0]): lines += task_lines(wpn)
    return lines
def to_bytes(lines):
    e = ch([b"\n", b"\r\n"])
    data = b""
    for l in lines:
        enc = l.encode(ch(["utf-8", "utf-8", "utf-8", "latin-1"])) if all(ord(c) < 256 for c in l) else l.encode("utf-8")
        data += enc + (e if (CLEAN[0] or rr() < 0.9) else ch([b"\n", b"\r\n", b"\r"]))
    if rr() < 0.15: data = data.rstrip(b"\r\n")
    if rr() < 0.12: data = b"\xef\xbb\xbf" + data
    return data
def pad_to(data, size):
    # Kommentarzeilen am Anfang, damit die Dateigroesse (Lesepuffer 16384) an einer Grenze liegt
    need = size - len(data)
    if need < 0: return data
    pre = b""
    while need > 0:
        k = min(need, ri(2, 200)) if need > 2 else need
        if k == 1: pre += b"\n"; need -= 1; continue
        pre += b"*" + b"x" * (k - 2) + b"\n"; need -= k
    return pre + data
def nulein(data):
    # NUL-Byte an Zeilenanfang + 0..6 einfuegen (C-Code sieht die Zeile bis zum NUL)
    ps = [i + 1 for i, c in enumerate(data) if c == 10] + [0]
    p = min(len(data), ch(ps) + ri(0, 6))
    return data[:p] + b"\x00" + data[p:]
def feldbruch(data, bom):
    # Ein Feld einer Zeile verfaelschen: Nicht-UTF-8-Byte, Zahlenueberlauf, Bruchteil; optional mit BOM (erzwingt UTF-8-Pruefung)
    ls = data.split(b"\n")
    for _ in range(ri(1, 3)):
        i = ri(0, len(ls) - 1)
        cand = [x for x in range(len(ls)) if ls[x].count(b",") >= 5]
        if cand and rr() < 0.8: i = ch(cand)
        tl = [x for x in range(len(ls)) if ls[x][:1] == b'"']
        if tl and rr() < 0.2: i = ch(tl)
        fs = ls[i].split(b",")
        j = ri(0, min(len(fs) - 1, 13)) if rr() < 0.8 else ri(0, len(fs) - 1)
        if rr() < 0.25:
            fs = ls[i].split(b",")
            if len(fs) > 4:
                fs[ch([3, 4])] = ch([b"5230.a12N", b"5230.1b2E", b"1330.x9zS", b"01330.12\xe4W", b"5230.12\xe4N", b"0.abcN"])
                ls[i] = b",".join(fs)
            continue
        v = ch([b"\xe4", b"\xe4", b"x\xe4y", b"99999999999999999999", b"4294967296", b"1.\xe4", b".ab", b"12345678901.5", b"\xc3\x28", b"\xff"])
        fs[j] = v if rr() < 0.5 else fs[j] + v
        ls[i] = b",".join(fs)
    data = b"\n".join(ls)
    return (b"\xef\xbb\xbf" + data) if bom else data
PFZ = [0]
PFD = [
    b'\xef\xbb\xbfname,code,country,lat,lon,elev,style,rwdir,rwlen,freq,desc\n"A",,,5230.123N,01330.123E,100m,1,,,,\n"B",,,5231.123N,01331.123E,100m,1,,,,\n"C",,,5232.123N,01332.123E,100m,1,,,,\n"D",,,5233.123N,01333.123E,100m,1,,,,\n-----Related Tasks-----\n"T\xe4sk","A","B","C","D"\n',
    b'name,code,country,lat,lon,elev,style,rwdir,rwlen,freq,desc\n"A",,,5230.123N,01330.123E,100m,1,,,,\n-----Related Tasks-----\n"T\xe4sk","A"\n',
    b'name,code,country,lat,lon,elev,style,rwdir,rwlen,freq,desc\n"A",,,5230.123N,01330.123E,100m,1,,,,\n-----Related Tasks-----\n"\xef\xbb\xbfT\xe4sk","A"\n',
    b'name,code,country,lat,lon,elev,style,rwdir,rwlen,freq,desc\n"A",,,5230.123N,01330.123E,100m,1,,,,\n"B",,,9100.000N,01331.123E,100m,1,,,,\n"C",,,5232.123N,01332.123E,100m,1,,,,\n"D",,,5233.123N,01333.123E,100m,1,,,,\n-----Related Tasks-----\n"T","A","B","C","D"\n',
    b'name,code,country,lat,lon,elev,style,rwdir,rwlen,freq,desc\n"A",,,5230.123N,01330.123E,100m,1,,,,\n"B",,,5231.123N,18100.000E,100m,1,,,,\n"C",,,5232.123N,01332.123E,100m,1,,,,\n"D",,,5233.123N,01333.123E,100m,1,,,,\n-----Related Tasks-----\n"T","A","B","C","D"\n',
    b'name,code,country,lat,lon,elev,style,rwdir,rwlen,freq,desc\n"A",,,5230.123N,01330.123E,100m,1,,,,\n"B",,,9100.000S,01331.123E,100m,1,,,,\n"C",,,5232.123N,01332.123E,100m,1,,,,\n"D",,,5233.123N,01333.123E,100m,1,,,,\n-----Related Tasks-----\n"T","A","B","C","D"\n',
    b'name,code,country,lat,lon,elev,style,rwdir,rwlen,freq,desc\n"A",,,5230.123N,01330.123E,100m,1,,,,\n"B",,,5231.123N,01331.123E,100m,1,,,,\n"C",,,5232.123N,01332.123E,100m,1,,,,\n"D",,,5233.123N,01333.123E,100m,1,,,,\n-----Related Tasks-----\n"T","A","B","C","D"\nObsZone=0,Style=2,R1=500m,A1=180,MaxAlt=5000ft\n',
    b'name,code,country,lat,lon,elev,style,rwdir,rwlen,freq,desc\n"A",,,5230.123N,01330.123E,100m,1,,,,\n"B",,,5231.123N,01331.123E,100m,1,,,,\n"C",,,5232.123N,01332.123E,100m,1,,,,\n"D",,,5233.123N,01333.123E,100m,1,,,,\n-----Related Tasks-----\n"T","A","B","C","D"\nObsZone=0,Style=2,R1=500m,A1=180,MaxAlt=1500m\n',
    b'name,code,country,lat,lon,elev,style,rwdir,rwlen,freq,desc\n"A",,,5230.123N,01330.123E,100m,1,,,,\n"B",,,5231.123N,01331.123E,100m,1,,,,\n"C",,,5232.123N,01332.123E,100m,1,,,,\n"D",,,5233.123N,01333.123E,100m,1,,,,\n-----Related Tasks-----\n"T","A","B","C","D"\nOptions,NoStart=12:30,TaskTime=01:30,WpDis=False,NearDis=1.5NM,NearAlt=300ft\nObsZone=0,Style=2,R1=500m,A1=180,MaxAlt=5000.5ft\n',
    b'name,code,country,lat,lon,elev,style,rwdir,rwlen,freq,desc\n"A",,,5230.123N,01330.123E,100m,1,,,,\n"B",,,5231.123N,01331.123E,100m,1,,,,\n"C",,,5232.123N,01332.123E,100m,1,,,,\n"D",,,5233.123N,01333.123E,100m,1,,,,\n-----Related Tasks-----\n"T","A","B","C","D"\nObsZone=0,Style=2,R1=500m,A1=180,MaxAlt=5000FT\n',
]
def _oz_cases():
    h = b'name,code,country,lat,lon,elev,style,rwdir,rwlen,freq,desc\n"A",,,5230.123N,01330.123E,100m,1,,,,\n"B",,,5231.123N,01331.123E,100m,1,,,,\n"C",,,5232.123N,01332.123E,100m,1,,,,\n"D",,,5233.123N,01333.123E,100m,1,,,,\n"E",,,5234.123N,01334.123E,100m,1,,,,\n-----Related Tasks-----\n"T","A","B","C","D","E"\n'
    r = []
    for a1, r1 in [(45, 10000), (45, 20000), (90, 10000)]:
        for da in [0, 1, 2, 3, -1, -2, -3, 4, 1.5, 2.5]:
            for dr in [0, 1, 2, 3, -1, -2, -3, 1.5, 2.5]:
                if rr() < 0.25 or (da in (1, 2, 3, -2, -3) and dr in (0, 1, 2, 3, -2)):
                    r.append(h + ("ObsZone=1,Style=1,R1=%sm,A1=%s,R2=500m,A2=180\n" % (r1 + dr, a1 + da)).encode())
    return r
PFD += _oz_cases()
def lines_out():
    if PFZ[0] < len(PFD):
        d = PFD[PFZ[0]]; PFZ[0] += 1
        return [get(".cup", d, 0, "-"), lst(".cup", d)]
    lines = doc()
    data = to_bytes(lines)
    k = ri(0, 20)
    if k == 0: data = pad_to(data, ch([16383, 16384, 16385, 32767, 32768, 32769, 16384 * 3]))
    if k == 1: data = b"*" + b"y" * ch([16380, 16381, 16382, 16383, 16384, 20000]) + b"\n" + data   # Zeile laenger als Puffer
    if k == 2: data = data.replace(b"\n", b"\r\n") if b"\r\n" not in data else data
    if k == 4 or k == 5: data = nulein(data)
    if 6 <= k <= 12: data = feldbruch(data, rr() < 0.6)
    if k == 3: data = ch([b"", b"\n", b"\r\n", b",", b"\"", b"\"abc", b"a,\"b", b'"x"""'])
    ext = ch([".cup", ".CUP", ".Cup", ".cup"])
    db = None
    kk = ri(0, 9)
    if kk < 5:
        db = []
        for l in lines:
            if rr() < 0.4 and "," in l:
                f = l.split(",")
                nm = f[0].strip('"') if f else ""
                if nm and len(f) > 4 and f[3].endswith(("N", "S")) and f[4].endswith(("E", "W")):
                    try:
                        la = int(f[3][:2]) + float(f[3][2:-1]) / 60 * (1 if f[3][-1] == "N" else -1) * 1
                        lo = int(f[4][:3]) + float(f[4][3:-1]) / 60
                        lo = lo if f[4][-1] == "E" else -lo
                        la = (int(f[3][:2]) + float(f[3][2:-1]) / 60) * (1 if f[3][-1] == "N" else -1)
                    except Exception:
                        continue
                    d = ch([0, 0.00005, 0.00008, 0.0002, 0.001])
                    db.append((nm.encode("utf-8") if rr() < 0.7 else ch(NAMEPOOL).encode(), max(-179.9, min(179.9, lo + d * ch([-1, 1]))), max(-89.9, min(89.9, la + d * ch([-1, 1])))))
    dbs = mkdb(db) if db is not None else ("=" if kk == 9 else "-")
    idx = ch([0, 0, 0, 1, 2, 3])
    if CLEAN[0] and NT[0] > 0 and rr() < 0.9: idx = ri(0, NT[0] - 1)
    r = [get(ext, data, idx, dbs)]
    if rr() < 0.3: r.append(lst(ext, data))
    if rr() < 0.4: r.append(wps(data))
    return r
for _l in gegen("cup"): print(_l)   # dauerhafte Gegeneingaben des Widerlegers (zusaetzlich zu N)
run(lines_out, N)
