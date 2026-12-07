#!/usr/bin/env python3
# Testeingaben fuer drv_k2d_tsk (TaskFileXCSoar, .tsk-XML + Deserialiser). Aufruf: gen_k2d_tsk.py [anzahl]
import sys
from k2d_gen import *
from k2d_gegen import gegen
N = int(sys.argv[1]) if len(sys.argv) > 1 else 2000
def num(kind="f"):
    k = ri(0, 14)
    if k == 0: return ch(["", " ", "abc", "-", "+", ".", "1e", "0x10", "1,5", "1.5.2"])
    if k == 1: return ch(["1e3", "1E3", "1e-5", "-1e2", "1.5e+2", "2e308", "1e-400", "nan", "inf"])
    if k == 2: return ch([" 12", "12 ", "\t7", "007", "+5", "-0", "-0.0", "0", "1,5"])
    if k == 3: return ch(["-1", "-100", "4294967295", "4294967296", "99999999999", "2147483648"])
    if kind == "u": return str(ri(0, 20000))
    if kind == "h": return ch(["0", "1", "100", "2000", "-5", "12.7"])
    return "%.*f" % (ri(0, 6), rr() * 400000 - 20000 if kind == "r" else rr() * 360 - 180)
def esc(s):
    return s.replace("&", "&amp;").replace("<", "&lt;").replace('"', "&quot;")
def attr(name, val, p=0.9):
    if rr() > p: return ""
    q = ch(['"', '"', '"', "'"])
    return " %s=%s%s%s" % (name, q, val if q == '"' or "'" not in val else val.replace("'", "&apos;"), q)
def aname():
    k = ri(0, 7)
    if k == 0: return ""
    if k == 1: return "A&amp;B"
    if k == 2: return "Ä-Test"
    if k == 3: return "Haus &#65;&#x42; &lt;x&gt;"
    return "".join(ch("ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghij0123456789 -_.") for _ in range(ri(1, 14)))
NAMES = ["Start", "TP1", "Ziel", "Alpha", "Berg", "Bonn", "X Y", ""]
def locnum(lim):
    # nur Werte, die gueltige Koordinaten ergeben (ungueltige loesen assert/UB im Original aus)
    return ch(["", " ", "abc", "-", "+", ".", "1e1", "1E1", "1e-5", "-1e1", "1.5e+1", " 12", "12 ", "\t7", "007", "+5", "-0", "-0.0", "0", "1,5", "1.5.2", "0x10", "%d" % lim, "%d" % -lim, "-%d.0" % lim, "%d.000001" % (lim - 1), "%.7f" % (rr() * 2 * lim - lim)])
def loc_node(lon, lat, vary=True):
    lo = lon if not vary or rr() < 0.7 else locnum(180)
    la = lat if not vary or rr() < 0.7 else locnum(90)
    t = ch(["<Location%s%s/>", "<Location%s%s></Location>", "<Location%s%s />"])
    return t % (attr("longitude", str(lo), 1.0), attr("latitude", str(la), 1.0))
def wp_node(name, lon, lat):
    s = "<Waypoint" + attr("name", name, 0.95) + attr("id", num("u"), 0.5) + attr("comment", aname(), 0.4) + attr("altitude", num("h"), 0.7) + ">"
    if rr() < 0.97: s += loc_node(lon, lat)
    s += "</Waypoint>"
    return s
OZT = ["Line", "Cylinder", "MatCylinder", "Sector", "FAISector", "SymmetricQuadrant", "Keyhole", "CustomKeyhole", "BGAStartSector", "BGAFixedCourse", "BGAEnhancedOption", "Unbekannt", "", "cylinder"]
def oz_node():
    t = ch(OZT)
    a = attr("type", t, 0.97)
    for n, k in [("radius", "r"), ("length", "r"), ("inner_radius", "r"), ("start_radial", "f"), ("end_radial", "f"), ("angle", "f")]:
        a += attr(n, num(k) if rr() < 0.5 else ("%d" % ri(0, 360) if k == "f" else str(ri(0, 100000))), 0.4)
    if t in ("SymmetricQuadrant", "CustomKeyhole"):
        # Radius <= 0 loest im Original assert(radius > 0) aus (UB in Release) -> nur positive Werte, Rest wie gehabt
        import re
        a = re.sub(r' radius=(["\'])[^"\']*\1', '', a)
        a += attr("radius", ch(["1", "100", "10000", "0.5", "123456.789", "1e3", " 7", "+5", "3,5"]), 0.8)
    return ch(["<ObservationZone%s/>", "<ObservationZone%s></ObservationZone>"]) % a
PT = ["Start", "Turn", "Area", "Finish", "OptionalStart", "Unknown", "", "start"]
def point(i, n, names, db):
    t = ["Start"] if i == 0 else (["Finish"] if i == n - 1 else ["Turn", "Turn", "Area"])
    t = ch(t) if rr() < 0.85 else ch(PT)
    name = ch(names)
    lon = "%.6f" % (rr() * 360 - 180); lat = "%.6f" % (rr() * 170 - 85)
    if db is not None and rr() < 0.5:
        # in DB eintragen: nah (innerhalb/ausserhalb 10 m) mit gleichem oder anderem Namen
        d = ch([0, 0.00005, 0.00008, 0.0002, 0.001])
        db.append((name.encode("utf-8") if rr() < 0.6 else ch(NAMES).encode(), float(lon) + d * ch([-1, 1]), float(lat) + d * ch([-1, 1]), ))
    s = "<Point" + attr("type", t, 0.97) + attr("score_exit", ch(["0", "1", "2", "true", ""]), 0.3) + ">"
    if rr() < 0.95: s += wp_node(name, lon, lat)
    if rr() < 0.7: s += oz_node()
    s += "</Point>"
    if rr() < 0.1: s = s.replace("</Point>", "<Extra/></Point>")
    return s
TT = ["FAIGeneral", "FAITriangle", "FAIOR", "FAIGoal", "RT", "AAT", "MAT", "Mixed", "Touring", "Foo", "", "rt"]
def task_attrs():
    a = attr("type", ch(TT), 0.9)
    a += attr("aat_min_time", num("u"), 0.7)
    a += attr("start_requires_arm", ch(["0", "1", "2", "-1", "", "x"]), 0.5)
    a += attr("start_score_exit", ch(["0", "1", "2"]), 0.5)
    a += attr("start_max_speed", num("r"), 0.5)
    a += attr("start_max_height", num("u"), 0.5)
    a += attr("start_max_height_ref", ch(["MSL", "AGL", "", "foo", "msl"]), 0.5)
    a += attr("start_open_time", ch(["12:30", "00:00", "23:59", "24:00", "7:5", "12:60", "12:30x", "12", ":30", "-1:30", " 5:30", "5:30 ", ""]), 0.5)
    a += attr("start_close_time", ch(["13:45", "00:00", "23:59", "24:00", "12:60", "x"]), 0.5)
    a += attr("finish_min_height", num("u"), 0.5)
    a += attr("finish_min_height_ref", ch(["MSL", "AGL", "x"]), 0.5)
    a += attr("fai_finish", ch(["0", "1", "5", "-3"]), 0.5)
    a += attr("pev_start_wait_time", num("u"), 0.4)
    a += attr("pev_start_window", num("u"), 0.4)
    return a
def doc(db):
    n = ch([0, 1, 2, 2, 3, 3, 4, 5, 6, 9])
    names = [aname() for _ in range(3)] + NAMES
    pts = "".join(point(i, n, names, db) for i in range(n))
    if rr() < 0.1: pts = pts.replace("<Point", "<!-- c --><Point", 1)
    if rr() < 0.08: pts = "<![CDATA[x<y]]>" + pts
    root = ch(["Task", "Task", "Task", "task", "Other"])
    e = ch([b"\n", b"\r\n"])
    body = ("<?xml version=\"1.0\" encoding=\"utf-8\"?>" + ch(["\n", "\r\n", ""]) if rr() < 0.7 else "") + "<%s%s>" % (root, task_attrs()) + ch(["\n", "", " "]) + pts + "</%s>" % root
    if rr() < 0.08: body = body.replace("></Task>", "/>") if False else body
    if rr() < 0.06:
        body = body[:ri(0, len(body))]
        # Abschnitt mitten in <Location ...> haette ein fehlendes Attribut zur Folge (im Original nicht initialisiert, UB) -> davor kappen
        i = body.rfind("<Location")
        if i >= 0 and ">" not in body[i:]: body = body[:i]
    if rr() < 0.04: body = body.replace("</Task>", "")
    b = body.encode("utf-8")
    if rr() < 0.1: b = b"\xef\xbb\xbf" + b
    if rr() < 0.3: b = b.replace(b"\n", e)
    if rr() < 0.04: b = b.replace(b"=", b" = ")
    return b
def lines():
    k = ri(0, 9)
    db = [] if k < 5 else None
    if k == 9: db = "="
    d = doc(db if isinstance(db, list) else None) if True else b""
    # DB erst nach dem Dokument bekannt
    if isinstance(db, list):
        pass
    ext = ch([".tsk", ".TSK", ".Tsk", ".tsk"])
    idx = 0
    dbs = mkdb(db) if isinstance(db, list) else ("=" if db == "=" else "-")
    r = [get(ext, d, idx, dbs)]
    if rr() < 0.2: r.append(lst(ext, d))
    return r
for _l in gegen("tsk"): print(_l)   # dauerhafte Gegeneingaben des Widerlegers (zusaetzlich zu N)
run(lines, N)
