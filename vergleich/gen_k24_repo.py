#!/usr/bin/env python3
# Erzeugt Testeingaben fuer drv_k24_repo (Repository/Parser + FileRepository, Welle k24).
# Aufruf: gen_k24_repo.py [anzahl] > eingaben.txt     Zeile: "repo <Hex der Datei|-> {<Suchname hex|->}*"
# Erzwungen: Leerraum links/rechts (Leerzeichen, Tab, CR, Zeichen 0x01 und 0x20, 0x21), '=' ohne Namen / ohne Wert / doppelt,
# Zeilen ohne '=', Kommentare, NUL und Zeichen >= 0x80 in Zeilen, Datum an den Grenzen (Breite 2/4, Vorzeichen, Leerraum,
# Ueberlauf, 0000-00-00, 99-99), Hash mit 63/64/65 Ziffern und ungueltigen Zeichen, Gross-/Kleinschreibung der Schluessel,
# Schluessel vor dem ersten name, Eintrag ohne uri, area laenger als 7 Zeichen, wiederholte Schluessel, 'rasp' (kein HAVE_RASP).
# Nur Zeichen 0x00..0xff als Bytes; die Grenzen gelten fuer jede Zielplattform (char ist ueberall unsigned genutzt: -funsigned-char).
import os, sys, random
random.seed(int(os.environ.get("SEED", "24")))
N = int(sys.argv[1]) if len(sys.argv) > 1 else 2000
ri = random.randint; rr = random.random; ch = random.choice

WS = [b" ", b"\t", b"\r", b"\x01", b"\x20", b"\x0b", b"\x0c", b"\x1f", b"\x21"]
NAMES = [b"a", b"b.txt", b"alpha", b"x y", b"\xc3\xa4", b"\xff", b"A", b"map1"]
KEYS = [b"name", b"uri", b"description", b"area", b"type", b"update", b"sha256", b"Name", b"NAME", b"uri ", b"foo", b"rasp", b"names"]
TYPES = [b"airspace", b"waypoint", b"waypoint-details", b"map", b"flarmnet", b"xci", b"task", b"rasp", b"igc", b"image",
         b"frequencies", b"Map", b"", b"map ", b"waypoint-detail", b"unknown"]
DATES = [b"2020-01-02", b"1999-12-31", b"0000-00-00", b"9999-99-99", b"99999-1-1", b"2020-1-2", b"2020-01", b"2020", b"20200102",
         b"+2020-01-02", b"-2020-01-02", b"2020-+1-2", b"2020- 1- 2", b" 2020-01-02", b"2020-01-02x", b"2020-01-0", b"2020-13-45",
         b"12345678-01-02", b"0001-02-03", b"2020-001-002", b"2020-01-002", b"  2020 -01-02", b"2020/01/02", b"", b"20-01-02",
         b"0099-01-01", b"2020-00-00", b"2020-255-256", b"2020-256-300", b"65535-1-1", b"65536-1-1", b"2020-1-1-1", b"2020-1 -1", b"2020-01-", b"2020-01-x", b"2020-01- ", b"-202-01-02", b"2020--1-2", b"2020-01--1", b"-2020-1-1", b"2020-01-+"]

def hexs(n, bad=None):
    s = "".join(ch("0123456789abcdefABCDEF") for _ in range(n))
    if bad is not None and n > 0:
        i = ri(0, n - 1); s = s[:i] + ch("gG xz-+\x00"[:-1]) + s[i + 1:]
    return s.encode()

def sha():
    r = rr()
    if r < .5: return hexs(64)
    if r < .6: return hexs(63)
    if r < .7: return hexs(65)
    if r < .8: return hexs(64, True)
    if r < .85: return b"0" * 64
    if r < .9: return b"f" * 64
    if r < .95: return b""
    return hexs(32)

def ws(): return b"".join(ch(WS) for _ in range(ri(0, 2))) if rr() < .5 else b""

def kv(k, v):
    r = rr()
    if r < .7: return ws() + k + ws() + b"=" + ws() + v + ws()
    if r < .8: return k + b"=" + v
    if r < .85: return k + b" = " + v + b" =x"
    return ws() + k + b" = " + v + ws()

def value(k):
    if k == b"name": return ch(NAMES)
    if k == b"uri": return b"http://h/" + ch(NAMES)
    if k == b"description": return ch([b"desc", b"", b"a b c", b"\xc3\xa4", b"x\xffy", b"d=e"])
    if k == b"area": return ch([b"", b"ab", b"abcdefg", b"abcdefgh", b"abcdefghi", b"0123456789", b"\xc3\xa4\xc3\xa4\xc3\xa4\xc3\xa4"])
    if k == b"type": return ch(TYPES)
    if k == b"update": return ch(DATES)
    if k == b"sha256": return sha()
    return b"v"

def entry(full=True):
    ls = [kv(b"name", ch(NAMES))]
    ks = [b"uri", b"description", b"area", b"type", b"update", b"sha256"]
    if rr() < .85: ls.append(kv(b"uri", value(b"uri")))
    for k in ks[1:]:
        if rr() < .6: ls.append(kv(k, value(k)))
    if rr() < .15: ls.append(kv(ch(KEYS), value(ch(KEYS))))
    if rr() < .15 and len(ls) > 2: random.shuffle(ls[1:]) if False else ls.insert(ri(1, len(ls)), kv(ch(ks), value(ch(ks))))
    return ls

def noise():
    r = rr()
    if r < .3: return b""
    if r < .5: return ws() + b"# " + ch([b"c", b"x=y", b"name = z", b""])
    if r < .6: return ch(WS) * ri(1, 3)
    if r < .7: return b"#"
    return b""

def make():
    lines = []
    for _ in range(ri(0, 4)):
        for l in entry(): lines.append(l)
        for _ in range(ri(0, 2)): lines.append(noise())
    if rr() < .1: lines.insert(0, kv(ch(KEYS[1:]), b"v"))          # Schluessel vor dem ersten name
    mode = ri(0, 14)
    if mode == 1: lines.insert(ri(0, len(lines)), ch([b"novalue", b"=", b"=x", b" = x", b"\t=v", b"name", b"name ", b"\x01=v", b"\x80=v", b"a\x00b = c"]))
    elif mode == 2 and lines: lines[ri(0, len(lines) - 1)] += b"\x00junk = x"
    elif mode == 3 and lines: lines[ri(0, len(lines) - 1)] = b"\x00" + lines[ri(0, len(lines) - 1)]
    elif mode == 4: lines.append(kv(b"name", b""))                                 # name mit leerem Wert am Ende
    elif mode == 5: lines.append(kv(b"name", ch(NAMES)))                           # letzter Eintrag ohne uri
    elif mode == 6 and lines: lines.insert(ri(0, len(lines)), b"name = " + b"x" * ri(100, 400))
    elif mode == 7: lines += entry() + entry()
    elif mode == 8: lines.insert(ri(0, len(lines)), kv(b"name", ch(NAMES)))
    data = b"\n".join(lines)
    r = rr()
    if r < .5: data += b"\n"
    elif r < .55: data += b"\n\n"
    elif r < .6: data += b"\r\n"
    if rr() < .1: data = data.replace(b"\n", b"\r\n")
    return data, lines

def hx(b): return b.hex() if b else "-"
out = []
fixed = [b"", b"\n", b"name = a\nuri = b\n", b"name = a\nuri = b", b"name=a\nuri=b\nname=c\nuri=d\nname=e\n", b"# x\n\n   \n",
         b"name = a\nuri = b\nupdate = 2020-01-02\n", b"uri = x\nname = a\nuri = b\n", b"name = \nuri = x\n", b"=\n", b"x\n", b"name = a\n\x00\n"]
for f in fixed: out.append("repo " + hx(f) + " 61 62")
while len(out) < N:
    data, lines = make()
    qs = [ch(NAMES) for _ in range(ri(0, 3))] + [b"a", b"a\x00b", b""][: ri(0, 3)]
    out.append("repo " + hx(data) + " " + " ".join(hx(q) for q in qs) if qs else "repo " + hx(data))
print("\n".join(out))
