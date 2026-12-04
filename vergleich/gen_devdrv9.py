#!/usr/bin/env python3
# SPDX-License-Identifier: GPL-2.0-or-later
# Übersetzt aus OpenSoar/XCSoar (Copyright The XCSoar Project)
# Generator für drv_devdrv9 (w8d: CAI302). Zeilenformat: siehe drv_devdrv9.cpp.
# Wegpunktnamen für wnav nur 0x20..0x7e (Original ToASCII bleibt bei nicht druckbaren Zeichen in einer Endlosschleife hängen, Manage.cpp).
import random, sys
R = random.Random(20261209)
N = int(sys.argv[1]) if len(sys.argv) > 1 else 2000
out = ["0 0 9600 0:0:0:0 - reg"]

def hx(b): return b.hex() if b else "-"
def g(x):
    x = float(x)
    return repr(x) if x == x and abs(x) != float("inf") else ("nan" if x != x else ("inf" if x > 0 else "-inf"))
def rb(n, nz=False):
    return bytes(R.randrange(1 if nz else 0, 256) for _ in range(n))
PR = bytes(range(0x20, 0x7f))
def pr(n): return bytes(R.choice(PR) for _ in range(n))

# ---- Eingabe-Schlüsselwerte ----
def deg(maxv):
    k = R.random()
    if k < 0.35: v = R.uniform(0, maxv)
    elif k < 0.55: v = R.randrange(0, int(maxv)) + R.randrange(0, 600000) / 600000.0 + R.choice([0, 0.5e-5, 1e-5, 0.9999e-5, 1.5e-6, 0.00000833])
    elif k < 0.70: v = R.randrange(0, int(maxv)) + R.choice([0.0, 1/60.0, 59/60.0, 0.9999999, 0.5, 0.05, 0.000167, 0.00016667, 59.99999/60, 59.99995/60])
    elif k < 0.85: v = R.choice([0.0, maxv, 90.0, 180.0, 359.99, 1000.5, 12345.678, 99999.99, float("nan"), 65535.0, 65536.5, 99999.0, float("inf"), float("-inf")])
    else: v = R.uniform(0, 5)
    return v * R.choice([1, 1, -1, -1, 1])
def pair(la, lo):
    # FormatGeoPoint-Puffer 32: nie beide unendlich
    # inf als Grad (10 Ziffern nach Sättigung) nur mit kleiner Gegenkoordinate (sonst Puffer-Überlauf im Original)
    if la in ("inf", "-inf"): lo = R.choice(["0.5", "nan", "-12.25", "179.5"])
    elif lo in ("inf", "-inf"): la = R.choice(["0.5", "nan", "-12.25", "89.5"])
    return la, lo
def elev():
    k = R.random()
    if k < 0.15: return "-"
    if k < 0.75: return g(R.uniform(-100, 4000))
    return g(R.choice([0.0, -0.4, 0.5, 1.5, 2.5, -1.5, 32767.9, 1e10, -1e10, 3e9, 1e300, float("nan"), -0.0]))

def port():
    r = R.random()
    if r < 0.6: return "0"
    if r < 0.75: return "%d" % R.choice([1, 2, 3, 5, 7])
    if r < 0.85: return "%d:%d" % (R.choice([0, 1, 5]), R.choice([100, 400, 700, 999, 1500, 2100]))
    return "%d:0:%d" % (R.choice([0, 1, 4]), R.randrange(1, 14))
def baudv(): return R.choice([9600] * 4 + [4800, 38400, 115200, 1200, 0])
def cancel(): return R.choice(["0"] * 12 + [str(R.randrange(1, 60))])
def cfg(baud):
    sp = R.choice([1, 1, 1, 0])
    bulk = R.choice([0, 115200, 115200, 38400, 9600, 57600, 19200, 4800, 2400, 1200, 14400, baud])
    nd = 1 if R.random() < 0.06 else 0
    return sp, bulk, "%d:%d:%d:%d" % (sp, bulk, R.choice([0] * 6 + [1, 2, 3, 4]), nd)

# ---- Port-Skript: Token ----
class S:
    def __init__(s, mode, sp, bulk, baud):
        s.t = []; s.mode = mode; s.sp = sp; s.bulk = bulk; s.baud = baud; s.ops = []
    def cmd(s): s.t.append(b"cmd>")
    def up(s): s.t.append(b"up>")
    def dn(s): s.t.append(b"dn>")
    def cmdmode(s):
        if s.mode != 2: s.cmd()
        s.mode = 2
    def upmode(s):
        if s.mode != 3: s.cmd(); s.up()
        s.mode = 3
    def dnmode(s):
        if s.mode != 4: s.cmd(); s.dn()
        s.mode = 4
    def short(s, payload, hdr=None):
        n = (len(payload) + 3) & 0xff if hdr is None else hdr
        s.t.append(bytes([n, R.randrange(256), R.randrange(256)]) + payload); s.up()
    def large(s, payload):
        n = len(payload) + 5
        h = bytes([n >> 8, n & 255, R.randrange(256), R.randrange(256), R.randrange(256)])
        if h[0] == 9 and h[1] >= 0x10: h = h[:2] + b"\x00\x00\x00"
        s.t.append(h + payload); s.up()
    def bulk_on(s):
        return s.sp and s.bulk != 0 and s.bulk != s.baud
    def setbaud(s):
        if s.mode != 2: s.cmd()
        s.cmd(); s.cmd(); s.mode = 2
    def enable_bulk(s):
        if s.bulk_on(): s.setbaud()
    disable_bulk = enable_bulk

def pilot_bytes():
    nm = R.choice([0, 3, 8, 12, 23, 24, 30])
    name = rb(nm, True)[:24]
    p = name + b"\x00" * (24 - len(name)) if nm < 24 else name
    if nm >= 24 and R.random() < 0.5: p = rb(24, True)
    return (p + rb(26))[:50]
def polar_bytes():
    return (rb(R.choice([0, 5, 12]), True)[:12].ljust(12, b"\x00") + rb(R.choice([0, 6, 11, 12]), True)[:12].ljust(12, b"\x00") + rb(14))[:38]

def scen_parse(s):
    for _ in range(R.randrange(1, 4)):
        if R.random() < 0.5: s.ops.append("clk,%s" % g(R.choice([0, 1, 5.5, 100, 1000.25])))
        k = R.random()
        def fld(maxv=2000, ints=False):
            q = R.random()
            if q < 0.08: return ""
            if q < 0.12: return R.choice(["x", "1x", "-", "nan", "--1"])
            if ints:
                return str(R.choice([0, 1, 5, 99, 100, 150, 199, 200, 1000, 1500, -5, -100, 30000, 2147483647, 99999999999]) if R.random() < 0.5 else R.randrange(-300, 3000))
            return g(R.choice([0, 1, 0.5, -3, 123.4, 1000, 1013.25, 99999, 1e9, -1e9]) if R.random() < 0.5 else R.uniform(-500, maxv))
        if k < 0.15: body = "PCAIB," + ",".join(fld() for _ in range(R.randrange(0, 4)))
        elif k < 0.45: body = "PCAID," + ",".join([fld(), fld(), fld(ints=True), fld()][:R.randrange(0, 5)])
        else:
            bearing = fld(400)
            norm = R.choice([fld(), g(R.uniform(0, 2000)), "0", "1999", "1999.5", "2000", "-1", "2000.01", "nan"])
            fl = [bearing, norm, fld(ints=True), fld(ints=True), fld(ints=True), fld(ints=True), fld(ints=True), fld(ints=True), fld(ints=True), fld(ints=True), fld(ints=True), fld(ints=True), fld(ints=True)]
            body = "!w," + ",".join(fl[:R.choice([13, 13, 13, 13, 0, 1, 2, 3, 5, 7, 9, 10, 11, 12])])
        if body[0] == "!": body = body  # kein '$'
        else: body = "$" + body
        inner = body[1:]
        cs = 0
        for ch in inner: cs ^= ord(ch)
        q = R.random()
        if q < 0.82: line = "%s*%02X" % (body, cs)
        elif q < 0.88: line = "%s*%02x" % (body, cs)
        elif q < 0.94: line = "%s*%02X" % (body, cs ^ R.randrange(1, 256))
        elif q < 0.97: line = body
        else: line = "%s*%02X\r\n" % (body, cs)
        s.ops.append("parse,%s" % hx(line.encode()))

def scen_simple(s):
    k = R.randrange(12)
    if k == 0: s.ops.append("link")
    elif k == 1: s.ops.append("nmea"); s.t.append(b"cmd>") if s.mode != 1 else None; s.mode = 1
    elif k == 2: s.ops.append("mc,%s" % g(R.choice([0, 0.5, 1.0, 2.0, 2.55, 3.5, 5.0, 10.0, -1.0, 0.049, 1e10, float("nan"), R.uniform(0, 6)])))
    elif k == 3: s.ops.append("bugs,%s" % g(R.choice([0, 0.5, 0.95, 0.994, 0.995, 1.0, 1.2, -0.1, 1e10, float("nan"), R.uniform(0, 1.2)])))
    elif k == 4: s.ops.append("ballast,%s" % g(R.choice([0, 0.5, 0.25, 0.049, 0.05, 0.15, 1.0, -0.1, 1e10, float("nan"), R.uniform(0, 1)])))
    else:
        name = ["reboot", "poweroff", "startlog", "stoplog", "vol", "clrpts", "clrpilot", "clrlog"][k - 4 - (0 if k >= 5 else 0)] if k - 4 < 8 and k >= 4 else "reboot"
        name = R.choice(["reboot", "poweroff", "startlog", "stoplog", "vol", "clrpts", "clrpilot", "clrlog"])
        s.cmdmode()
        s.cmd()
        if name in ("startlog", "stoplog", "vol", "clrpts", "clrpilot", "clrlog"): s.cmd()
        s.ops.append(name + (",%d" % R.choice([0, 1, 85, 170, 255, 300, 4294967295]) if name == "vol" else ""))

def scen_decl(s):
    nt = R.choice([0, 1, 2, 3, 4, 5, 6, 8])
    s.upmode()
    fail = R.choice([None] * 6 + [0, 1, 2, 3])
    stages = [rb(2), pilot_bytes(), rb(1), polar_bytes()]
    for i, st in enumerate(stages):
        if fail == i:
            s.t.append(bytes([R.choice([0, 1, 2]), R.randrange(256), R.randrange(256)])); break
        s.short(st)
    if fail is not None:
        s.ops.append("decl,%s,%s,%s" % (hx(pr(5)), hx(pr(5)), hx(pr(5)))); return
    s.cmd(); s.dn()
    for _ in range(2 + nt + 1): s.dn()
    tps = []
    for _ in range(nt):
        nm = R.choice([0, 1, 5, 11, 12, 13, 14, 20, 30])
        la, lo = pair(g(deg(90)), g(deg(180))); tps.append("%s:%s:%s:%s" % (la, lo, elev(), hx(pr(nm))))
    s.ops.append("decl,%s,%s,%s%s" % (hx(pr(R.choice([0, 3, 12, 23, 24, 30]))), hx(pr(R.choice([0, 5, 11, 12, 13, 20]))), hx(pr(R.choice([0, 6, 11, 12, 13]))), "".join("," + x for x in tps)))
    s.mode = 3

def scen_upload(s):
    k = R.randrange(9)
    if k == 0: s.upmode(); s.short(rb(32)); s.ops.append("ginfo")
    elif k == 1:
        s.upmode(); cnt = R.choice([0, 1, 2, 3, 4, 5, 6]); rs = R.choice([50, 50, 50, 64, 49, 128, 129, 70])
        s.short(bytes([cnt, rs, R.randrange(0, 8)]))
        i = 0
        while i < cnt:
            blk = min(8, cnt - i)
            n = blk * rs
            if n > 252 and R.random() < 0.8: n = (n // rs) * rs if (n // rs) * rs <= 252 else 252 // rs * rs
            payload = rb(n)
            s.short(payload[:252], hdr=(len(payload[:252]) + 3) & 0xff)
            i += 8
        s.ops.append("plist")
    elif k == 2:
        s.upmode()
        if R.random() < 0.15: s.t.append(bytes([R.choice([0, 1, 2]), 7, 9]))
        else: s.short(pilot_bytes() if R.random() < 0.9 else rb(R.randrange(1, 50)))
        s.ops.append("apilot")
    elif k == 3: s.upmode(); s.short(bytes([R.randrange(256), R.randrange(256), R.randrange(256)]) if R.random() < 0.7 else rb(R.choice([0, 2, 4]))); s.ops.append("npc")
    elif k == 4: s.upmode(); s.short(rb(38)); s.ops.append("navp,%d" % R.choice([0, 1, 7, 255, 4294967295]))
    elif k == 5:
        s.dnmode(); s.dn(); s.ops.append("%s,%s" % (R.choice(["wapilot", "addpilot"]), hx(pilot_bytes())))
    elif k == 6:
        s.dnmode(); s.dn(); s.ops.append("wpilot,%d,%s" % (R.choice([0, 1, 5, 191, 192, 4294967295, 4294967232]), hx(pilot_bytes())))
    elif k == 7:
        la, lo = pair(g(deg(90)), g(deg(180)))
        s.dnmode(); s.dn(); s.ops.append("wnav,%d,%s:%s:%s:%d:%x:%s:%s" % (R.choice([0, 1, 255, 65535, 4294967295]), la, lo, elev(), R.randrange(3), R.randrange(16), hx(pr(R.choice([0, 1, 5, 12, 13, 30, 63, 64, 80]))), hx(pr(R.choice([0, 3, 12, 13, 64, 70])))))
    else: s.dn(); s.ops.append("closenav")

def scen_unit(s):
    s.ops.append("unit,%s,%d,%d" % (hx(rb(50)), R.randrange(7), R.choice([0, 1, 2, 3, 4, 5, 255, 65535])))

def flist_entry():
    if R.random() < 0.3: return rb(36)
    return bytes([R.randrange(0, 40), R.randrange(0, 14), R.randrange(1, 32), R.randrange(24), R.randrange(60), R.randrange(60), R.randrange(24), R.randrange(60), R.randrange(60), R.randrange(24), R.randrange(60), R.randrange(60)]) + rb(24)
def scen_flist(s):
    s.enable_bulk(); s.upmode()
    nlist = R.choice([1, 2, 3, 8])
    for i in range(nlist):
        e = b"".join(flist_entry() for _ in range(8))
        s.large(bytes([R.randrange(256)]) + e)
    s.disable_bulk(); s.ops.append("flist")
def scen_dflight(s):
    s.enable_bulk(); s.upmode()
    bpb = R.choice([4, 10, 16, 33, 100]); nb = R.choice([1, 2, 3, 5])
    if R.random() < 0.06:
        s.large(rb(R.choice([0, 4, 6])))
        s.disable_bulk(); s.ops.append("dflight,%d,%s" % (R.choice([0, 1, 63, 255]), R.choice(["ok", "pre"]))); return
    s.large(bytes([R.randrange(256), bpb >> 8, bpb & 255, nb >> 8, nb & 255]))
    if R.random() < 0.08:
        s.large(rb(R.choice([0, 1])))
        s.disable_bulk(); s.ops.append("dflight,%d,%s" % (R.choice([0, 1, 63, 255]), R.choice(["ok", "pre"]))); return
    for i in range(nb):
        v = bpb if i < nb - 1 else R.choice([0, 1, bpb - 1, bpb])
        if i == nb - 1 and v == bpb: nb2 = 1
        s.large(bytes([v >> 8, v & 255]) + rb(v))
        if i == nb - 1 and v == bpb:
            s.large(bytes([0, 0]))
    sz = R.choice([0, 5, 100, 200, 201, 201, 202, 300, 65535])
    s.large(bytes([sz >> 8, sz & 255]) + pr(201))
    s.disable_bulk(); s.ops.append("dflight,%d,%s" % (R.choice([0, 1, 63, 255]), R.choice(["ok"] * 6 + ["bad", "pre", "dir"])))
def scen_misc(s):
    k = R.randrange(8)
    if k == 7: s.upmode(); s.large(rb(R.choice([0, 3, 50]))); s.ops.append("ufdata,%d,%d" % (R.randrange(2), R.choice([0, 3, 50, 60])))
    elif k == 0: s.ops.append("logq")
    elif k == 1:
        s.upmode()
        if R.random() < 0.85: s.large(rb(8) if R.random() < 0.8 else rb(R.choice([0, 7, 9])))
        s.ops.append("ufbin,%d" % R.choice([0, 1, 255, 4294967295]))
    elif k == 2: s.ops.append("nce")
    elif k == 3:
        body = R.choice(["$GPGGA,1,2,3", "$PCAIX,1", "!x,1", "$", "!", "$PCAI", "$PCAIBB,1", "!w1,2"])
        cs = 0
        for ch in body[1:]: cs ^= ord(ch)
        s.ops.append("parse,%s" % hx(("%s*%02X" % (body, cs)).encode()))
    elif k == 4:
        s.upmode(); n = R.randrange(0, 5)
        s.t.append(bytes([0, n, R.randrange(256), R.randrange(256), R.randrange(256)])[:R.choice([5, 5, 5, 3])]); s.ops.append("ginfo" if R.random() < 0.5 else "ufbin,1")
    elif k == 5:
        s.enable_bulk(); s.upmode()
        s.t.append(bytes([9, 0x10, 0, 0x0d, 0x0a]) + R.choice([b"", b"\nup>", b"\nup", b"x"])); s.t.append(R.choice([b"T", b"R", b"R"]))
        s.disable_bulk(); s.ops.append("flist")
    else:
        s.upmode(); s.t.append(bytes([9, 0x10, 0, 0x0d, 0x0a]) + b"\nup>"); s.t.append(bytes([0, 5, 1, 2, 3])); s.ops.append("ufbin,2")

def scen_bulk(s):
    if R.random() < 0.5: s.enable_bulk(); s.ops.append("bulkon")
    else: s.disable_bulk(); s.ops.append("bulkoff")

def corrupt(toks):
    if not toks or R.random() > 0.35: return toks
    i = R.randrange(len(toks)); k = R.random(); toks = list(toks)
    if k < 0.3: toks[i] = b"T"
    elif k < 0.45: del toks[i]
    elif k < 0.6: toks[i] = toks[i][:R.randrange(0, max(1, len(toks[i])))]
    elif k < 0.75: toks[i] = b"zz" + toks[i]
    elif k < 0.85: toks[i] = b"NO\r"
    elif k < 0.92: toks.insert(i, b"T")
    else: toks[i] = toks[i] + b"cmd>"
    return toks
def rx(toks):
    parts = []
    for t in toks:
        if t == b"T" or t == b"R": parts.append(t.decode()); continue
        if R.random() < 0.15: parts.append("A%d" % R.choice([1500, 1999, 2001, 2500, 4500, 4999, 5001, 8001, 15001, 59000, 60001]))
        if R.random() < 0.2 and len(t) > 1:
            k = R.randrange(1, len(t)); parts.append("b" + t[:k].hex()); parts.append("b" + t[k:].hex())
        else: parts.append("b" + t.hex())
    if R.random() < 0.3: parts.append("T")
    return "/".join(parts) if parts else "-"

SC = [(scen_parse, 12), (scen_simple, 15), (scen_decl, 12), (scen_upload, 22), (scen_unit, 2), (scen_flist, 12), (scen_dflight, 18), (scen_bulk, 5), (scen_misc, 12)]
def pick():
    x = R.uniform(0, sum(w for _, w in SC))
    for f, w in SC:
        x -= w
        if x <= 0: return f
    return SC[0][0]
def line():
    baud = baudv(); sp, bulk, c = cfg(baud)
    mode = int(c.split(":")[2])
    s = S(mode, sp, bulk, baud)
    for _ in range(R.choice([1, 1, 1, 2, 2, 3])): pick()(s)
    return "%s %s %d %s %s %s" % (port(), cancel(), baud, c, rx(corrupt(s.t)), ";".join(s.ops))

for _ in range(N): out.append(line())
# gezielte Fälle
up = b"up>"
out.append("0 0 9600 1:115200:0:0 - %s" % "bulkon;bulkoff")
# Übertragungsfehler mit Wiederholung (-2)
retry = bytes([9, 0x10, 0, 0x0d, 0x0a]) + b"\nup>"
fl = bytes([0]) + b"".join(flist_entry() for _ in range(8)); n = len(fl) + 5
good = bytes([n >> 8, n & 255, 0, 0, 0]) + fl + up
out.append("0 0 9600 0:0:3:0 %s flist" % "/".join("b" + x.hex() for x in (retry, good)))
out.append("0 0 9600 0:0:3:0 %s flist" % "/".join("b" + x.hex() for x in (retry, retry)))
out.append("0:0:2 0 9600 0:0:3:0 %s flist" % "/".join("b" + x.hex() for x in (retry, good)))
out.append("0 0 9600 0:0:3:0 %s flist" % "/".join(["b" + retry.hex(), "R"]))
out.append("0 0 9600 0:0:3:0 %s flist" % "/".join("b" + x.hex() for x in (bytes([9, 0x10, 0, 0x0d, 0x0a]) + b"xup>",)))
out.append("0 0 9600 0:0:3:0 %s flist" % "/".join("b" + x.hex() for x in (bytes([9, 0x0f, 0, 0x0d, 0x0a, 1, 2, 3, 4, 5, 6, 7, 8]),)))
# Baudraten
for b2 in (1200, 2400, 4800, 9600, 19200, 38400, 57600, 115200, 14400, 0, 300):
    out.append("0 0 9600 1:%d:0:0 %s bulkon;bulkoff" % (b2, "/".join(["bcmd>"[0:0] + "b" + b"cmd>".hex()] * 6)))
    out.append("0 0 %d 1:%d:2:0 %s bulkoff;bulkon" % (b2, 115200, "/".join(["b" + b"cmd>".hex()] * 6)))
out.append("0 0 9600 1:115200:0:1 %s bulkon" % "/".join(["b" + b"cmd>".hex()] * 6))
for opn in ("logq", "poweroff", "reboot", "startlog", "stoplog", "vol,3", "clrpts", "clrpilot", "clrlog", "nmea", "apilot", "ginfo", "plist", "npc"):
    out.append("0:0:1 0 9600 0:0:0:0 - %s" % opn)
    out.append("0 0 9600 0:0:0:0 - %s" % opn)
    out.append("0 0 9600 0:0:3:0 T %s" % opn)
    out.append("0 0 9600 0:0:2:0 T %s" % opn)
# mut3 (cai302.rs:551/558/565): Schreib-Zeitgrenze 100 ms genau: nach dem ersten 1-Byte-Write sind 101 bzw. 100 ms vergangen (HasExpired: Elapsed > Grenze)
for wsx in ("1:101", "1:100", "1:102", "2:50"):
    for opx in ("mc,2.5", "bugs,10", "ballast,0.5"):
        out.append("%s 0 9600 0:0:0:0 - %s" % (wsx, opx))
out.append("0 0 9600 0:0:0:0 - rsleep")
print("\n".join(out))
