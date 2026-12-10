# Grenzfaelle fuer EstimateThermalBase (ThermalBase.cpp / thermal_base.rs) mit der Testkarte aus drv_k1_flug.cpp.
# Gesucht werden Eingaben, bei denen die Gelaendehoehe an einem Schritt der Abstiegsschleife GENAU der Schleifenhoehe
# oder der Flughoehe entspricht (dh2 == 0 bzw. t == 0), damit "<=" gegen "<" in beiden Abfragen sichtbar wird.
# Die Suche rechnet mit einer Kugel (Ortsfehler < 0,3 %); jeder Treffer wird auf Zellenrand-Abstand geprueft.
import math
from k1_gen_common import h
M = (1 << 64) - 1
def smix(z):
    z = (z + 0x9E3779B97F4A7C15) & M; z = ((z ^ (z >> 30)) * 0xBF58476D1CE4E5B9) & M
    z = ((z ^ (z >> 27)) * 0x94D049BB133111EB) & M; return z ^ (z >> 31)
def elev(seed, lat, lon):
    ix = math.floor(math.radians(lon) * 400); iy = math.floor(math.radians(lat) * 400)
    hh = smix(seed ^ ((ix * 0x9E3779B1) & M) ^ ((iy << 32) & M) ^ ((iy * 0x85EBCA6B) & M))
    r = hh % 100
    if r < 15: return 0           # ungueltig/Wasser -> get_value_or_0
    return (hh >> 20) % 3500
def moved(lat, lon, brg, dist):
    R = 6371000.0; d = dist / R; la = math.radians(lat); lo = math.radians(lon); b = math.radians(brg)
    la2 = math.asin(math.sin(la) * math.cos(d) + math.cos(la) * math.sin(d) * math.cos(b))
    lo2 = lo + math.atan2(math.sin(b) * math.sin(d) * math.cos(la), math.cos(d) - math.sin(la) * math.sin(la2))
    return math.degrees(la2), math.degrees(lo2)
def walk(seed, lat, lon, A, avg, brg, wn, scale=1.0):
    """Wie die Rust-Schleife; liefert (k, hk, e, t0) am Abbruchschritt oder None."""
    dh = A / 10.0; hh = A; k = 0
    while hh >= 0.0:
        t0 = (A - hh) / avg
        la, lo = moved(lat, lon, brg, wn * t0 * scale) if wn * t0 > 0 else (lat, lon)
        e = float(elev(seed, la, lo)); dh2 = hh - e
        if dh2 <= 0.0: return (k, hh, e, t0)
        hh -= dh; k += 1
    return None
def faelle(r, kind, n):
    """kind 't0': Hoehe == Flughoehe (t == 0 nach der Interpolation, Schritt k >= 1); kind 'dh0': Schleifenhoehe == Gelaende (dh2 == 0, A Vielfaches von 10)."""
    out = []
    while len(out) < n:
        seed = r.randrange(1 << 32); lat = r.uniform(-60, 70); lon = r.uniform(-170, 170)
        avg = r.choice([0.5, 1.0, 2.0]); brg = r.uniform(0, 360); wn = r.choice([8.0, 15.0, 25.0, 40.0])
        cands = range(100, 3500, 1) if kind == "t0" else range(100, 3500, 10)
        for A in cands:
            A = float(A)
            w = walk(seed, lat, lon, A, avg, brg, wn)
            if not w: continue
            k, hk, e, t0 = w
            ok = (kind == "t0" and k >= 1 and e == A) or (kind == "dh0" and k >= 1 and e == hk)
            if not ok: continue
            if any(walk(seed, lat, lon, A, avg, brg, wn, sc) != w and (walk(seed, lat, lon, A, avg, brg, wn, sc) or (0,))[0] != k for sc in (0.99, 1.01)): continue
            out.append("%d 1 %s %s %s %s %s %s" % (seed, h(lat), h(lon), h(A), h(avg), h(brg), h(wn)))
            if len(out) >= n: break
    return out
