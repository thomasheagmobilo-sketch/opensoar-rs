#!/usr/bin/env python3
# Generator k25_menu: Menu/ExpandMacros.cpp (Makro-Expansion). Aufruf: gen_k25_menu.py <n> [seed]
# Zeile: <Einheit vspeed 4-8> <Puffergroesse> <Eingabe hex|-> [<Schluessel> <hexwert>]...
import random, struct, sys

NAMES = """CheckAirspace CheckTaskResumed CheckTask WaypointNext WaypointNextArm WaypointPrevious WaypointPreviousArm
AdvanceArmed CheckAutoMc MC_Value TaskAbortToggleActionName CheckTaskRestart TrafficZoomAutoToggleActionName
TrafficNorthUpToggleActionName CheckFLARM CheckWeather CheckCircling CheckVega CheckReplay CheckWaypointFile CheckLogger
CheckNet CheckTerrain CheckSTF AudioVolume AudioOnOff CheckAudioQuiet CheckAudioLoud LoggerActive SnailTrailToggleName
AirSpaceToggleName TerrainTopologyToggleName TerrainTopographyToggleName FullScreenToggleActionName ZoomAutoToggleActionName
TopologyToggleActionName TopographyToggleActionName TerrainToggleActionName AirspaceToggleActionName
MapLabelsToggleActionName MacCreadyToggleActionName AuxInfoToggleActionName DispModeClimbShortIndicator
DispModeCruiseShortIndicator DispModeAutoShortIndicator DispModeFinalShortIndicator AirspaceModeAllShortIndicator
AirspaceModeClipShortIndicator AirspaceModeAutoShortIndicator AirspaceModeBelowShortIndicator AirspaceModeAllOffIndicator
SnailTrailOffShortIndicator SnailTrailShortShortIndicator SnailTrailLongShortIndicator SnailTrailFullShortIndicator
AirSpaceOffShortIndicator AirSpaceOnShortIndicator FlarmDispToggleActionName NextPageName""".split()
TASKAUDIO = """CheckTaskResumed CheckTask WaypointNext WaypointNextArm WaypointPrevious WaypointPreviousArm AdvanceArmed CheckAutoMc MC_Value
TaskAbortToggleActionName CheckTaskRestart AudioVolume AudioOnOff CheckAudioQuiet CheckAudioLoud NextPageName""".split()
def pick(r, extra=()):
    return r.choice(TASKAUDIO) if r.random() < 0.5 else r.choice(NAMES + list(extra))
UNKNOWN = ["", "Foo", "checkflarm", "CheckFLARM ", " CheckFLARM", "NextPageNam", "NextPageNameX", "MC_Value2", "A" * 300, "x" * 70, "ä€😀"]
TITLES = ["", "Seite", "Karte", "Titel mit ä und €", "T" * 63, "T" * 64, "T" * 200, "ä" * 31, "ä" * 32, "ä" * 40, "a" * 62 + "ä", "a" * 61 + "€", "a" * 60 + "😀", "a" * 62 + "😀"]
PRE = ["", "", "A ", "Text ", "ä", "€", "😀", "x" * 20, "x" * 63, "x" * 64, "Lang " * 30]
POST = ["", "", " Ende", "ä", "😀 end", "y" * 70]
MC = [0.0, 1.0, 2.5, -1.0, 0.05, 9.95, 99.95, 100.0, 1e5, 1e300, -1e300, 12345.678, 1.5e-5, 0.5, 0.25, 4.45, float("inf"), float("-inf"), float("nan")]

def hexd(x): return "%016x" % struct.unpack("<Q", struct.pack("<d", x))[0]
def hs(s): return s.encode().hex() if s else "-"

def make(r):
    kind = r.random()
    if kind < 0.55:
        s = r.choice(PRE) + "$(" + pick(r) + ")" + r.choice(POST)
    elif kind < 0.72:
        s = "".join(r.choice(PRE) + "$(" + pick(r, UNKNOWN) + ")" for _ in range(r.randint(2, 5))) + r.choice(POST)
    else:
        special = ["$($(CheckFLARM))", "$(", "$(CheckFLARM", "$()", "$", "$(((", "$(A)$(", ")$(", "$(CheckFLARM)$(CheckFLARM)",
                   "a$()b", "$(NextPageName)", "$(MC_Value)$(MC_Value)$(MC_Value)", "x$(AudioVolume)", "$(AudioVolume)x", "$(CheckSTF)", "(CheckSTF)",
                   "$$(CheckSTF)", "$(CheckSTF))", "$(Check$(CheckSTF))", "$(NextPageName)$(NextPageName)$(NextPageName)"]
        s = r.choice(special)
        if r.random() < 0.3: s = r.choice(PRE) + s
        if r.random() < 0.3: s += r.choice(POST)
        if r.random() < 0.15: s = "$(" + r.choice(NAMES + UNKNOWN) + ")"
        if r.random() < 0.15: s = s + "$(" + "N" * r.randint(1, 80) + ")"
    # Ausgabegroesse: oft nahe der tatsaechlichen Laenge und an der Puffergrenze
    base = len(s.encode()) + r.choice([-3, -2, -1, 0, 0, 1, 2, 5, 40])
    destlen = r.choice([1, 2, 3, 4, 7, 16, 32, 64, 100, 256, r.randint(1, 80), max(1, base), max(1, base), max(1, base + 1), max(1, base - 1)])
    destlen = max(1, destlen)
    u = r.randint(4, 8)
    kv = []
    def b(k, p=0.6): kv.append((k, "%x" % (1 if r.random() < p else 0)))
    for k in ["task_valid", "ord_valid", "opt_starts", "has_next", "has_prev", "next_last", "prev_first", "started", "circling", "terrain_valid",
              "auto_mc", "flarm", "replay", "task", "as_empty", "wp_empty", "dev", "vega", "logger", "logger_on", "movement", "tz_auto", "tz_north",
              "full", "vario_on", "gauge", "as_on", "topo", "terrain_on", "autozoom", "aux"]:
        b(k, 0.8 if k in ("task_valid", "task", "has_next", "has_prev", "vario_on", "started", "opt_starts") else 0.5)
    kv.append(("ptm", "%x" % (1 if r.random() < 0.9 else 0)))
    kv.append(("traffic", "%x" % (1 if r.random() < 0.6 else 0)))
    kv.append(("task_type", "%x" % r.choice([0, 1, 1, 1, 2, 3])))
    kv.append(("auto_mc_mode", "%x" % r.randint(0, 2)))
    kv.append(("mc", hexd(r.choice(MC) if r.random() < 0.7 else r.uniform(-30, 30))))
    kv.append(("stf", "%x" % r.randint(0, 2)))
    kv.append(("adv", "%x" % r.randint(0, 5)))
    kv.append(("rasp", "%x" % r.choice([0, 1, 2, 3, 4, 5, 20, 21])))
    kv.append(("vol", "%x" % r.choice([0, 1, 1, 2, 2, 3, 4, 7, 8, 15, 16, 31, 32, 63, 64, 99, 99, 100, 100, 101, 127, 128, 200, 255, r.randint(0, 255)])))
    kv.append(("trail", "%x" % r.randint(0, 3)))
    kv.append(("as_mode", "%x" % r.randint(0, 5)))
    kv.append(("label", "%x" % r.randint(0, 4)))
    kv.append(("dmode", "%x" % r.randint(0, 3)))
    kv.append(("ptitle", hs(r.choice(TITLES))))
    r.shuffle(kv)
    return " ".join([str(u), str(destlen), hs(s)] + [x for p in kv for x in p])

def fest(s, vol, vario=1, mc=1.0, destlen=64):
    # feste Grenzfaelle (Mutanten menu_loud_grenze, menu_mc_invalid_nicht_zurueckgesetzt): Aufgabenverwalter da, Rest 0
    kv = [("ptm", "1"), ("task", "1"), ("vol", "%x" % vol), ("vario_on", "%x" % vario), ("mc", hexd(mc))]
    return " ".join(["4", str(destlen), hs(s)] + [x for p in kv for x in p])

def feste_faelle():
    out = []
    # CheckAudioLoud: Grenze volume >= 100 (99 gueltig, 100/101 ungueltig), mit und ohne Vario
    for vol in (0, 1, 2, 98, 99, 100, 101, 127, 255):
        for vario in (0, 1):
            out.append(fest("$(CheckAudioLoud)", vol, vario))
            out.append(fest("A$(CheckAudioLoud)B", vol, vario))
    # MC_Value setzt invalid zurueck: vorher ungueltig machendes Makro, danach MC_Value, auch mit Folge-Makro
    for vorher in ("CheckAudioQuiet", "CheckAudioLoud", "AudioOnOff", "CheckTask", "WaypointNext", "CheckTaskRestart", "CheckAutoMc"):
        for nachher in ("", "$(CheckSTF)", "$(CheckAudioQuiet)", "$(AudioVolume)"):
            for vol in (0, 1, 100):
                out.append(fest("$(" + vorher + ")$(MC_Value)" + nachher, vol, 1, 2.5))
                out.append(fest("$(" + vorher + ")x$(MC_Value)", vol, 0, 2.5))
    return out

r = random.Random(int(sys.argv[2]) if len(sys.argv) > 2 else 25)
n = int(sys.argv[1])
fe = feste_faelle()[:n]
for z in fe:
    print(z)
for _ in range(n - len(fe)):
    print(make(r))
