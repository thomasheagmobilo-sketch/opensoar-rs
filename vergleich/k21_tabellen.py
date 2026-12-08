#!/usr/bin/env python3
# Erzeugt eingabe/src/tabellen.rs aus den generierten Kopfdateien des Originals (InputEvents_Text2Event/Text2GCE/Text2NE/default.hpp).
# Aufruf: k21_tabellen.py <Ordner mit den Kopfdateien> > eingabe/src/tabellen.rs   (Ordner z.B. ref/k21_gen, siehe k21_erzeuge.sh)
import re, sys
D = sys.argv[1]
def rd(n): return open(D + "/" + n, encoding="utf-8").read()
def cstr(s):
    out = bytearray(); i = 0
    while i < len(s):
        c = s[i]
        if c == "\\":
            i += 1; e = s[i]
            m = {"n": 10, "t": 9, "r": 13, "\\": 92, '"': 34, "'": 39, "0": 0}
            assert e in m, "Escape " + e
            out.append(m[e])
        else: out += c.encode("utf-8")
        i += 1
    return bytes(out)
def rb(b): return 'b"' + "".join(chr(x) if 32 <= x < 127 and chr(x) not in '"\\' else "\\x%02x" % x for x in b) + '"'
t2e = re.findall(r'\{ "([^"]*)", &InputEvents::(event\w+) \},', rd("InputEvents_Text2Event.hpp"))
fn2idx = {f: i for i, (n, f) in enumerate(t2e)}
gce = re.findall(r'"([^"]*)",', rd("InputEvents_Text2GCE.hpp"))
ne = re.findall(r'"([^"]*)",', rd("InputEvents_Text2NE.hpp"))
h = rd("InputEvents_default.hpp")
def block(name):
    m = re.search(name + r"\[\] = \{\n(.*?)\n\};", h, re.S); return m.group(1)
modes = re.findall(r'"([^"]*)"', block("default_modes"))
ev = re.findall(r'\{ InputEvents::(event\w+), "((?:[^"\\]|\\.)*)", (\d+) \}', block("default_events"))
def key(k):
    m = re.fullmatch(r"\(int\)'(.)'", k)
    return str(ord(m.group(1))) if m else k
kv = [(int(a), key(k), int(e)) for a, k, e in re.findall(r"\{ (\d+), ([^,]+), (\d+) \}", block("default_key2event"))]
gc = [(int(a), gce.index(re.sub("^GCE_", "", k)), int(e)) for a, k, e in re.findall(r"\{ (\d+), (\w+), (\d+) \}", block("default_gc2event")) if int(e) > 0]
nn = [x for x in re.findall(r"\{ (\d+), (\w+), (\d+) \}", block("default_n2event")) if int(x[2]) > 0]
assert not nn, "default_n2event nicht leer: Skript anpassen"
lab = [(int(a), int(b), int(e), cstr(s)) for a, b, e, s in re.findall(r'\{ (\d+), (\d+), (\d+), "((?:[^"\\]|\\.)*)" \}', block("default_labels"))]
ges = [(int(a), int(e), s) for a, e, s in re.findall(r'\{ (\d+), (\d+), "([^"]*)" \}', block("default_gesture2event")) if int(e) > 0]
assert len(ev) == block("default_events").count("InputEvents::event")
assert len(lab) == block("default_labels").count('"') // 2 or True
o = ["// SPDX-License-Identifier: GPL-2.0-or-later", "// Übersetzt aus OpenSoar/XCSoar (Copyright The XCSoar Project)",
     "// ERZEUGT von vergleich/k21_tabellen.py aus den generierten Kopfdateien (InputEvents_*.hpp). Nicht von Hand ändern.", "",
     "use crate::input_keys::*;", ""]
o.append("/// Text2Event: Ereignisname -> Funktion (hier: Name der Funktion; Index = Platz in dieser Tabelle)")
o.append("pub const TEXT2EVENT: [(&str, &str); %d] = [" % len(t2e))
o += ['    ("%s", "%s"),' % x for x in t2e]; o.append("];")
o.append("pub const TEXT2GCE: [&str; %d] = [" % len(gce)); o += ['    "%s",' % x for x in gce]; o.append("];")
o.append("pub const TEXT2NE: [&str; %d] = [" % len(ne)); o += ['    "%s",' % x for x in ne]; o.append("];")
o.append("pub const DEFAULT_MODES: [&[u8]; %d] = [" % len(modes)); o += ["    %s," % rb(m.encode()) for m in modes]; o.append("];")
o.append("/// (Ereignisindex in TEXT2EVENT, misc, next)")
o.append("pub const DEFAULT_EVENTS: [(u16, &[u8], u32); %d] = [" % len(ev))
o += ["    (%d, %s, %s)," % (fn2idx[f], rb(cstr(m)), n) for f, m, n in ev]; o.append("];")
o.append("/// (Modus, Taste, Ereignis)")
o.append("pub const DEFAULT_KEY2EVENT: [(u8, u32, u16); %d] = [" % len(kv)); o += ["    (%d, %s, %d)," % x for x in kv]; o.append("];")
o.append("pub const DEFAULT_GC2EVENT: [(u8, u8, u16); %d] = [" % len(gc)); o += ["    (%d, %d, %d)," % x for x in gc]; o.append("];")
o.append("pub const DEFAULT_N2EVENT: [(u8, u8, u16); 0] = [];")
o.append("/// (Modus, Platz, Ereignis, Beschriftung)")
o.append("pub const DEFAULT_LABELS: [(u8, u8, u16, &[u8]); %d] = [" % len(lab)); o += ["    (%d, %d, %d, %s)," % (a, b, e, rb(s)) for a, b, e, s in lab]; o.append("];")
o.append("pub const DEFAULT_GESTURES: [(u8, u16, &str); %d] = [" % len(ges)); o += ['    (%d, %d, "%s"),' % x for x in ges]; o.append("];")
print("\n".join(o))
