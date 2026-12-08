#!/usr/bin/env python3
# Testeingaben fuer drv_k21_input (Input/InputParser.cpp, InputConfig.cpp, InputKeys.cpp, InputLookup.cpp, InputDefaults.cpp, Menu/MenuData.cpp).
# Aufruf: gen_k21_input.py N. Erzwungene Randfaelle (feste Liste am Anfang, danach Zufall):
#  leere Zeilen, Tabs, \r, \r\n gemischt mit \n | Kommentare am Zeilenanfang und hinter Werten | "=val", "key=", nur "=" | doppelte Schluessel im Block
#  mode-Wechsel ohne Blockende | unbekannte type/event/Attribute | ungueltige, leere, sehr lange Tastennamen, extreme Zahlen | Leerzeichen um "="
#  Gross-/Kleinschreibung gemischt | Ueberlauf der Modus- (32) und Ereignistabelle (2048) | ungueltiges UTF-8, UTF-8-Kennung, "#CLEAR" | Zeilen > 16 KiB
# findNE wird nie mit unbekanntem Namen aufgerufen (das Original ruft dort strcmp(NULL) = Absturz).
import random, re, sys
N = int(sys.argv[1]) if len(sys.argv) > 1 else 2000
r = random.Random(21023)
R = __file__.rsplit("/", 2)[0] if "/" in __file__ else ".."
G = (R + "/ref/k21_gen/") if "/" in __file__ else "../ref/k21_gen/"
import os, subprocess
if not os.path.exists(G + "InputEvents_Text2Event.hpp"): subprocess.check_call([R + "/vergleich/k21_erzeuge.sh"], stdout=subprocess.DEVNULL)
def names(f): return re.findall(r'"([^"]*)"', open(G + f).read())
EVENTS = [n for n in re.findall(r'\{ "([A-Za-z0-9_]+)",', open(G + "InputEvents_Text2Event.hpp").read())]
GCES = names("InputEvents_Text2GCE.hpp")
NES = names("InputEvents_Text2NE.hpp")
KEYS = ["APP1", "APP2", "APP3", "APP4", "APP5", "APP6", "F1", "F2", "F3", "F4", "F5", "F6", "F7", "F8", "F9", "F10", "F11", "F12", "LEFT", "RIGHT", "UP", "DOWN", "RETURN", "ESCAPE", "MENU", "TAB",
        "VOLUME_UP", "BUTTON_A", "MEDIA_NEXT"]
BADKEYS = ["", "f1", "Return", "F13", "F0", "AB", "ESC", "ä", "€", "A" * 300, "a" * 1000, " ", "F1 ", "TAB\t", "1", "z", "~", "\x7f", "\xff", "APP7"]
MODES = ["default", "pan", "infobox", "Menu", "display1", "display2", "Default", "PAN", "m x", "a b c", " lead", "trail ", "x" * 23, "x" * 24, "x" * 25, "ä" * 13, "ä" * 12 + "ä", "", "  ", "m\ty"]
GEST = ["U", "D", "L", "R", "UD", "LRUD", "DUDU", "UDX", "u", "", "U D", "UU" * 40]
LOC = ["0", "1", "2", "3", "7", "63", "64", "65", "100", "1023", "1024", "1025", "4294967295", "4294967296", "99999999999999999999", "-1", "abc", "3x", "", " 5", "05", "+7", "0x10"]
LABELS = ["Zoom\\nIn", "a\\\\b", "\\r\\n", "\\q", "trail\\", "", "Menu", "$(CheckAirspace)", "x $(y)", "L" * 255, "L" * 256, "L" * 300, "üöä", "€" * 90, "€" * 86, "\\\\\\n"]
MISC = ["", "in", "out", "auto toggle", "a b c", "\\n", "x\\\\y", "\\r\\n\\\\\\n", "trail\\", "\\q\\", "äö", "m" * 2044, "m" * 2045, "m" * 2046, "\\n" * 1100, "\\\\" * 1030, " lead", "  two"]
def junk_bytes():
    return bytes([r.choice([0xff, 0xfe, 0xc0, 0x80, 0xe2, 0xf0, 0xc3])]) + bytes(r.choice(b"abc") for _ in range(r.randrange(0, 3)))
def enc(s):
    return s.encode("utf-8", "surrogatepass") if isinstance(s, str) else s
def ws():
    return r.choice(["", "", "", "", " ", "\t", "  "])
def case(s):
    k = r.random()
    return s.upper() if k < 0.04 else s.capitalize() if k < 0.08 else s
def value_key():
    return r.choice(KEYS) if r.random() < 0.75 else r.choice(BADKEYS) if r.random() < 0.8 else chr(r.randrange(33, 127))
def field(name):
    if name == "mode": return " ".join(r.choice(MODES[:6]) if r.random() < 0.8 else r.choice(MODES) for _ in range(r.randrange(1, 4))) if r.random() < 0.9 else r.choice(MODES)
    if name == "type": return r.choice(["key", "key", "key", "gce", "ne", "gesture", "label", "bogus", "Key", "", "KEY", "key ", "gesture"])
    if name == "data": return r.choice([value_key(), value_key(), r.choice(GCES), r.choice(NES), r.choice(GEST), r.choice(["xx", "AIRSPACE_NEAR ", "airspace_near", "", "NE_" ])]) if r.random() < 0.9 else r.choice(BADKEYS)
    if name == "event":
        e = r.choice(EVENTS) if r.random() < 0.85 else r.choice(["", "bogus", "Exit".lower(), "EXIT", " Exit", "Exit "])
        m = r.choice(MISC) if r.random() < 0.7 else ""
        return e + ((" " + m) if (m or r.random() < 0.1) else "")
    if name == "label": return r.choice(LABELS)
    if name == "location": return r.choice(LOC)
    return "x"
def tail(s):
    k = r.random()
    return s + (r.choice(["  # c", "#c", " #c", "\t", "   ", ""]) if k < 0.25 else "")
def record():
    fl = ["mode", "type", "data", "event", "label", "location"]
    sel = [f for f in fl if r.random() < 0.85]
    if r.random() < 0.5: sel = [f for f in fl if f in sel]
    else: r.shuffle(sel)
    lines = []
    for f in sel:
        v = field(f)
        sep = ws() + "=" + ws() if r.random() < 0.08 else "="
        lines.append(case(f) + sep + tail(v))
        if r.random() < 0.06: lines.append(case(f) + "=" + field(f))      # doppelter Schluessel
    if r.random() < 0.05: lines.insert(r.randrange(len(lines) + 1), r.choice(["=val", "key=", "=", "novalue", "  =", "x=y", "#c", "# ", "#", "\t", "  ", "bogus=1", "mode", "=mode=x"]))
    return lines
def doc():
    out = []
    if r.random() < 0.15: out.append(r.choice(["#CLEAR", "#CLEAR ", "#clear", " #CLEAR", "#CLEAR\t"]))
    for _ in range(r.randrange(1, 7)):
        out += record()
        out.append(r.choice(["", "", "", "", "  ", "\t", "#sep", ""]))
    if r.random() < 0.1: out.insert(0, "#CLEAR")
    return out
def eol_join(lines):
    k = r.random(); b = b""
    for i, l in enumerate(lines):
        e = r.choice([b"\n", b"\r\n"]) if k < 0.3 else b"\r\n" if k < 0.5 else b"\n"
        if r.random() < 0.01: e = b"\r"
        b += enc(l) + (e if i + 1 < len(lines) or r.random() < 0.7 else b"")
    return b
def big():
    k = r.random()
    if k < 0.35:   # Ereignistabelle ueberlaufen lassen (2048)
        return b"\n".join(b"mode=default\ntype=key\ndata=F%d\nevent=%s\n" % (1 + i % 12, enc(r.choice(EVENTS))) for i in range(r.choice([2040, 2047, 2048, 2049, 2100]))) + b"\n"
    if k < 0.7:    # Modustabelle ueberlaufen lassen (32)
        return b"\n".join(b"mode=m%d\ntype=key\ndata=A\nevent=Exit\nlocation=%d\nlabel=L%d\n" % (i, i % 70, i) for i in range(r.choice([27, 28, 29, 30, 31, 32, 33, 45]))) + b"\n"
    if k < 0.85:   # eine Zeile >16 KiB (BufferedReader vergroessert den Puffer)
        return b"mode=default\ntype=key\ndata=F1\nevent=Exit " + b"m" * r.choice([16000, 16384, 20000, 40000]) + b"\n\n#" + b"c" * r.choice([100, 20000])
    return b"mode=" + b"x " * r.choice([300, 600, 700]) + b"\ntype=key\ndata=F1\nevent=Exit\n"
SPECIAL = [
    b"", b"\n", b"\r\n\r\n", b"#CLEAR", b"#CLEAR\n", b"=\n", b"=val\nmode==\n", b"mode=default\ntype=key\ndata=F5\nevent=Exit\n",
    b"mode=default\ntype=key\ndata=F5\nevent=Exit\n\n", b"mode=default\r\ntype=key\r\ndata=F5\r\nevent=Exit\r\n\r\nmode=pan\ntype=key\ndata=F6\nevent=Exit\n",
    b"\tmode=default\n", b"mode = default\ntype = key\ndata = F5\nevent = Exit\n", b"Mode=default\nTYPE=key\nData=F5\nEvent=Exit\n",
    b"mode=default # c\ntype=key\ndata=F5 # c\nevent=Exit # c\n", b"mode=default\nmode=pan\ntype=key\ndata=F1\nevent=Exit\n",
    b"mode=default\ntype=key\ndata=F1\nevent=Exit\nmode=pan\ntype=key\ndata=F2\nevent=Exit\n", b"mode=a\ntype=bogus\nevent=Exit\n", b"mode=a\ntype=key\ndata=\nevent=Exit\n",
    b"mode=a\ntype=key\ndata=ZZZZ\nevent=Nope\n", b"mode=a\ntype=key\ndata=" + b"Q" * 300 + b"\nevent=Exit\n", b"mode=a\ntype=gce\ndata=NOPE\nevent=Exit\n",
    b"mode=a\ntype=gesture\ndata=UDX\nevent=Exit\n", b"mode=a\ntype=ne\ndata=DOWN_IN_FLYING\nevent=Exit\n", b"mode=a\ntype=label\nlocation=3\nlabel=x\nevent=Exit\n",
    b"mode=a\ntype=key\ndata=F1\nevent=Exit\nlocation=99999999999999999999\nlabel=A\n", b"mode=a\ntype=key\ndata=F1\nevent=\n", b"mode=a\ntype=key\ndata=F1\nevent= x\n",
    b"mode=a\nlabel=\xff\xfe\nevent=Exit\n", b"mode=a\nlabel=\xef\xbb\xbfBOM\ntype=key\ndata=F1\nevent=Exit\n", b"label=\xef\xbb\xbf\n", b"mode=\xc3\n", b"mode=a\nevent=Exit \xe2\x82\n",
    b"x" * 300 + b"\n", b"\xff\n", b"\x00\n", b"mode=a\x00b\ntype=key\ndata=F1\nevent=Exit\n", b"unknown=1\nmode=a\ntype=key\ndata=F2\nevent=Exit\n",
    b"mode=a\ntype=gesture\ndata=UD\nevent=Exit\n\nmode=a\ntype=gesture\ndata=UD\nevent=Exit\n\nmode=b\ntype=gesture\ndata=U\nevent=Exit\n\nmode=b\ntype=gesture\ndata=\nevent=Exit\n",
    b"mode=a\ntype=key\ndata=F1\nevent=Exit\n#CLEAR\nmode=b\ntype=key\ndata=F2\nevent=Exit\n", b"mode=a\ntype=" + b"t" * 300 + b"\n\n",
    b"mode=a\ntype=key\ndata=F1\nevent=Exit\nlocation=3\nlabel=" + b"Q" * 300 + b"\n", b"mode=a\ntype=key\ndata=F1\nevent=Exit\nlocation=3\nlabel=" + b"Q" * 255 + b"\n",
    b"#" + b"c" * 524300 + b"\nmode=a\ntype=key\ndata=F1\nevent=Exit\n", b"#" + b"c" * 524286 + b"\nmode=a\ntype=key\ndata=F1\nevent=Exit\n", b"mode=a\ntype=key\ndata=F1\nevent=Exit\n#" + b"c" * 550000,
    b"mode=a\ntype=key\ndata=F1\nevent=Exit\n\r\n\r\n\n", b"\n\n\nmode=a\ntype=key\ndata=F1\nevent=Exit", b"mode=a\ntype=key\ndata=F1\nevent=Exit\r", b"mode=a\r\rtype=key\r",
]
cases = []
for s in SPECIAL: cases += ["reset", "parse " + (s.hex() or "-")]
EX = [e for e in EVENTS if e != "Exit"][:2]
EXTRA = [b"mode=a\ntype=key\ndata=F1\nevent=\xff\xfe\n", b"mode=a\ntype=key\ndata=F1\nevent=Exit \xc3\n", b"mode=a\ntype=key\ndata=F1\nevent=\xc3\xa4x\n", b"#" + b"c" * 524287, b"#" + b"c" * 524286, b"mode=a\ntype=key\ndata=F1\nevent=Exit\n#" + b"c" * 524200 + b"\n" + b"#" * 300000,
         b"mode=a\ntype=key\ndata=\xef\xbb\xbfF1\nevent=Exit\n", b"mode=\xef\xbb\xbfa\ntype=key\ndata=F1\nevent=Exit\n", b"mode=a\ntype=\xef\xbb\xbfkey\ndata=F1\nevent=Exit\n",
         b"mode=a\ntype=key\ndata=F1\nevent=\xef\xbb\xbfExit\n", b"mode=" + b"ab " * 340 + b"ZYY\ntype=key\ndata=F1\nevent=Exit\n", b"mode=" + b"ab " * 340 + b"ZYYYY\ntype=key\ndata=F1\nevent=Exit\n",
         b"mode=a\ntype=gesture\ndata=UD\nevent=Exit\n\nmode=b\ntype=gesture\ndata=UD\nevent=" + EX[0].encode() + b"\n\nmode=c\ntype=gesture\ndata=UD\nevent=" + EX[1].encode() + b"\n",
         b"mode=default\ntype=key\ndata=F1\nevent=Exit\nlocation=3\nlabel=$(CheckAirspace)\n", b"mode=default\ntype=key\ndata=F1\nevent=Exit\nlocation=4\nlabel=$$(x\n", b"mode=default\ntype=key\ndata=F1\nevent=Exit\nlocation=5\nlabel=a$(\n"]
for e in EXTRA: cases += ["reset", "parse " + e.hex(), "mi 0 3", "mi 0 4", "mi 0 5", "dump"]
cases += ["defs", "parse " + b"mode=a\ntype=key\ndata=F1\nevent=Exit\n\nmode=default\ntype=key\ndata=F2\nevent=Exit\n".hex()]
for m in range(0, 14):
    for c in (265, 266, 269, 105): cases.append("key %d %d" % (m, c))
cases += ["defs", "dump", "parse -", "defs", "parse " + b"mode=default\ntype=key\ndata=F5\nevent=Exit\n".hex(), "reset", "dump"]
for m in range(0, 32): cases.append("key %d %d" % (m, 269))
cases += ["defs", "mi 0 0", "mi 0 1", "mi 0 5", "mi 1 3", "mi 3 63", "fbe 0 0", "fbe 0 1", "fbe 3 9", "fbe 31 0", "reset", "mi 0 0", "fbe 0 0", "fbe 0 7"]
for k in KEYS + BADKEYS + ["\xe4", "A", "a", "Z", "z", "0", "?"]: cases.append("kn " + (enc(k).hex() if k else "-"))
for e in EVENTS: cases.append("fe " + e.encode().hex())
for e in ["", "bogus", "exit", "Exit "]: cases.append("fe " + (e.encode().hex() if e else "-"))
for g in GCES + ["", "x", "airspace_near"]: cases.append("fg " + (g.encode().hex() if g else "-"))
for g in NES: cases.append("fn " + g.encode().hex())
for m in MODES: cases += ["lm " + (enc(m).hex() or "-"), "mm " + (enc(m).hex() or "-")]
body = len(cases)
while len(cases) < N:
    o = r.random()
    if o < 0.50 or len(cases) + 2 >= N:
        if r.random() < 0.6: cases.append("reset")
        elif r.random() < 0.3: cases.append("defs")
        cases.append("parse " + ((eol_join(doc()) if r.random() < 0.96 else big()).hex() or "-"))
    elif o < 0.55:
        d = eol_join(doc())
        if r.random() < 0.5: d = b"mode=a\n" + r.choice([b"label=", b"event=Exit ", b"mode=", b"type=", b"data=", b"location="]) + junk_bytes() + b"\ntype=key\ndata=F1\nevent=Exit\n" + d
        else: d = d[:r.randrange(0, len(d) + 1)]
        cases.append("parse " + (d.hex() or "-"))
    elif o < 0.62:
        if r.random() < 0.4: cases.append("defs")
        cases.append("key %d %d" % (r.randrange(0, 32), r.choice([0, 1, 65, 255, 256, 269, 270, 383, 384, 385, 100000, 4294967295, r.randrange(0, 400)])))
    elif o < 0.68: cases.append("kn " + (enc(value_key()).hex() or "-"))
    elif o < 0.72: cases.append("fe " + (enc(r.choice(EVENTS + ["", "x", "exit"])).hex() or "-"))
    elif o < 0.76: cases.append("fg " + (enc(r.choice(GCES + ["", "x"])).hex() or "-"))
    elif o < 0.79: cases.append("fn " + enc(r.choice(NES)).hex())
    elif o < 0.83: cases.append(r.choice(["lm", "mm", "am"]) + " " + (enc(r.choice(MODES)).hex() or "-"))
    elif o < 0.87: cases.append("ae %d %s %d" % (r.randrange(0, 80), enc(r.choice(MISC)).hex() or "-", r.choice([0, 1, 5, 2047, 4294967295])))
    elif o < 0.92: cases.append("ak %d %d %d" % (r.randrange(0, 32), r.choice([0, 1, 65, 269, 383, 384, 385, 5000, 4294967295]), r.choice([0, 1, 2, 65535, 65536, 70000])))
    elif o < 0.96: cases.append("ad %d %d %s %d" % (r.randrange(0, 32), r.choice([0, 1, 63, 64, 65, 1000]), enc(r.choice(LABELS)).hex() or "-", r.choice([0, 1, 2, 9999])))
    elif o < 0.98:
        if r.random() < 0.5: cases.append("defs")
        cases.append(r.choice(["mi %d %d" % (r.randrange(0, 32), r.randrange(0, 64)), "mi %d %d" % (r.randrange(0, 4), r.randrange(0, 20)), "fbe %d %d" % (r.randrange(0, 32), r.choice([0, 1, 2, 5, 9, 30, 100, 9999]))]))
    else: cases.append("dump")
for c in cases[:N]: print(c)
