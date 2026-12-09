#!/usr/bin/env python3
# SPDX-License-Identifier: GPL-2.0-or-later
# Übersetzt aus OpenSoar/XCSoar (Copyright The XCSoar Project)
# Generator für drv_k8_klang (Audio-Synthese: Ton, Vario, Algorithmen, Mischer, Lautstärke).
# Eine Zeile = ein Szenario, Operationen durch Leerzeichen, Argumente durch ':' (alles Hex).
import random, sys, struct
R = random.Random(20261207)
N = int(sys.argv[1]) if len(sys.argv) > 1 else 2000
def hx(n): return "%x" % (n & 0xFFFFFFFFFFFFFFFF)
def hd(x): return struct.pack(">d", x).hex().lstrip("0") or "0"
def smp(v): return "%04x" % (v & 0xFFFF)
def data(n, kind=None):
    k = kind or R.choice(["rand", "ext", "max", "min", "small", "zero"])
    out = []
    for _ in range(n):
        if k == "rand": v = R.randrange(-32768, 32768)
        elif k == "ext": v = R.choice([32767, -32768, 0, 1, -1, 16384, -16384, 32766, -32767])
        elif k == "max": v = 32767
        elif k == "min": v = -32768
        elif k == "small": v = R.randrange(-300, 300)
        else: v = 0
        out.append(smp(v))
    return "".join(out) if out else "-"
SR = [44100, 44100, 22050, 8000, 48000, 1, 3, 100, 1000, 96000, 11025]
FREQ_SAFE = [12, 13, 50, 100, 440, 1000, 5000, 22050, 44100, 44099, 4096, 4097, 16777216, 100000, 0xFFFFFF, 0x7FFFFFFF]
FREQ = [0, 1, 2, 50, 100, 440, 1000, 5000, 22050, 44100, 44099, 4096, 4097, 16777216, 100000, 0xFFFFFF, 0xFFFFFFFF, 0x80000000, 0x7FFFFFFF, 0xFFFFFFFE]
VOLS = [0, 1, 2, 10, 33, 50, 99, 100, 101, 127, 150, 200, 255, 1000, 0x7FFFFFFF, 0xFFFFFFFF, 0x80000000]
VARIOS = [0.0, -0.0, 0.5, -0.5, 0.49, -0.49, 0.51, -0.51, 1.0, -1.0, 0.25, -0.25, 0.05, 0.005, -0.005, 1.5, -1.5, 2.0, -2.0, 4.99, 5.0, 5.01, -5.0, -5.01, 10.0, -10.0, 100.0, 1e9, -1e9, 7.5, -7.5, 0.75, 2.5, -2.5]
def vario():
    r = R.random()
    if r < 0.5: return R.choice(VARIOS)
    if r < 0.8: return round(R.uniform(-12, 12), R.choice([0, 1, 2, 3]))
    if r < 0.9: return R.uniform(-8, 8)
    return R.choice([R.randrange(-20, 20) + 0.5, R.randrange(-20, 20) - 0.5, R.randrange(-20, 20) * 1.0])
def nsamp(): return R.choice([0, 1, 2, 3, 7, 16, 64, 100, 255, 256, 441, 1000, 2000, 4096, R.randrange(1, 4097)])

def tone_scn():
    sr = R.choice(SR); hz = 0
    ops = ["tn:%x" % sr]
    ops.append("tv:%x" % R.choice(VOLS)) if R.random() < 0.8 else None
    for _ in range(R.randrange(1, 7)):
        r = R.random()
        if r < 0.35:
            hz = R.choice(FREQ + [R.randrange(0, 20000)]); ops.append("tt:%x" % hz)
        elif r < 0.7: ops.append("ts:%x" % nsamp())
        elif r < 0.78:
            if (4096 * hz // sr) & 0xFFFFFFFF: ops.append("tz")   # ToZero nur mit increment>0 (sonst Division durch 0 = undefiniert im Original)
        elif r < 0.85: ops.append("tr")
        elif r < 0.93: ops.append("tg:%x" % nsamp())
        else: ops.append("tv:%x" % R.choice(VOLS))
    return ops

def vario_scn():
    ops = ["vn:%x" % R.choice([44100, 44100, 44100, 22050, 8000, 48000, 1000, 1])]
    if R.random() < 0.9: ops.append("vl:%x" % R.choice([100, 50, 33, 0, 1, 150, 99]))
    if R.random() < 0.7:
        mn = R.choice([200, 300, 433, 500, 100, 12, 13, 1000, 8000])
        ops.append("vf:%x:%x:%x" % (mn, R.choice([mn, 500, 700, 1000, mn + 1]), R.choice([2000, 1500, 3000, 4000, 1000])))
    if R.random() < 0.7:
        ops.append("vp:%x:%x" % (R.choice([150, 200, 100, 0, 1, 77, 1000]), R.choice([600, 400, 800, 300, 1000, 5000])))
    if R.random() < 0.5: ops.append("vd:%x" % R.randrange(2))
    if R.random() < 0.5:
        ops.append("vr:%s:%s" % (hd(R.choice([-0.5, -1.0, -0.25, -0.005, -0.015, 0.0, -2.0, -0.3, 0.0001])), hd(R.choice([0.5, 1.0, 0.25, 0.005, 0.015, 0.0, 2.0, 0.3, 1e-4]))))
    for _ in range(R.randrange(2, 12)):
        r = R.random()
        if r < 0.4: ops.append("vv:%s" % hd(vario()))
        elif r < 0.75: ops.append("vy:%x" % nsamp())
        elif r < 0.82: ops.append("vs")
        elif r < 0.9: ops.append("vg:%x" % nsamp())
        elif r < 0.94: ops.append("vd:%x" % R.randrange(2))
        else: ops.append("vl:%x" % R.choice([100, 0, 50, 150]))
    return ops

def phase_scn():
    # Phasenakku nahe am Umlauf, hohe Frequenz, große Schritte
    ops = ["tn:%x" % R.choice([1, 44100, 3, 100000, 0x7FFFFFFF, 0xFFFFFFFF, 2]), "tv:%x" % R.choice(VOLS)]
    for _ in range(R.randrange(2, 6)):
        ops.append("tt:%x" % R.choice(FREQ))
        ops.append("ts:%x" % R.choice([1, 2, 4, 5, 100, 4096]))
    return ops

def vario_extreme():
    ops = ["vn:%x" % R.choice([44100, 1, 3, 0xFFFFFFFF, 0x7FFFFFFF, 100000])]
    if R.random() < 0.7: ops.append("vf:%x:%x:%x" % (R.choice(FREQ_SAFE), R.choice(FREQ_SAFE), R.choice(FREQ_SAFE)))
    if R.random() < 0.7: ops.append("vp:%x:%x" % (R.choice(FREQ[:12]), R.choice(FREQ[:12])))
    for _ in range(R.randrange(2, 8)):
        ops.append(R.choice(["vv:%s" % hd(vario()), "vy:%x" % R.choice([1, 2, 100, 1000, 4096]), "vs"]))
    return ops

def alg_scn():
    ops = []
    for _ in range(R.randrange(1, 6)):
        r = R.random(); n = R.choice([0, 1, 2, 3, 4, 5, 7, 8, 9, 15, 16, 17, 31, 64, 129])
        if r < 0.15: ops.append("ac:%x" % (0xFFFFFFFF & R.choice([0, 1, -1, 32767, 32768, -32768, -32769, 65535, 100000, -100000, 0x7FFFFFFF, 0x80000000, 0xFFFF8000, 0x7FFF, 0xFFFF0000])))
        elif r < 0.45: ops.append("%s:%x:%s:%s" % (R.choice(["am", "abm"]), R.choice(VOLS[:14]), data(n), data(n)))
        elif r < 0.75: ops.append("%s:%x:%s" % (R.choice(["al", "abl"]), R.choice(VOLS[:14]), data(n)))
        else: ops.append("au:%x:%s" % (R.choice([1, 2, 3, 4, 6, 8]), data(R.randrange(0, 20))))
    return ops

def src_decl(i, ops, kinds):
    r = R.random()
    if r < 0.5:
        ops.append("sk:%x:%x:%x:%s" % (i, R.randrange(2), R.choice([44100, 44100, 22050, 8000]), data(R.choice([0, 1, 5, 50, 300, 1000]))))
        kinds[i] = "k"
    elif r < 0.8:
        ops.append("st:%x:%x:%x:%x" % (i, 44100, R.choice([440, 1000, 220, 0]), R.choice([100, 50, 10, 0])))
        kinds[i] = "t"
    else:
        ops.append("sb:%x" % i); kinds[i] = "b"
        for _ in range(R.randrange(0, 3)): ops.append("bd:%x:%s" % (i, data(R.choice([0, 1, 7, 100, 700]))))

def mixer_scn():
    ops = ["mn:%x" % R.choice([44100, 44100, 48000, 8000])]
    kinds = {}
    for i in range(4): src_decl(i, ops, kinds)
    for _ in range(R.randrange(3, 14)):
        r = R.random(); i = R.randrange(4)
        if r < 0.25: ops.append("ma:%x" % i)
        elif r < 0.35: ops.append("mr:%x" % i)
        elif r < 0.45: ops.append("mv:%x" % R.choice(VOLS))
        elif r < 0.85: ops.append("mg:%x" % R.choice([0, 1, 3, 10, 50, 200, 600, 1500, 4096, R.randrange(1, 4097)]))
        elif r < 0.9 and kinds[i] == "b": ops.append("bd:%x:%s" % (i, data(R.choice([1, 10, 500]))))
        elif r < 0.93 and kinds[i] == "b": ops.append("bc:%x" % i)
        else: ops.append("gd:%x:%x" % (i, R.choice([0, 1, 5, 100, 2000])))
    return ops

def sat_scn():
    # Mischer mit extremen Quellen: Sättigung/Umbruch bei 2 Quellen
    ops = ["mn:44100"]
    ops.append("sk:0:0:ac44:%s" % data(R.choice([8, 100, 300]), R.choice(["ext", "max", "min", "rand"])))
    ops.append("sk:1:%x:ac44:%s" % (R.randrange(2), data(R.choice([8, 100, 300]), R.choice(["ext", "max", "min", "rand"]))))
    ops.append("mv:%x" % R.choice([100, 100, 150, 200, 50, 0, 101, 255, 1000, 0x7FFFFFFF]))
    ops.append("ma:0"); ops.append("ma:1")
    for _ in range(R.randrange(1, 5)):
        ops.append(R.choice(["mg:%x" % R.choice([1, 7, 64, 400]), "mv:%x" % R.choice(VOLS)]))
    return ops

def pcmmixer_scn():
    ops = ["xn:%x" % R.choice([44100, 48000])]
    kinds = {}
    for i in range(4): src_decl(i, ops, kinds)
    for _ in range(R.randrange(3, 12)):
        r = R.random(); i = R.randrange(4)
        if r < 0.2: ops.append("xs:%x" % i)
        elif r < 0.3: ops.append("xt:%x" % i)
        elif r < 0.4: ops.append("xp:%x" % R.randrange(2))
        elif r < 0.55: ops.append("xv:%x" % R.choice(VOLS))
        elif r < 0.75: ops.append("xl:%x" % R.choice(VOLS + [R.randrange(0, 200)]))
        elif r < 0.8: ops.append("xm")
        else: ops.append("xg:%x" % R.choice([1, 10, 200, 1500]))
    return ops

def vol_scn():
    ops = ["xn:44100", "xm"]
    for v in R.sample(VOLS + list(range(0, 160, 7)), R.randrange(2, 8)):
        ops.append("xl:%x" % v)
        if R.random() < 0.3: ops.append("xm")
    return ops

def settings_scn(): return ["se"]
GENS = [(tone_scn, 14), (vario_scn, 20), (phase_scn, 8), (vario_extreme, 8), (alg_scn, 12), (mixer_scn, 14), (sat_scn, 8), (pcmmixer_scn, 8), (vol_scn, 6)]
tot = sum(w for _, w in GENS)
fixed = [
    ["se"], ["xn:44100", "xm", "xl:0", "xl:64", "xl:65", "xl:100", "xl:96", "xl:97", "xl:c8", "xl:ffffffff"],
    ["vn:44100", "vv:%s" % hd(-0.5), "vy:64", "vv:%s" % hd(0.5), "vy:64", "vv:%s" % hd(0.0), "vy:64"],
    ["vn:44100", "vr:%s:%s" % (hd(-1.0), hd(1.0)), "vv:%s" % hd(1.0), "vv:%s" % hd(-1.0), "vv:%s" % hd(1.01), "vv:%s" % hd(-1.01), "vv:%s" % hd(0.999), "vy:ff"],
    ["tn:44100", "tv:64", "tt:ffffffff", "ts:10", "tt:7fffffff", "ts:10", "tt:ac44", "ts:1000"],
    ["tn:ac44", "tv:64", "tt:c", "ts:1000", "tz", "tr", "ts:5"],
    ["ac:7fff", "ac:8000", "ac:ffff8000", "ac:ffff7fff", "ac:0", "ac:ffffffff"],
    ["am:64:7fff7fff:7fff7fff", "am:64:80008000:80008000", "am:c8:7fff80007fff:7fff80007fff", "abm:64:ff7fff7f:ff7fff7f"],
    ["al:32:7fff80000001ffff", "abl:32:ff7f0080", "al:ffffffff:7fff8000", "al:0:7fff", "al:64:7fff"],
]
lines = [" ".join(f) for f in fixed]
while len(lines) < N:
    r = R.random() * tot; acc = 0
    for g, w in GENS:
        acc += w
        if r < acc: break
    lines.append(" ".join(g()))
print("\n".join(lines[:N]))
