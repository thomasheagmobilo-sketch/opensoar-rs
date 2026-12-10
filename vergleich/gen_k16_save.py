#!/usr/bin/env python3
# Testeingaben fuer drv_k16_save (Task/Serialiser.cpp SaveTask, SaveFile.cpp, DefaultTask.cpp). Aufruf: gen_k16_save.py [anzahl]
# Zufallsaufgaben als .tsk-XML: alle Aufgabentypen und Zonenformen, Start-/Zielbedingungen, optionale/leere Felder, Namen mit Umlauten und
# XML-Sonderzeichen, Grenzkoordinaten; ein Teil mit den wilden Werten des k2d-Generators. Ausgabe der Treiber = geschriebenes XML + Rundreise.
import sys, re
from k2d_gen import *
_src = open(__file__.replace("gen_k16_save.py", "gen_k2d_tsk.py"), encoding="utf-8").read()
exec(_src[:_src.index("def doc(db):")])   # num, attr, aname, loc_node, wp_node, oz_node, point, task_attrs ... wie k2d_tsk
N = int(sys.argv[1]) if len(sys.argv) > 1 else 2000
def fmt():
    v = fmt0()
    return v if float(v) > 0 else "1"
def fmt0():
    k = ri(0, 9)
    if k == 0: return ch(["1", "100", "500", "1000", "10000", "12345.678", "0.5", "1e3", "1e6", "2500000", "123456789", "0.000123", "1e-5", "99999.9"])
    if k == 1: return "%d" % ri(1, 500000)
    if k == 2: return "%.*f" % (ri(1, 9), rr() * 100000)
    if k == 3: return "%.*f" % (ri(1, 9), rr())
    return "%.2f" % (rr() * 50000)
def angle():
    return ch(["0", "90", "180", "270", "360", "45", "22.5", "359.999", "-45", "-0", "720", "1e2", "0.1", "12.3456789"]) if rr() < 0.5 else "%.*f" % (ri(0, 8), rr() * 360)
BASE = [0.0, 0.0]
def newbase():
    k = ri(0, 9)
    if k == 0: BASE[:] = [ch([180.0, -180.0]), (rr() * 2 - 1) * 60]
    elif k == 1: BASE[:] = [(rr() * 2 - 1) * 180, ch([0.0, 89.0, -89.0, 90.0, -90.0])]
    elif k == 2: BASE[:] = [ch([0.0, -0.0, 179.9, -179.9]), ch([0.0, 0.5, -0.5])]
    else: BASE[:] = [(rr() * 2 - 1) * 180, (rr() * 2 - 1) * 70]
def coord(lim, axis):
    b = BASE[axis]
    if rr() < 0.15: v = b
    else:
        v = b + (rr() * 2 - 1) * ch([0.001, 0.05, 0.5, 1.5])
        if axis == 0 and abs(v) > 180: v = b          # keine Spruenge ueber die Datumsgrenze (Abstand sonst riesig)
        if axis == 1 and abs(v) > 90: v = b
    k = ri(0, 9)
    if k == 0 and v == round(v): return ch(["%d" % v, "%d.0" % v, "%.6f" % v])
    if v == 0 and rr() < 0.3: return ch(["-0", "0", "-0.0", "0.000000"])
    return "%.*f" % (ri(0, 9), v)
SNAMES = ["Start", "TP1", "Ziel", "München", "Zürich-Köln", "Großer Ärger", "A&amp;B", "x&lt;y&gt;z", "Say &quot;hi&quot;", "it&apos;s",
          "a&amp;&lt;&gt;&quot;&apos;b", "Straße &#252;", "", " ", "  zwei  Leer ", "Name\twith\ttab", "€-Test", "Läng" + "e" * 60, "Berg&#x3C;", "BGA Nr. 5"]
def sname():
    return ch(SNAMES) if rr() < 0.7 else aname()
def attrs(pairs, p):
    return "".join(attr(n, v, p) for n, v in pairs)
def oz(tp):
    ts = {"Start": ["Line", "Cylinder", "Sector", "FAISector", "BGAStartSector", "MatCylinder", "SymmetricQuadrant", "Keyhole", "CustomKeyhole"],
          "Turn": ["Cylinder", "Sector", "FAISector", "Keyhole", "CustomKeyhole", "BGAFixedCourse", "BGAEnhancedOption", "SymmetricQuadrant", "MatCylinder", "Line"],
          "Area": ["Cylinder", "Sector", "Sector", "Cylinder", "Line", "MatCylinder"],
          "Finish": ["Line", "Cylinder", "Sector", "FAISector", "SymmetricQuadrant", "Keyhole"],
          "OptionalStart": ["Line", "Cylinder", "Sector", "FAISector", "BGAStartSector"]}[tp]
    t = ch(ts)
    a = ' type="%s"' % t
    if t == "Line": a += ' length="%s"' % fmt()
    elif t in ("Cylinder", "MatCylinder"): a += ' radius="%s"' % fmt()
    elif t == "Sector":
        a += ' radius="%s" start_radial="%s" end_radial="%s"' % (fmt(), angle(), angle())
        if rr() < 0.4: a += ' inner_radius="%s"' % fmt()
    elif t in ("CustomKeyhole",): a += ' radius="%s" inner_radius="%s" angle="%s"' % (fmt(), fmt(), angle())
    elif t == "SymmetricQuadrant": a += ' radius="%s" angle="%s"' % (fmt(), angle())
    elif t in ("Keyhole", "FAISector", "BGAFixedCourse", "BGAEnhancedOption", "BGAStartSector"):
        if rr() < 0.5: a += ' radius="%s"' % fmt()
    else: pass
    if rr() < 0.05: a = ""
    return "<ObservationZone%s/>" % a
def spoint(tp, nm=None):
    wa = ' name="%s"' % sname() if rr() < 0.95 else ""
    if rr() < 0.7: wa += ' id="%d"' % ri(0, 100000)
    if rr() < 0.4: wa += ' comment="%s"' % sname()
    if rr() < 0.8: wa += ' altitude="%s"' % ch(["0", "1", "100", "1234", "-50", "12.7", "2500.5", "9999", "0.5", "-0.4"])
    loc = '<Location longitude="%s" latitude="%s"/>' % (coord(180, 0), coord(90, 1))
    pa = ' type="%s"' % tp
    if tp in ("Start", "Turn", "Area", "Finish") and rr() < 0.3: pa += ' score_exit="%s"' % ch(["0", "1", "true", "false", "2"])
    s = "<Point%s><Waypoint%s>%s</Waypoint>%s</Point>" % (pa, wa, loc, oz(tp) if rr() < 0.95 else "")
    return s
def tattrs():
    a = ' type="%s"' % ch(["FAIGeneral", "FAITriangle", "FAIOR", "FAIGoal", "RT", "AAT", "MAT", "Mixed", "Touring"])
    if rr() < 0.7: a += ' aat_min_time="%d"' % ri(0, 40000)
    if rr() < 0.5: a += ' start_requires_arm="%d"' % ri(0, 1)
    if rr() < 0.5: a += ' start_score_exit="%d"' % ri(0, 1)
    if rr() < 0.5: a += ' start_max_speed="%s"' % ch(["0", "50", "55.5", "100", "27.777", "1e2", "0.1"])
    if rr() < 0.5: a += ' start_max_height="%d"' % ri(0, 20000)
    if rr() < 0.5: a += ' start_max_height_ref="%s"' % ch(["MSL", "AGL", "AGL", "MSL"])
    if rr() < 0.5: a += ' start_open_time="%s"' % ch(["12:30", "00:00", "23:59", "07:05", "13:45"])
    if rr() < 0.5: a += ' start_close_time="%s"' % ch(["13:45", "00:00", "23:59", "18:00", "09:09"])
    if rr() < 0.5: a += ' finish_min_height="%d"' % ri(0, 5000)
    if rr() < 0.5: a += ' finish_min_height_ref="%s"' % ch(["MSL", "AGL"])
    if rr() < 0.5: a += ' fai_finish="%d"' % ri(0, 1)
    if rr() < 0.3: a += ' pev_start_wait_time="%d"' % ri(0, 3600)
    if rr() < 0.3: a += ' pev_start_window="%d"' % ri(0, 7200)
    return a
def sdoc():
    newbase()
    n = ch([0, 1, 2, 3, 3, 4, 5, 6, 8])
    pts = []
    for i in range(n):
        tp = "Start" if i == 0 else ("Finish" if i == n - 1 else ch(["Turn", "Turn", "Area"]))
        pts.append(spoint(tp))
    for _ in range(ch([0, 0, 0, 1, 2, 3])):
        pts.append(spoint("OptionalStart"))
    ch(pts) if pts else None
    body = '<?xml version="1.0" encoding="utf-8"?>\n<Task%s>\n%s\n</Task>' % (tattrs(), "\n".join(pts))
    return body.encode("utf-8")
def wdoc():
    # wilde Werte (wie k2d_tsk): ungueltige Zahlen, fehlende Attribute, kaputtes XML
    n = ch([0, 1, 2, 3, 4, 5, 6])
    names = [aname() for _ in range(3)] + NAMES
    pts = "".join(point(i, n, names, None) for i in range(n))
    body = '<?xml version="1.0" encoding="utf-8"?>\n<Task%s>%s</Task>' % (task_attrs(), pts)
    if rr() < 0.1:
        body = body[:ri(0, len(body))]
        i = body.rfind("<Location")   # Abschnitt mitten in <Location ...>: Attribut fehlt (im Original nicht initialisiert, UB) -> davor kappen
        if i >= 0 and ">" not in body[i:]: body = body[:i]
    return body.encode("utf-8")
def lines():
    r = []
    d = sdoc() if rr() < 0.85 else wdoc()
    r.append("save %s" % tx(d))
    if rr() < 0.06: r.append("def %d %s" % (ri(0, 8), tx(d)))
    elif rr() < 0.03: r.append("def %d -" % ri(0, 8))
    return r
run(lines, N)
