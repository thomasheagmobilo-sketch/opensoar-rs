# Gemeinsame Hilfen der k2d-Generatoren (Eingabezeilen: "<cmd> <pfadhex> <dateihex> <index> <db>").
import random, os, sys
random.seed(int(os.environ.get("SEED", "21")))
ri = random.randint; ch = random.choice; rr = random.random
def tx(b):
    if isinstance(b, str): b = b.encode("latin-1")
    return bytes(b).hex() if b else "-"
def get(ext, data, index=0, db="-", name=b"t"):
    return "get %s %s %d %s" % (tx(name + ext.encode()), tx(data), index, db)
def lst(ext, data, name=b"t"):
    return "list %s %s" % (tx(name + ext.encode()), tx(data))
def wps(data):
    return "wps %s %s" % (tx(b"w.cup"), tx(data))
def dh(d):
    import struct
    return struct.pack(">d", d).hex()
def mkdb(entries):
    # entries: (name_bytes, lon_deg, lat_deg); Rust/C++ rechnen Native = Radiant
    import math
    if entries is None: return "-"
    if not entries: return "="
    return ";".join("%s,%s,%s" % (tx(n), dh(math.radians(lo)), dh(math.radians(la))) for n, lo, la in entries)
def casefold_ext(ext):
    return "".join(c.upper() if ri(0, 1) else c.lower() for c in ext)
def eol():
    return ch([b"\n", b"\r\n"])
def run(lines_fn, n):
    out = []
    while len(out) < n:
        out.extend(lines_fn())
    for l in out[:n]:
        print(l)
