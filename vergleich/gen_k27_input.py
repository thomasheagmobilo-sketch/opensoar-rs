#!/usr/bin/env python3
# Testeingaben fuer drv_k27_input (Input/InputEvents.cpp, InputEventsPage/ThermalAssistant/Traffic.cpp).
# Aufruf: gen_k27_input.py N (N = ungefaehre Zeilenzahl). Sitzungen: reset, host, rf <xci>, dann zufaellige Operationen.
# Erzwungen: Kette ueber next mit Abbruch durch global_running=false mitten in der Kette (stopon), Ereignis reiht GCE ein (enqon),
# Flavour-Ueberlagerung (Modus "<modus>.<flavour>" vorhanden / nicht vorhanden / zu lang), Tasten in Ueberlagerung und Grundmodus,
# Gesten mit mehreren Eintraegen, volle Warteschlangen, GCE/NE >= COUNT, Lua-Rueckgaben, Pan-Modus, kein Kartenfenster.
import random, sys
N = int(sys.argv[1]) if len(sys.argv) > 1 else 2000
r = random.Random(27003)
NAMEN = open(__file__.rsplit("/", 1)[0] + "/k21_namen.txt" if "/" in __file__ else "k21_namen.txt").read().splitlines()
def teil(k): return [l[2:] for l in NAMEN if l.startswith(k + " ")]
EVENTS = teil("E"); GCES = teil("G"); NES = teil("N")
KEYS = ["APP1", "APP2", "APP3", "APP4", "F1", "F2", "F3", "F4", "F5", "F6", "LEFT", "RIGHT", "UP", "DOWN", "RETURN", "ESCAPE", "MENU", "TAB"]
GEST = ["U", "D", "L", "R", "UD", "LRUD", "DUDU", "UL", "DR"]
MODES = ["default", "pan", "infobox", "Menu", "mine", "default.flav", "pan.flav", "mine.flav", "default.f2", "a" * 20, "a" * 20 + ".fl"]
FLAV = ["flav", "f2", "fl", "x", "", "flav2", "toolongflavourtoolongflavour" * 2]
# Ereignisse mit eigener Uebersetzung samt Eingaben
SPEZ = ["Page restore", "Page other", "Page", "ThermalAssistant", "FLARMRadar ForceToggle", "FLARMRadar", "FLARMRadar x", "FlarmTraffic", "Traffic show",
        "Traffic zoom auto toggle", "Traffic zoom in", "Traffic zoom out", "Traffic northup toggle", "Traffic details", "Traffic label toggle", "Traffic",
        "Traffic bogus", "FlarmDetails", "LockScreen"]
def hx(b):
    if isinstance(b, str): b = b.encode()
    return b.hex() if b else "-"
def ev_text():
    if r.random() < 0.55: return r.choice(SPEZ)
    e = r.choice(EVENTS)
    return e + (" " + r.choice(["", "in", "out", "a b", "toggle", "on", "off"]) if r.random() < 0.6 else "")
def xci():
    out = []
    for _ in range(r.randrange(0, 10)):
        out.append("mode=" + r.choice(MODES[:9]))
        t = r.choice(["key", "key", "key", "gce", "ne", "gesture", "label"])
        out.append("type=" + t)
        if t == "key": out.append("data=" + r.choice(KEYS))
        elif t == "gce": out.append("data=" + r.choice(GCES))
        elif t == "ne": out.append("data=" + r.choice(NES))
        elif t == "gesture": out.append("data=" + r.choice(GEST))
        else:
            out.append("location=" + str(r.randrange(0, 12)))
            out.append("label=L" + str(r.randrange(100)))
        for _ in range(r.choice([1, 1, 1, 2, 3, 4])):
            out.append("event=" + ev_text())
        out.append("")
    return "\n".join(out) + "\n"
def flag(p=0.5): return 1 if r.random() < p else 0
def host():
    return "host %d %d %d %d %d %d %d %d %d %d" % (flag(0.9), flag(0.3), flag(0.6), flag(0.5), flag(0.5), flag(0.1), flag(0.1), flag(0.1), flag(0.1), flag(0.2))
lines = []
def op():
    k = r.random()
    if k < 0.12: return "kname " + hx(r.choice(KEYS))
    if k < 0.17: return "key %d" % r.choice([0, 1, 2, 13, 27, 112, 113, 114, 115, 254, 255, 256, 1000, r.randrange(0, 600)])
    if k < 0.24: return "pkey %d %d" % (r.randrange(0, 12), r.randrange(0, 300))
    if k < 0.30: return "gest " + hx(r.choice(GEST + ["ZZ", "UDLR"]))
    if k < 0.34: return "isgest " + hx(r.choice(GEST + ["ZZ", "UDLR"]))
    if k < 0.46: return "proc %d" % r.choice([1, 2, 3, 50, 100, 150, 164, 165, 166, 167, 170, 180, r.randrange(0, 200)])
    if k < 0.51: return "nmea %d" % r.choice([0, 1, 5, 130, 131, 132, 133, r.randrange(0, 140)])
    if k < 0.56: return "gce %d" % r.choice([0, 1, 5, 20, 26, 27, 28, 29, r.randrange(0, 32)])
    if k < 0.62: return "enn %d" % r.randrange(0, 135)
    if k < 0.68: return "eng %d" % r.randrange(0, 30)
    if k < 0.76: return "timer"
    if k < 0.80: return "mode %d" % r.randrange(0, 10)
    if k < 0.83: return "moden " + hx(r.choice(MODES + ["Default", ""]))
    if k < 0.89: return "flavour " + (r.choice(["nul", "nul"]) if r.random() < 0.3 else hx(r.choice(FLAV)))
    if k < 0.91: return "isflavour " + (r.choice(["nul"]) if r.random() < 0.3 else hx(r.choice(FLAV)))
    if k < 0.93: return r.choice(["isdef", "modeid"])
    if k < 0.95: return r.choice(["showmenu", "hidemenu"])
    if k < 0.97: return "getmenu " + hx(r.choice(MODES + ["Default", ""]))
    if k < 0.99: return "fmi %d %d %d" % (r.randrange(0, 10), r.randrange(0, 10), r.choice([0, 1, 2, 5, 40, 100, 165, 166]))
    return host()
def sitzung():
    lines.append("reset")
    lines.append(host())
    if r.random() < 0.3: lines.append("rf nofile")
    else: lines.append("rf " + hx(xci()))
    if r.random() < 0.4:
        lines.append("stopon " + hx(r.choice(["eventZoom", "eventSetup", "eventMarkLocation", "eventStatus", "eventMode", "eventPage", "eventSounds"])))
    if r.random() < 0.4:
        lines.append("enqon %s %d" % (hx(r.choice(["eventZoom", "eventSetup", "eventMarkLocation", "eventStatus", "eventMode", "eventSounds"])), r.randrange(0, 28)))
    for _ in range(r.randrange(25, 70)):
        lines.append(op())
        if r.random() < 0.04: lines.append(host())
        if r.random() < 0.02: lines.append("rf " + hx(xci()))
# erzwungene Faelle
lines += ["reset", "host 1 0 1 1 1 0 0 0 0 0", "rf nofile", "showmenu", "hidemenu", "host 1 0 1 0 1 0 0 0 0 0", "showmenu", "host 1 0 0 0 1 0 0 0 0 0", "showmenu", "hidemenu",
          "host 1 1 1 1 1 0 0 0 0 0", "modeid", "mode 2", "modeid", "mode 0", "flavour nul", "flavour 666c6176", "isflavour nul", "isflavour 666c6176", "flavour nul", "isflavour nul",
          "timer", "eng 3", "eng 3", "timer", "gce 99", "nmea 4000"]
# erzwungen: alle Ereignisse (jede Traffic-Eingabe), Menuesuche ueber Ueberlagerungen, Tasten-Rueckfall, NUL in Flavour/Geste,
# setMode auf den gleichen Modus nach Neuladen
def block(m, t, d, evs, extra=()):
    return ["mode=" + m, "type=" + t, *(["data=" + d] if d else []), *extra, *["event=" + e for e in evs], ""]
z = []
for i, e in enumerate(SPEZ):
    z += block("default", "gesture", "U" + "D" * i, [e])
for m, loc, e in [("default", 1, "Zoom in"), ("default", 2, "Zoom out"), ("mine", 3, "Status a"), ("mine.flav", 3, "Status b"), ("mine", 4, "Status c"), ("mine.flav", 5, "Status d"), ("default.flav", 2, "Status e"), ("mine", 2, "Zoom out"), ("pan", 6, "Status f")]:
    z += block(m, "label", None, [e], ("location=%d" % loc, "label=X%d" % loc))
z += block("default", "key", "APP1", ["Zoom in"]) + block("default", "key", "APP2", ["Zoom out"]) + block("default.flav", "key", "APP2", ["Status g"])
z += block("default", "gesture", "U", ["Status h"])
z += block("mine", "key", "q", ["Status i"]) + block("mine.flav", "key", "w", ["Status j"])
z += block("default", "ne", "DOWN_IN_FLAP_POS", ["Status k"])
alle = "\n".join(z) + "\n"
lines += ["reset", "host 1 0 1 1 1 0 0 0 0 0", "rf " + hx(alle), "procall", "host 1 0 1 1 0 0 0 0 0 0", "procall", "fmiall",
          "flavour " + hx("flav"), "kname " + hx("APP1"), "kname " + hx("APP2"), "flavour " + hx("flav\0zz"), "isflavour " + hx("flav"), "isflavour " + hx("flav\0yy"),
          "kname " + hx("APP2"), "gest " + hx("U\0D"), "isgest " + hx("U\0D"), "reset", "rf nofile", "flavour " + hx("spaet"), "rf " + hx("\n".join(block("default.spaet", "key", "APP1", ["Status s"])) + "\n"),
          "mode 0", "kname " + hx("APP1"), "flavour nul",
          # Taste nur im Grundmodus des aktiven Modus: Ueberlagerung liefert 0 und muss zurueckfallen
          "reset", "rf " + hx(alle), "moden " + hx("mine"), "flavour " + hx("flav"), "kname " + hx("q"), "kname " + hx("w"), "reset",
          "rf " + hx(alle), "nmea 0", "nmea 1", "reset"]
while len(lines) < N: sitzung()
print("\n".join(lines[:max(N, 1)]))
