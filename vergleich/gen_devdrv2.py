#!/usr/bin/env python3
# SPDX-License-Identifier: GPL-2.0-or-later
# Übersetzt aus OpenSoar/XCSoar (Copyright The XCSoar Project)
# Generator für drv_devdrv2 (w8c, FLARM). Format der Zeilen: siehe drv_devdrv2.cpp.
# Argument N = Fälle JE Hauptfunktion (Nebenfunktionen: N/4, mindestens 250).
# Vorgaben gegen undefiniertes Verhalten im Original: sprintf-Puffer (64) nie überschreiten, Satzdaten mit
# NUL abschließen, Breitengrad/Länge endlich und |Wert| < 1000, Puffergrößen >= 1, höchstens ein '*' je NMEA-Satz.
import random, sys, struct
R = random.Random(20261201)
N = int(sys.argv[1]) if len(sys.argv) > 1 else 2000
SEC_N = max(250, N // 4)

def xor(b):
    c = 0
    for x in b:
        c ^= x
    return c

def crc16(d):
    c = 0
    for b in d:
        c ^= b << 8
        for _ in range(8):
            c = ((c << 1) ^ 0x1021) & 0xFFFF if c & 0x8000 else (c << 1) & 0xFFFF
    return c

assert crc16(b"123456789") == 0x31C3  # bekannter Vektor CRC-16/XMODEM

def H(b):
    return b.hex() if b else "-"

def esc(b):
    o = bytearray()
    for c in b:
        if c == 0x73: o += b"\x78\x31"
        elif c == 0x78: o += b"\x78\x55"
        else: o.append(c)
    return bytes(o)

def le16(v):
    return struct.pack("<H", v & 0xFFFF)

def frame_explicit(seq, typ, payload, ver=0, crcxor=0, lenxor=0):
    h = le16((8 + len(payload)) ^ lenxor) + bytes([ver]) + le16(seq) + bytes([typ])
    crc = crc16(h + payload) ^ crcxor
    return b"\x73" + esc(h + le16(crc) + payload)

def seg_f(typ=0xA0, seqoff=0, extra=b"", crcxor=0, lenxor=0, ver=0, hseq=0, lazy=True):
    return "%s%x,%x,%s,%x,%x,%x,%x" % ("f" if lazy else "g", typ, seqoff & 0xFFFF, H(extra), crcxor, lenxor, ver, hseq)

def seg_b(b):
    return "b" + H(b) if b else "b"

# ---------------------------------------------------------------- Zufallshelfer
def rnd_seq():
    return R.choice([0, 0xFFFF, 0xFFFE, 1, 0x7FFF, 0x8000, 0x7372, 0x7873, R.randint(0, 0xFFFF), R.randint(0, 0xFFFF)])

def rnd_cs():
    if R.random() < 0.55: return "-"
    return ",".join(str(R.choice([0, 1, 1, 2, 3, 4, 5, 7, 16, 64])) for _ in range(R.randint(1, 4)))

def rnd_ws():
    r = R.random()
    if r < 0.72: return "-"
    if r < 0.8: return str(R.randint(1, 9))
    # n:m = n Byte je Write (0 = alles), jeder Write stellt die virtuelle Uhr um m ms vor
    if R.random() < 0.5:
        return "%d:%d" % (R.choice([0, 1, 2, 3, 5]), R.choice([1, 100, 600, 1500, 5000, 20000, 60000]))
    # n:m:k:j = zusätzlich schlägt der k-te Write bzw. der j-te Read mit runtime_error fehl (0 = nie)
    return "%d:%d:%d:%d" % (R.choice([0, 0, 1, 3]), R.choice([0, 1, 100]), R.choice([0, 0, 1, 1, 2, 2, 3, 4, 5, 8, 13, 30]), R.choice([0, 0, 1, 2, 3, 5, 9, 30]))

def rnd_cancel():
    return 0 if R.random() < 0.9 else R.randint(1, 8)

def common(mode=None, modes=(0, 1, 2, 3)):
    m = R.choice(modes) if mode is None else mode
    return [("%x" % m), ("%x" % rnd_seq()), rnd_cs(), rnd_ws(), str(rnd_cancel())]

def line(op, rx, pre="-", args=(), mode=None, modes=(0, 1, 2, 3), nocancel=False, nocs=False, nows=False, seq=None, wsv=None):
    c = common(mode, modes)
    if wsv is not None: c[3] = wsv
    if nocancel: c[4] = "0"
    if nocs: c[2] = "-"
    if nows: c[3] = "-"
    if seq is not None: c[1] = "%x" % seq
    if rx and R.random() < 0.08:
        rx = list(rx); rx.insert(R.randint(0, len(rx)), "A%d" % R.choice([1, 50, 400, 600, 2000, 5000, 30000, 100000]))
    rxs = "/".join(rx) if rx else "-"
    return " ".join([op] + c + [rxs, pre] + [str(a) for a in args])

def txt(maxlen=12, hi=0.1, spaces=True):
    n = R.choice([0, 1, 2, 3, 5, maxlen, maxlen + 3, R.randint(0, maxlen)])
    al = "ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789 -_./" if spaces else "ABCXYZ0123456789"
    o = bytearray()
    for _ in range(n):
        if R.random() < hi * 0.5: o.append(R.randint(0x80, 0xFF))
        elif R.random() < hi * 0.3: o.append(R.choice([0x01, 0x1F, 0x24, 0x2A, 0x7F]))
        else: o.append(ord(R.choice(al)))
    return bytes(o)

def safe_txt(maxlen=12):
    """Text ohne Steuerzeichen, '$', '*', Komma (für Sätze, die der Treiber genauso zurückerwarten soll)."""
    n = R.choice([0, 1, 2, 3, 5, maxlen, R.randint(0, maxlen)])
    al = "ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789 -_./"
    o = bytearray(ord(R.choice(al)) for _ in range(n))
    if R.random() < 0.15 and o: o[R.randrange(len(o))] = R.randint(0x80, 0xFF)
    return bytes(o)

def nmea(body, cs=None):
    c = xor(body) if cs is None else cs
    return b"$" + body + b"*%02X" % c

# ---------------------------------------------------------------- binäre Antworten
def noise_bytes():
    n = R.randint(1, 12)
    return bytes(R.choice([b for b in range(256) if b != 0x73]) for _ in range(n))

def ack_defect(typ, extra, good_first=False):
    """Eine Folge von Rahmen, danach (je nach Wahl) der richtige."""
    segs = []
    k = R.random()
    plen = 2 + len(extra)
    actual = 8 + plen
    if k < 0.10: segs.append(seg_f(typ, R.randint(1, 5), extra))                       # falsche Folgenummer
    elif k < 0.20: segs.append(seg_f(typ, 0, extra, crcxor=R.choice([1, 0x8000, R.randint(1, 0xFFFF)])))  # CRC falsch
    elif k < 0.28: segs.append(seg_f(typ, 0, extra, lenxor=actual ^ R.randint(0, 8)))  # Länge <= 8
    elif k < 0.34: segs.append(seg_f(typ, 0, extra, lenxor=actual ^ R.choice([0x4000, 0xFFFF, actual + 50, 300])))  # Länge zu groß
    elif k < 0.44: segs.append(seg_f(R.choice([0x01, 0x12, 0x20, 0x21, 0x22, 0x00, 0xFF, 0xA1, 0xB6]), 0, extra))  # falscher Typ
    elif k < 0.52: segs.append(seg_f(typ, 0, R.choice([b"", b"\x01"]), lazy=False))     # Nutzdaten < 2
    elif k < 0.58: segs.append(seg_f(typ, 0, extra, ver=R.randint(1, 255), hseq=R.randint(1, 0xFFFF)))  # Version/Folge im Kopf egal
    elif k < 0.66: segs.append(seg_b(bytes([0x73]) + noise_bytes()))                    # Startbyte + Müll
    elif k < 0.72: segs.append(seg_b(b"\x73\x78\x00"))                                  # unbekannte Escape-Folge
    elif k < 0.78: segs.append(seg_b(b"\x73\x78"))                                      # Escape am Puffer-Ende
    elif k < 0.84: segs.append(seg_b(b"\x73" + bytes(R.randint(0, 255) for _ in range(R.randint(0, 7)))))  # abgeschnittener Kopf
    elif k < 0.90: segs.append("Z")
    else: segs.append("T")
    return segs

def ack_script(typ=0xA0, extra=b"", allow_fail=True):
    segs = []
    if R.random() < 0.25: segs.append(seg_b(noise_bytes()))
    if allow_fail and R.random() < 0.55:
        for _ in range(R.randint(1, 3)): segs += ack_defect(typ, extra)
    r = R.random()
    if r < 0.82: segs.append(seg_f(typ, 0, extra))
    elif r < 0.90: segs.append(seg_f(0xB7, 0, extra))
    elif r < 0.95: pass
    else: segs.append("T")
    if R.random() < 0.08: segs.append("R%d" % R.randint(1, 3))
    return segs

def ping_acks():
    return ack_script(0xA0, b"")

# ---------------------------------------------------------------- Aufzeichnungsinfo / Download
def rec_info():
    k = R.random()
    d = "%d-%02d-%02d" % (R.randint(2000, 2030), R.randint(1, 12), R.randint(1, 31))
    t = "%02d:%02d:%02d" % (R.randint(0, 23), R.randint(0, 59), R.randint(0, 59))
    du = "%02d:%02d:%02d" % (R.randint(0, 23), R.randint(0, 59), R.randint(0, 59))
    if k < 0.25: s = "|".join([d, t, du, "J.Doe", "XYZ", "15M"])
    elif k < 0.55: s = "|".join(["18CG6NG1.IGC", d, t, du, "TOBIAS BIENIEK", "TH", "Club"])
    elif k < 0.60: s = "|".join(["ABCDEFGHIJK", d, t, du])
    elif k < 0.61: s = "|".join(["ABCDEFGHIJK", d])      # langes erstes Feld, zweites Trennzeichen fehlt
    elif k < 0.62: s = "|".join(["ABCDEFGHIJK", d, ""])  # langes erstes Feld, nach 2. Trennzeichen nichts mehr
    elif k < 0.68: s = "|".join([d, t, du])
    elif k < 0.72: s = "|".join([d, t, du, ""])
    elif k < 0.76: s = "|".join([d, t])
    elif k < 0.79: s = "|".join([d, t, ""])
    elif k < 0.82: s = d + "|"
    elif k < 0.84: s = d
    elif k < 0.86: s = "|" + d + "|" + t
    elif k < 0.90:  # Zahlen-Eigenheiten
        def w(v):
            return R.choice(["%d" % v, " %d" % v, "+%d" % v, "%d" % (v + 256), "%d" % (v + 65536), "%dx" % v, "-%d" % v, "999999999999", "0x%x" % v, ""])
        sep = lambda a, b: a + R.choice(["-", "-", ":"]) if False else a
        s = "|".join(["%s-%s-%s" % (w(R.randint(1, 3000)), w(R.randint(1, 12)), w(R.randint(1, 31))),
                      "%s:%s:%s" % (w(R.randint(0, 23)), w(R.randint(0, 59)), w(R.randint(0, 59))),
                      "%s:%s:%s" % (w(R.randint(0, 255)), w(R.randint(0, 255)), w(R.randint(0, 255))), "x"])
    elif k < 0.95:  # Zeiten mit Überlauf der 8-Bit-Felder
        s = "|".join([d, "%d:%d:%d" % (R.randint(0, 300), R.randint(0, 300), R.randint(0, 300)),
                      "%d:%d:%d" % (R.randint(0, 300), R.randint(0, 300), R.randint(0, 300)), "P"])
    else:  # Trennzeichen falsch
        s = "|".join([d.replace("-", R.choice(["/", ".", ":"]), 1), t, du, "P"])
    b = s.encode()
    if R.random() < 0.05: b = b.replace(b"|", b"|\x00", 1)  # NUL mitten drin
    return b + b"\x00"  # Abschluss-NUL (sonst liest das Original über das Feldende)

def igc_payload(progress, data, last):
    return bytes([progress]) + data + (b"\x1a" if last else b"")

def download_script(first_ack=True):
    segs = []
    if first_ack:
        segs += ack_script(0xA0, b"", allow_fail=R.random() < 0.3)
    npk = R.choice([1, 1, 2, 3, 5])
    big = R.randint(5, 60)
    for i in range(npk):
        last = (i == npk - 1)
        prog = R.choice([0, 50, 99, 100, 101, 200, 255, R.randint(0, 255)])
        ln = R.choice([big, big, R.randint(0, 30), 0, 1, 2]) if not last else R.choice([big, R.randint(0, 20), 0, 1])
        data = bytes(R.choice([0x0D, 0x0A, 0x41, 0x42, 0x73, 0x78, 0x1A, R.randint(0, 255)]) for _ in range(ln))
        if not last and R.random() < 0.15: data = data[:-1] + b"\x1a" if data else data  # 0x1A mitten im Strom ist egal
        if R.random() < 0.10 and i > 0:  # Rest-Zeichen 0x1A im alten Puffer, Paket kürzer als das größte
            data = (b"\x1a" * R.randint(0, 3)) + data
        extra = bytes([prog]) + data + (b"\x1a" if last and R.random() < 0.8 else b"")
        typ = 0xA0 if R.random() < 0.9 else R.choice([0xB7, 0x01])
        segs.append(seg_f(typ, 0, extra))
    if R.random() < 0.05: segs.append("T")
    return segs

# ---------------------------------------------------------------- Textantworten
def get_resp(name, value, buflen, good=True):
    """Antwortsegmente für GetConfig(name)."""
    prefix = b"PFLAC,A," + name + b","
    segs = []
    if R.random() < 0.2: segs.append(seg_b(R.choice([b"$GPRMC,0,A,0*5A\r\n", b"$PFLAU,0,0,0,1,0*55\r\n", b"junk\xff\x00", b"PFLAC,A,PIL", b"$PFLAC,A,", b"\r\n"])))
    if R.random() < 0.12:
        segs.append(seg_b(nmea(b"PFLAC,A,OTHER," + value)))
    line_b = nmea(prefix + value, None if R.random() < 0.8 else R.randint(0, 255)) + b"\r\n"
    r = R.random()
    if r < 0.45: segs.append(seg_b(line_b))
    elif r < 0.65:
        cut = sorted(R.sample(range(1, len(line_b)), min(len(line_b) - 1, R.randint(1, 3)))) if len(line_b) > 2 else []
        p = 0
        for c in cut + [len(line_b)]:
            segs.append(seg_b(line_b[p:c])); p = c
            if R.random() < 0.1: segs.append("Z")
        if R.random() < 0.15: segs.append("T")
    elif r < 0.75: segs.append(seg_b(prefix + value))      # kein '*' -> zu lang oder Zeitüberschreitung
    elif r < 0.80: segs.append(seg_b(prefix + value)); segs.append(seg_b(b"x" * R.randint(1, 20) + b"*"))
    elif r < 0.85: segs.append(seg_b(prefix)); segs.append(seg_b(value + b"*1"))
    elif r < 0.90: segs.append(seg_b(prefix[:R.randint(1, len(prefix))]))
    elif r < 0.93: segs.append("T")
    elif r < 0.96: segs.append(seg_b(b"PFLAC,ERROR," + value + b"*00\r\n"))
    else: pass
    return segs

def expected_set(name, value):
    s = (b"PFLAC,S," + name + b"," + value)[:89]
    return s[:6] + b"A" + s[7:]

def set_resp(name, value, strict=True):
    exp = expected_set(name, value)
    segs = []
    if R.random() < 0.2: segs.append(seg_b(R.choice([b"$GPRMC,0,A,0*5A\r\n", b"junk\xff", b"PFLAC,A,PIL", b"\r\n", exp[:R.randint(1, len(exp))]])))
    r = R.random()
    cs = xor(exp)
    if r < 0.50: segs.append(seg_b(exp + b"*%02X" % cs + b"\r\n"))
    elif r < 0.56: segs.append(seg_b(exp + b"*%02x" % cs))
    elif r < 0.62: segs.append(seg_b(exp + b"*%02X" % ((cs + R.randint(1, 255)) & 255)))
    elif r < 0.68: segs.append(seg_b(exp + b"*" + R.choice([b"A", b"", b"1"])))
    elif r < 0.74: segs.append(seg_b(exp)); segs.append(seg_b(b"*%02X" % cs))
    elif r < 0.79: segs.append(seg_b(exp)); segs.append(seg_b(b"*")); segs.append(seg_b(b"%02X" % cs))
    elif r < 0.84: segs.append(seg_b(exp + R.choice([b"x", b" ", b"\n", b"*"]) + b"%02X" % cs))
    elif r < 0.88: segs.append(seg_b(exp + b"*" + R.choice([b" 5", b"+5", b"0x", b"-1", b"\x00\x00", b"zz", b"G1", b"9", b" 0"])))
    elif r < 0.92: segs.append(seg_b(exp[:-1] + b"*%02X" % cs))
    elif r < 0.95: segs.append(seg_b(b"PFLAC,ERROR," + name + b"*00\r\n"))
    elif r < 0.97: segs.append("T")
    else: pass
    return segs

def rnd_name():
    return R.choice([b"PILOT", b"COPIL", b"GLIDERTYPE", b"GLIDERID", b"COMPID", b"COMPCLASS", b"PRIV", b"RANGE", b"BAUD", b"NEWTASK", b"ADDWP", b"X", b"", b"A" * R.randint(1, 70)])

# ---------------------------------------------------------------- NMEA-Sätze für ParseNMEA
def pflac_line(good=True):
    t = R.choice([b"A", b"A", b"R", b"S", b"", b"E"])
    nm = R.choice([b"PILOT", b"COPIL", b"RANGE", b"BAUD", b"PRIV", b"ERROR", b"GLIDERID", b"", b"X"])
    v = R.choice([b"", b"0", b"1", b"12", b"4294967296", b"abc", b"12x", b" 7", b"+5", b"-3", b"99999999999999999999", b"0x10", b"John Doe", b"A,B"])
    fields = [b"PFLAC", t, nm, v]
    body = b",".join(fields[:R.choice([4, 4, 4, 3, 2, 1])])
    if R.random() < 0.15: body = R.choice([b"PFLAU,0,0,0,1,0", b"GPRMC,1,2", b"PFLAA,0,1,2", b"PFLAC", b"XPFLAC,A,PILOT,1", b"pflac,A,PILOT,1"])
    k = R.random()
    if k < 0.70: return nmea(body)
    if k < 0.78: return nmea(body, R.randint(0, 255))
    if k < 0.84: return b"$" + body                 # ohne Prüfsumme: erlaubt?
    if k < 0.88: return body + b"*%02X" % xor(body) # ohne '$'
    if k < 0.92: return nmea(body) + b"\r\n"
    if k < 0.95: return b"$" + body + b"*"
    if k < 0.97: return b"$" + body + b"*" + R.choice([b"1", b"zz", b"1G", b" 5"])
    return R.choice([b"", b"$", b"*", b"$*00", b"$PFLAC*", b"$PFLAC*" + b"%02X" % xor(b"PFLAC")])

def pre_lines(n=None):
    n = R.choice([0, 0, 1, 2, 3, 5]) if n is None else n
    return [pflac_line() for _ in range(n)]

def pre_arg(lines):
    return ",".join(H(l) for l in lines) if lines else "-"

def setting_pre(names):
    """gültige Einstellungssätze für bekannte Namen (für sget/suns/swait/sexists/sall)"""
    ls = []
    for nm in names:
        if R.random() < 0.55:
            v = R.choice([b"", b"1", b"12", b"0", b"255", b"12x", b" 7", b"+5", b"-3", b"4294967295", b"4294967296", b"99999999999999999999", b"John", b"A B", b"007", b"1 "])
            ls.append(nmea(b"PFLAC,A," + nm + b"," + v))
        elif R.random() < 0.1:
            ls.append(pflac_line())
    return ls

def kv_name():
    return R.choice([b"PILOT", b"COPIL", b"RANGE", b"BAUD", b"PRIV", b"GLIDERID", b"A", b"b", b""])

out = []
def emit(l): out.append(l)

# ---------------------------------------------------------------- crc / prep / send / recv
def rnd_bytes(n, bias=True):
    if not bias: return bytes(R.randint(0, 255) for _ in range(n))
    return bytes(R.choice([0x73, 0x78, 0x31, 0x55, 0, 0xFF, R.randint(0, 255), R.randint(0, 255)]) for _ in range(n))

for i in range(N):
    h = rnd_bytes(R.choice([8, 8, 8, 6, 7, 0, 3]))
    p = rnd_bytes(R.choice([0, 0, 1, 2, 5, 20, 100, R.randint(0, 300)]))
    if i == 0: h, p = bytes.fromhex("313233343536"), b"789"           # Prüfvektor 123456789 -> 0x31C3
    emit(line("crc", None, "-", [H(h), H(p)]))
for i in range(N):
    p = rnd_bytes(R.choice([0, 0, 1, 2, 5, 20, 100, R.randint(0, 300)]))
    if i == 0: p = rnd_bytes(65530)
    emit(line("prep", None, "-", ["%x" % R.choice([0, 1, 0xFFFF, 0x10000, 0xFFFFFFFF, R.randint(0, 0xFFFFFFFF), R.randint(0, 0xFFFF)]), "%x" % R.choice([0xA0, 0xB7, 0x01, 0x12, 0x20, 0x21, 0x22, 0, 0xFF, R.randint(0, 255)]), H(p)]))
for i in range(N):
    p = rnd_bytes(R.choice([0, 1, 2, 5, 20, 100, R.randint(0, 300)]))
    emit(line("send", None, "-", [H(p)]))
for i in range(N):
    n = R.choice([1, 1, 2, 3, 5, 8, 20, R.randint(1, 60)])
    raw = rnd_bytes(R.choice([0, 1, 2, 5, 8, 20, 70, n, n + 3]))
    segs = []
    r = R.random()
    if r < 0.5:
        # gültig escapt: zufällige Nutzdaten kodieren, beliebig zerteilen
        data = rnd_bytes(R.choice([n, n, n + 5, max(0, n - 2)]))
        e = esc(data)
        cut = sorted(R.sample(range(1, len(e)), min(len(e) - 1, R.randint(0, 3)))) if len(e) > 1 else []
        p0 = 0
        for c in cut + [len(e)]:
            segs.append(seg_b(e[p0:c])); p0 = c
            if R.random() < 0.1: segs.append("Z")
    elif r < 0.7: segs.append(seg_b(raw))                         # rohe Bytes: ungültige Escape-Folgen
    elif r < 0.8: segs.append(seg_b(esc(raw)[:-1] if raw else b"\x78"))
    elif r < 0.9: segs.append(seg_b(esc(rnd_bytes(n)) + b"\x78")); segs.append(seg_b(R.choice([b"\x31", b"\x55", b"\x00"])))
    else: segs.append("T")
    if R.random() < 0.1: segs.append("T")
    emit(line("recv", segs, "-", [n]))

# ---------------------------------------------------------------- binäre Abläufe
for i in range(N):
    emit(line("ping", ping_acks(), "-", []))
# ping: ausdrücklich bekannte Rahmen mit Escape an Zerlegungsgrenzen (Folgenummer = Anfangswert)
for i in range(N // 4):
    seq = rnd_seq()
    ext = rnd_bytes(R.randint(0, 6))
    fr = frame_explicit(seq, 0xA0, le16(seq) + ext)
    cut = sorted(R.sample(range(1, len(fr)), min(len(fr) - 1, R.randint(0, 4))))
    segs = []; p0 = 0
    for c in cut + [len(fr)]:
        segs.append(seg_b(fr[p0:c])); p0 = c
        if R.random() < 0.1: segs.append("Z")
    emit(line("ping", segs, "-", [], seq=seq, nocs=R.random() < 0.5))
for i in range(N):
    n = R.random()
    segs = []
    if n < 0.2: pass
    else:
        for _ in range(R.choice([0, 0, 1, 2, 3, 9, 10, 11])):
            segs.append(R.choice(["T", "T", "T", "Z", seg_b(noise_bytes()), seg_f(0xA0, 7, b""), seg_f(0xB7, 0, b"")]))
        segs += ack_script(0xA0, b"", allow_fail=False)
    emit(line("binary", segs, "-", [], modes=(0, 1, 2, 3, 3)))
for i in range(SEC_N):
    emit(line("reset", [seg_b(noise_bytes())] if R.random() < 0.3 else None, "-", []))
for i in range(N):
    segs = ack_script(0xA0, b"")
    emit(line("select", segs, "-", ["%02x" % R.choice([0, 1, 2, 0x7F, 0x80, 0xFF, R.randint(0, 255)])]))
for i in range(N):
    ex = rec_info()
    if R.random() < 0.07: ex = b""
    elif R.random() < 0.05: ex = ex[:1]
    segs = ack_script(0xA0, ex)
    emit(line("info", segs, "-", []))

def list_script(nrec, nf=0):
    segs = []
    if R.random() < 0.9: pass
    # BinaryMode-Teil: bis zu k fehlgeschlagene Pings, dann ACK
    for _ in range(R.choice([0, 0, 0, 1, 2])): segs.append(R.choice(["T", seg_f(0xA0, 3, b"")]))
    segs.append(seg_f(0xA0, 0, b""))
    for i in range(nrec):
        r = R.random()
        if r < 0.80: segs.append(seg_f(0xA0, 0, b""))
        elif r < 0.84: segs.append("T")                       # Zeitüberschreitung beim Auswählen -> naechster Versuch
        elif r < 0.88: segs.append(seg_f(0x01, 0, b""))      # weder ACK noch NACK ist hier nur "falscher Typ" (kein Abbruch)
        else: segs.append(seg_f(0xA0, 0, b""))
        ex = rec_info() if R.random() < 0.85 else R.choice([b"", b"\x00", b"x\x00"])
        r = R.random()
        if r < 0.85: segs.append(seg_f(0xA0, 0, ex))
        elif r < 0.9: segs.append("T")
        else: segs.append(seg_f(0xA0, 0, ex, crcxor=1))
    if nf == 0:
        segs.append(seg_f(0xB7, 0, b""))                     # letzter Datensatz: NACK
    elif nf == 1: segs.append("T")
    return segs

for i in range(N):
    r = R.random()
    if r < 0.6: nrec = R.randint(0, 4)
    elif r < 0.8: nrec = 0
    elif r < 0.97: nrec = R.randint(5, 12)
    elif r < 0.985: nrec = 140                                  # Liste voll (128)
    else: nrec = 130
    nf = 0 if R.random() < 0.85 else R.choice([1, 2])
    segs = list_script(nrec, nf)
    if R.random() < 0.05: segs = segs[:R.randint(0, len(segs))]
    mode = R.choice([0, 1, 2, 3, 3, 3])
    if mode == 3:
        segs = [s for s in segs[:]] if True else segs
    emit(line("list", segs, "-", [], mode=mode, nocs=(nrec > 20)))
# list: ACK mit Typ ungleich ACK/NACK auf SelectRecord => Modus UNBEKANNT: Typ 0x20 ist kein ACK -> Rahmen wird übersprungen; Zeit ueberschritten
for i in range(SEC_N // 2):
    segs = [seg_f(0xA0, 0, b"")] + [seg_f(0xA0, 0, b"") if R.random() < 0.5 else "T" for _ in range(R.randint(1, 4))]
    emit(line("list", segs, "-", [], mode=3, nocs=True))
# Datensatznummer läuft über 255 hinaus (8-Bit-Zähler): viele Auswahlen ohne verwertbare Info
for i in range(max(3, N // 500)):
    segs = []
    for k in range(260):
        segs.append(seg_f(0xA0, 0, b"")); segs.append(seg_f(0xA0, 0, b"\x00"))
    segs.append(seg_f(0xB7, 0, b""))
    emit(line("list", segs, "-", [], mode=3, nocs=True, nocancel=True))

for i in range(N):
    pk = R.choice(["ok", "ok", "ok", "ok", "pre", "pre", "bad", "dir", "dir", "dir"])
    segs = download_script(first_ack=True)
    emit(line("download", segs, "-", ["%02x" % R.randint(0, 255), pk], modes=(0, 1, 2, 3, 3)))

# ---------------------------------------------------------------- Textabläufe
for i in range(N):
    emit(line("enable", [seg_b(noise_bytes())] if R.random() < 0.2 else None, "-", []))
for i in range(N):
    emit(line("textmode", None, "-", []))
for i in range(SEC_N):
    emit(line("link", None, "-", []))
for i in range(SEC_N):
    emit(line("pilotevent", None, "-", []))
for i in range(SEC_N):
    emit(line("restart", None, "-", []))

GETN = [b"PILOT", b"COPIL", b"GLIDERTYPE", b"GLIDERID", b"COMPID", b"COMPCLASS"]
for i in range(N):
    wi = R.randint(0, 5)
    n = R.choice([1, 2, 3, 8, 12, 33, 64, R.randint(1, 70)])
    v = txt(R.choice([0, 3, 8, 20, 40]), hi=0.1)
    v = bytes(b for b in v if b not in (0x2A, 0x00))                # kein '*' im Wert
    emit(line("get", get_resp(GETN[wi], v, n), "-", ["%x" % wi, n]))
for i in range(N):
    wi = R.randint(0, 5)
    v = txt(R.choice([0, 3, 8, 20, 40]), hi=0.1)
    v = bytes(b for b in v if b not in (0, 0x2A))
    emit(line("set", set_resp(GETN[wi], v), "-", ["%x" % wi, H(v)]))
for i in range(N):
    nm = R.choice([b"PILOT", b"X", b"Y1", rnd_name(), b"A" * R.randint(1, 70)])
    nm = nm or b"Q"
    n = R.choice([1, 2, 3, 8, 12, 33, 64, R.randint(1, 70)])
    v = bytes(b for b in txt(R.choice([0, 3, 8, 20, 40]), hi=0.1) if b not in (0x2A, 0x00))
    emit(line("cfgget", get_resp(nm, v, n), "-", [H(nm), n]))
for i in range(N):
    nm = R.choice([b"PILOT", b"X", rnd_name()]) or b"Q"
    v = bytes(b for b in txt(R.choice([0, 3, 8, 20, 40, 80]), hi=0.1) if b not in (0, 0x2A))
    emit(line("cfgset", set_resp(nm, v), "-", [H(nm), H(v)]))
for i in range(SEC_N):
    v = R.choice([b"0", b"1", b"", b"2", b"10", b"01", b"x", b"1x", b"0\x00".rstrip(b"\x00")])
    emit(line("stealth_get", get_resp(b"PRIV", v, 2), "-", []))
for i in range(SEC_N):
    en = R.random() < 0.5
    emit(line("stealth_set", set_resp(b"PRIV", b"1" if en else b"0"), "-", ["1" if en else "0"]))
RV = [b"0", b"1", b"12", b"3000", b"4294967295", b"4294967296", b"99999999999999999999", b"abc", b"", b" 5", b"+7", b"-1", b"12x", b"12345678901", b"123456789012"]
for i in range(SEC_N):
    emit(line("range_get", get_resp(b"RANGE", R.choice(RV), 12), "-", []))
for i in range(SEC_N):
    emit(line("baud_get", get_resp(b"BAUD", R.choice(RV), 12), "-", []))
for i in range(SEC_N):
    v = R.choice([0, 1, 2, 5, 100, 9999, 4294967295, R.randint(0, 4294967295)])
    emit(line("range_set", set_resp(b"RANGE", str(v).encode()), "-", [v]))
for i in range(SEC_N):
    v = R.choice([0, 1, 2, 5, 7, 100, 4294967295, R.randint(0, 4294967295)])
    emit(line("baud_set", set_resp(b"BAUD", str(v).encode()), "-", [v]))

# Grad-Werte, bei denen (Grad -> Bogenmass -> Grad) in %05.0f genau auf .5 (Minuten*1000) fallen: Gleichstand, gerade und ungerade
TIES = [0.7211749999997774, 0.351258333333225, 0.9277416666663804, 0.45674166666652577, 0.10344166666663475, 0.0028249999999991286, 0.8549416666664029, 0.6680416666664606, 0.47250833333318754, 0.8406916666664072, 0.22122499999993173, 0.2744249999999153, 0.8326249999997432, 0.6878749999997877, 0.5661083333331586, 0.40819166666654066, 0.30330833333323975, 0.7215916666664439, 0.29455833333324244, 0.44615833333319566, 0.5199749999998394, 0.38460833333321465, 0.6241416666664742, 0.8591249999997349, 0.5473416666664976, 0.4932416666665145, 0.9645416666663691, 0.7836083333330915, 0.186791666666609, 0.9610583333330367, 0.22829166666659623, 0.9958749999996928, 0.29572499999990876, 0.5736749999998229, 0.6043083333331469, 0.018824999999994187, 0.39562499999987794, 0.09232499999997151, 0.17997499999994448, 0.9157249999997173, 0.055608333333316176, 0.9928083333330269, 0.3376249999998958, 0.24277499999992508, 0.3223249999999006, 0.5868249999998189, 0.5488749999998307, 0.26657499999991774, 0.4433583333331965, 0.9453749999997083, 0.7044083333331159, 0.7806749999997591, 0.2064249999999363, 0.7670083333330967, 0.4883083333331827, 0.5954083333331496, 0.9066583333330537, 0.04599166666665248, 0.3298916666665649, 0.8172583333330812]

def dec_value(lo, hi):
    r = R.random()
    if r < 0.15: return R.choice(TIES) * R.choice([1, 1, -1])
    r = R.random()
    if r < 0.12: return R.choice([0.0, -0.0, 1.0, -1.0, 90.0, -90.0, 180.0, -180.0, 0.5, 59.99999999, 359.999999999, 100.0, 999.0, -999.0])
    if r < 0.30:
        # genaue Hälften: Grad + j/64 (Minuten * 1000 = j*937.5) -> Gleichstand in %05.0f
        return R.randint(0, 120) + R.choice([1, 3, 5, 7, 9, 11, 13, 63]) / 64.0 if R.random() < 0.7 else -(R.randint(0, 120) + R.choice([1, 3, 5, 7, 9, 11, 13, 63]) / 64.0)
    if r < 0.40: return R.randint(0, 999) + R.choice([1, 2, 3]) / 8.0
    if r < 0.45: return R.choice([1, -1]) * (R.randint(0, 100) + 59.9999999 / 60)
    return R.uniform(lo, hi)

def bits(v):
    return "%x" % struct.unpack(">Q", struct.pack(">d", v))[0]

def addwp_buf(lat, lon, short):
    tmp = lat
    if tmp < 0: nos, tmp = b"S", -tmp
    else: nos = b"N"
    dl = int(tmp)
    ml = (tmp - dl) * 60 * 1000
    tmp = lon
    if tmp < 0: eow, tmp = b"W", -tmp
    else: eow = b"E"
    dn = int(tmp)
    mn = (tmp - dn) * 60 * 1000
    sh = bytearray()
    for c in short:
        if len(sh) >= 6: break
        if c == 0: break
        if not (c < 0x20 or c == 0x24 or c == 0x2A): sh.append(c)
    return ("%02d%05.0f" % (dl, ml)).encode() + nos + b"," + ("%03d%05.0f" % (dn, mn)).encode() + eow + b"," + bytes(sh)

def static_str(b, n):
    b = b.split(b"\x00")[0]
    return b[:n - 1]

for i in range(N):
    pilot = txt(R.choice([0, 5, 20, 63, 70]), hi=0.1); pilot = bytes(b for b in pilot if b not in (0, 0x2A))
    copil = txt(5); copil = bytes(b for b in copil if b not in (0, 0x2A))
    atype = txt(R.choice([0, 5, 31, 40])); atype = bytes(b for b in atype if b not in (0, 0x2A))
    reg = txt(R.choice([0, 5, 31, 40])); reg = bytes(b for b in reg if b not in (0, 0x2A))
    cid = txt(R.choice([0, 3, 7, 10])); cid = bytes(b for b in cid if b not in (0, 0x2A))
    ntp = R.choice([0, 1, 2, 3, 3, 4, 6])
    tps = []
    for k in range(ntp):
        lat, lon = dec_value(-90, 90), dec_value(-180, 180)
        nm = txt(8); nm = bytes(b for b in nm if b)
        sh = txt(R.choice([0, 3, 6, 9, 12]), hi=0.3)
        sh = bytes(b for b in sh if b)
        tps.append((lat, lon, nm, sh))
    # erwartete Antworten in Reihenfolge der SetConfig-Aufrufe
    steps = [(b"PILOT", static_str(pilot, 64)), (b"GLIDERID", static_str(reg, 32)), (b"GLIDERTYPE", static_str(atype, 32)),
             (b"NEWTASK", b"Task"), (b"ADDWP", b"0000000N,00000000E,T")]
    for (lat, lon, nm, sh) in tps: steps.append((b"ADDWP", addwp_buf(lat, lon, static_str(sh, 32))))
    steps.append((b"ADDWP", b"0000000N,00000000E,L"))
    fail_at = R.randrange(len(steps)) if R.random() < 0.3 else -1
    stop_at = R.randrange(len(steps) + 1) if R.random() < 0.1 else len(steps)
    segs = []
    merged = bytearray()
    for si, (nm, val) in enumerate(steps):
        if si >= stop_at: break
        exp = expected_set(nm, val)
        if si == fail_at:
            segs.append(seg_b(bytes(merged))) if merged else None; merged = bytearray()
            segs += set_resp(nm, val)
            continue
        ans = exp + b"*%02X" % xor(exp) + b"\r\n"
        if R.random() < 0.5: merged += ans
        else:
            if merged: segs.append(seg_b(bytes(merged))); merged = bytearray()
            segs.append(seg_b(ans))
    if merged: segs.append(seg_b(bytes(merged)))
    segs = [s for s in segs if s]
    args = [H(pilot), H(copil), H(atype), H(reg), H(cid)] + ["%s:%s:%s:%s" % (bits(lat), bits(lon), H(nm), H(sh)) for (lat, lon, nm, sh) in tps]
    emit(line("decl", segs, "-", args, modes=(0, 1, 2, 3), wsv=("0:0:%d:0" % R.randint(1, 120)) if R.random() < 0.3 else None))

# ---------------------------------------------------------------- Einstellungen / Parser
for i in range(N):
    emit(line("parse", None, "-", [H(pflac_line())]))
for i in range(N):
    pl = pre_lines(R.choice([0, 1, 2, 4]))
    emit(line("parse", None, pre_arg(pl), [H(pflac_line())]))
for i in range(N):
    s = txt(R.choice([0, 3, 6, 10, 20, 60]), hi=0.3, spaces=True)
    s = bytes(b for b in s if b)
    emit(line("clean", None, "-", [H(s), R.choice([0, 1, 2, 6, 8, 20, 60, 89, R.randint(0, 89)])]))
SN = [b"PILOT", b"RANGE", b"BAUD", b"PRIV", b"X", b"COMPID", b""]
for i in range(N):
    names = [R.choice(SN) for _ in range(R.choice([0, 1, 2, 3, 5]))]
    names = [n for n in names if n or R.random() < 0.3]
    pl = setting_pre(names + [R.choice(SN)])
    emit(line("sall", [seg_b(noise_bytes())] if R.random() < 0.1 else None, pre_arg(pl), [H(n) for n in names]))
for i in range(SEC_N):
    nm = R.choice([b"PILOT", b"RANGE", b"BAUD", b"X", b"Y" * R.randint(1, 20)]); v = bytes(b for b in txt(R.choice([0, 5, 20])) if b not in (0, 0x2A))
    emit(line("sset", None, pre_arg(setting_pre([nm, b"RANGE", b"PILOT"])), [H(nm), H(v)]))
for i in range(SEC_N):
    nm = R.choice([b"PILOT", b"RANGE", b"X", b"Z" * R.randint(1, 40), b""])
    emit(line("sreq", None, "-", [H(nm)]))
for i in range(SEC_N):
    nm = R.choice(SN); pl = setting_pre([nm, R.choice(SN)])
    emit(line("swait", None, pre_arg(pl), [H(nm), R.choice([0, 1, 50, 99, 100, 101, 250, 500, 1000, 4294967295 // 100000])]))
for i in range(SEC_N):
    nm = R.choice(SN); pl = setting_pre([nm, R.choice(SN)])
    emit(line("sexists", None, pre_arg(pl), [H(nm)]))
for i in range(SEC_N):
    nm = R.choice(SN); pl = setting_pre([nm, R.choice(SN)])
    emit(line("sget", None, pre_arg(pl), [H(nm)]))
for i in range(SEC_N):
    nm = R.choice(SN); pl = setting_pre([nm, R.choice(SN)])
    emit(line("suns", None, pre_arg(pl), [H(nm), R.choice([0, 1, 7, 4294967295])]))

emit(line("nullport", None, "-", [], nocs=True, nows=True, nocancel=True))
emit(line("nullport", None, "-", [], nocs=True, nows=True))
# Port-Funktionen des Originals direkt: GetState, FullFlush, Declaration::GetName
for _ in range(max(250, N // 4)):
    emit(line("getstate", None, "-", []))
for _ in range(max(250, N // 4)):
    sg = []
    for _ in range(R.randint(0, 5)):
        k = R.random()
        if k < 0.55: sg.append(seg_b(txt(R.choice([1, 5, 300, 600]), 0.3).ljust(1, b"x")))
        elif k < 0.7: sg.append("Z")
        elif k < 0.85: sg.append("A%d" % R.choice([1, 50, 400, 600, 2000, 5000]))
        else: sg.append("T")
    emit(line("fflush", sg, "-", [R.choice([0, 1, 10, 100, 500, 600, 1000]), R.choice([0, 1, 100, 500, 1000, 3000, 10000])]))
for _ in range(max(250, N // 4)):
    ntp = R.randint(1, 4)
    tpl = ["%s:%s:%s:%s" % (bits(0.0), bits(0.0), H(txt(R.choice([1, 8, 40, 80]), 0.2)), H(txt(R.choice([1, 5, 9]), 0.2))) for _ in range(ntp)]
    emit(line("getname", None, "-", [R.randrange(ntp)] + tpl, nocs=True, nows=True, nocancel=True))

for _ in range(3):
    emit(line("rsleep", None, "-", []))

R.shuffle(out)
print("\n".join(out))
