# Spezifikationen je Treiber (von gen_devdrv.py per exec geladen). Feldarten siehe field().
SPEC["westerboer"] = dict(protos=[
    ("$PWES0", ["-", "i:-999:999", "-", "i:-999:999", "-", "-", "u:0:99999", "u:0:99999", "u:0:9999", "u:0:9999", "u:0:999", "i:-999:999"], 6),
    ("$PWES1", ["-", "i:0:70", "i:0:1", "-", "-", "-", "i:0:300", "i:0:100"], 4),
])

def M(n): return ["m"] * n
def P(prefix, n, w=1): return (prefix, M(n), w)
def cs(body):
    c = 0
    for b in body[1:].encode("latin-1"): c ^= b
    return ("%s*%02X" % (body, c)).encode("latin-1")

SPEC["vaulter"] = dict(protos=[P("$PITV3", 6, 4), P("$PITV4", 3, 3), P("$PITV5", 9, 4)])
SPEC["eye"] = dict(protos=[P("$PEYA", 14, 5), P("$PEYI", 14, 5)])
SPEC["b50"] = dict(protos=[P("$PBB50", 10, 6)])
SPEC["zander"] = dict(protos=[P("$PZAN1", 3, 2), P("$PZAN2", 4, 2), ("$PZAN3", ["m", "m", "m", "f:0:360:1", "i:0:300", "ch:A|V", "ch:A|V|N", "ch:A|V"], 4), P("$PZAN4", 4, 2), ("$PZAN5", ["ch:SF|VA|XX|"], 2)])
SPEC["levil"] = dict(sum=False, protos=[("$RPYL", ["i:-1800:1800", "i:-900:900", "i:-3600:3600", "i:-900:900", "i:-900:900", "i:-100:100", "i:0:3"], 5), ("$APENV1", ["i:0:300", "i:-1000:40000", "-", "-", "-", "i:-3000:3000"], 5)])
SPEC["cprobe"] = dict(sum=False, protos=[("$PCPROBE", ["c:T", "x:4", "x:4", "x:4", "x:4", "x:4", "x:4", "x:4", "x:4", "x:4", "x:4", "x:4", "x:4"], 9), ("$PCPROBE", ["ch:T|X", "x:4", "x:4"], 2)])
SPEC["condor"] = dict(sum=False, protos=[P("$LXWP0", 14, 4), ("$LXWP0", ["ch:N|Y", "f:0:300:1", "f:0:3000:1", "f:-5:5:2"] + ["-"] * 6 + ["i:0:359", "i:0:100", "-", "-"], 6), ("$LXWP2", ["m", "m", "m"], 2), ("$LXWP1", ["s:8", "s:8"], 1)])
SPEC["flynet"] = dict(sum=False, protos=[("_PRS ", ["x:5"], 6), ("_BAT ", ["x:3"], 3)],
    raw=[lambda: b"_PRS 18A3B", lambda: b"_PRS ", lambda: b"_BAT 64", lambda: b"_PRS -1F", lambda: b"_PRSx12", lambda: b"_BAT 5\x00zz", lambda: b"_PRS 18A3B\x00"],
    burst=("_PRS ", ["x:5"]))
SPEC["flymaster"] = dict(protos=[("$VARIO", ["f:-30:30:1", "f:0:100:1", "i:-9999:9999", "i:0:1", "i:0:1000"], 6)])
SPEC["posigraph"] = dict(sum=False, protos=[("$GPWIN", ["m"] * 9 + ["ch:A|V|N"], 6)])
SPEC["thermalexpress"] = dict(sum=False, protos=[("$TXP", ["m"] * 8, 6)])
SPEC["leonardo"] = dict(sum=False, protos=[P("$C", 14, 4), P("$c", 14, 1), P("$D", 14, 3), P("$d", 14, 1), P("$PDGFTL1", 12, 3), P("$PDGFTTL", 12, 2)])
SPEC["ew"] = dict(protos=[("$PGRMZ", ["i:-1000:40000", "c:f|F|m|M", "i:0:3"], 5), P("$PGRMZ", 3, 1)])
SPEC["altair"] = dict(protos=[("$PGRMZ", ["i:-1000:40000", "c:f|F|m", "i:0:3"], 3), P("$PTFRS", 18, 5)])
SPEC["acd"] = dict(protos=[("$PAAVS,ALT", ["f:-500:15000:0", "f:-500:15000:0", "f:90000:105000:0"], 4),
    ("$PAAVS,COM", ["f:100000:140000:0", "f:100000:140000:0", "u:0:20"], 6), ("$PAAVS,XPDR", ["u:0:9999", "u:0:1", "u:0:1", "-", "u:0:1", "u:0:1"], 6),
    ("$PAAVS,COM", ["f:0:4294967295:0", "f:-1000:99999999999:0", "u:0:99"], 2), P("$PAAVS", 4, 1)])
SPEC["xcvario"] = dict(protos=[("!xcv,version,1", [], 2), ("!xcv,version,2", [], 2), ("!xcv,version", ["u:0:5"], 1), ("!xcv,bal-water", ["f:0:2:2"], 1), ("!xcv", ["ch:version|bal-water|xx", "ch:1|2|3|0"], 1),
    ("$PXCV", ["f:-10:10:1", "f:0:5:1", "f:0:40:0", "f:0:2:2", "i:0:1", "f:-30:40:1", "f:950:1050:1", "f:900:1050:1", "f:0:2000:0", "f:-60:60:1", "f:-30:30:1", "f:0:3:2", "f:0:360:1", "f:0:100:1", "f:0:360:1"], 8)])
SPEC["ilec"] = dict(protos=[("$PILC,PDA1", ["f:0:100:1", "f:0:3000:0", "f:-10:10:1", "f:-10:10:1", "f:0:360:1", "f:0:100:1"], 6), P("$PILC,PDA1", 6, 2), ("$PILC", ["ch:PDA1|XX", "m", "m"], 1)])
SPEC["openvario"] = dict(protos=[("$POV", ["ch:E|P|Q|S|R|C|V|T|H|X", "m", "ch:E|P|Q|S|R|C|V|T|H|X", "m", "ch:E|P|Q|S|R|C|V|T|H|X", "m"], 8), ("$POV", ["c:?"] + ["ch:WL|BU|MC|IPO|RPO|X"] * 11, 4)])
SPEC["larus"] = dict(protos=[("$PLARS", ["ch:L|H|X", "ch:MC|BUGS|BAL|QNH|CIR|ZZ", "m"], 5), P("$PLARA", 6, 2), ("$PLARW", ["f:0:360:1", "f:0:100:1", "ch:A|I|X"], 4), P("$PLARW", 6, 1), P("$PLARD", 3, 1), P("$PLARX", 2, 1), P("$PLAR", 2, 1), P("$PLARB", 6, 2), P("$PLARV", 6, 2), ("$HCHDT", ["f:0:360:1", "c:T"], 2)])
SPEC["flytec"] = dict(protos=[P("$BRSF", 9, 4), P("$VMVABD", 12, 2), P("$FLYSEN", 12, 4), ("$VMVABD", ["f:-100:3000:1", "ch:M|M|M|F", "f:-100:3000:1", "ch:M|M|M|F", "-", "-", "-", "-", "f:0:300:1", "ch:KH|KH|KH|MS", "f:-30:60:1", "ch:C|C|C|F"], 4),
    ("$FLYSEN", ["t", "lat", "lon", "u:0:360", "u:0:99999", "i:-100:9999", "ch:A|V", "u:0:12", "f:80000:110000:0", "i:-500:9999", "i:-9999:9999", "u:0:99999", "ch:P|V", "i:-20:80", "i:-20:80", "i:0:100", "i:0:100", "u:0:200000", "u:0:360", "u:0:99999", "u:0:99999", "u:0:99"], 6),
    ("$FLYSEN", ["d", "t", "lat", "lon", "u:0:360", "u:0:99999", "i:-100:9999", "ch:A|V", "u:0:12", "f:80000:110000:0", "i:-500:9999", "i:-9999:9999", "u:0:99999", "ch:P|V", "i:-20:80", "i:-20:80", "i:0:100", "i:0:100", "u:0:200000", "u:0:360", "u:0:99999", "u:0:99999", "u:0:99"], 6)])
SPEC["xctracer"] = dict(protos=[P("$LXWP0", 14, 4), P("$XCTRC", 17, 2), ("$XCTRC", ["i:2014:2026", "i:1:12", "i:1:28", "i:0:23", "i:0:59", "i:0:59", "i:0:99", "f:-90:90:6", "f:-180:180:6", "f:0:3000:1", "f:0:300:1", "f:0:360:1", "f:-10:10:1", "-", "-", "-", "f:900:1050:1", "f:0:100:0"], 8)])
SPEC["vega"] = dict(sum=False, protos=[P("$PDSWC", 4, 2), ("$PDSWC", ["u:0:99", "c:0|1|2|4|40|200000|800000|1000000|2000000|3000000|2800000|2200000|2000041|FFFFFFFF|x7", "c:0|1|80|81|100|7|x", "u:0:100"], 6), P("$PDAAV", 3, 2), ("$PDVSC", ["ch:S|R|X", "ch:ToneDeadbandCruiseLow|ToneDeadbandCirclingLow|ERROR|QNH|Foo", "m"], 5), P("$PDVDV", 4, 3), P("$PDVDS", 4, 3), P("$PDVVT", 4, 3), ("$PDVSD", ["s:30"], 1), ("$PDVSD", ["sh:600"], 3), ("$PDTSM", ["m", "sh:600"], 3), P("$PDTSM", 3, 2)])
SPEC["bluefly"] = dict(sum=False, protos=[("PRS ", ["x:5"], 6), ("BAT ", ["c:1068|1069|2000|FFF|10000|7FFFFFFFFFFFFFFF"], 2), ("BAT ", ["c:E10|E11|E50|E74|E75|E80|F3B|F3C|F3D|FFF|0|abc|1G|1068|2000|0x1F|0xE80|0x|-5|+E50|FFFFFFFFFFFFFFFFFFFFFF|-FFFFFFFFFFFFFFFFFFFFFF| 7FF"], 3), ("BFV ", ["u:0:20"], 2), ("BST ", ["c:a b c|x y z|a|a b c d e"], 2), ("SET ", ["u:0:99", "u:0:999", "u:0:999", "u:0:999", "u:0:9999"], 4)],
    raw=[lambda: b"BFV 3", lambda: b"BST ab cd ef", lambda: b"SET 1 2 3 4", lambda: b"PRS 18A3B", lambda: b"BAT E50\x00zz", lambda: b"BFV 3\x00x", lambda: b"PRS 18A3B\x00"])
SPEC["flarm"] = dict(protos=[("$PFLAC", ["ch:A|R|S", "ch:ERROR|SELFTEST|VERSION|ID|BAUD", "m"], 6), P("$PFLAC", 3, 2), P("$PFLAC", 2, 1)])
SPEC["eos"] = dict(protos=[P("$LXWP0", 14, 5), P("$LXWP2", 7, 3), ("$LXWP3", ["f:-3000:3000:0"], 4), ("$LXWP1", ["c:LX Eos|LX Nav|LXEOS|", "s:8", "c:1.7|1.6.9|2.0|1.10.3|x|1.7.0|0.9|", "s:5"], 3)],
    raw=[lambda: cs("$LXWP1,LX Eos,123,%s,1.0" % R.choice(["1.7", "1.6", "2.1.5", "1.7.1", "abc"]))])

SPEC["condor3"] = SPEC["condor"]
