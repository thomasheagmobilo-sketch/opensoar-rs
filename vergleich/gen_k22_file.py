#!/usr/bin/env python3
# Erzeugt Testeingaben fuer drv_k22_file (io/FileCache.cpp, io/FileTransaction.cpp, io/FileMapping.cpp). Aufruf: gen_k22_file.py [anzahl]
# Zeilenprotokoll siehe vergleich/drv_k22_file.cpp. Jeder Fall hat eigene Namen (c<Nr>_...) und endet mit "ls c<Nr>_" (Verzeichnisstand).
# Erzwungen:
#  FileCache: Quelle fehlt / Verzeichnis / Groesse 0; Zeiten fern von "jetzt" (2001..2020 oder 2100..2200), damit IsFuture
#   unabhaengig von der Uhr ist; Quelle neuer als Cache (Cache auf 1970..2000 gesetzt) -> Cache geloescht; Quelle in der Zukunft
#   trotz neuer als Cache -> Kopf wird verglichen; mtime-Wechsel, Groessenwechsel; abgeschnittener Kopf (0..23 Byte);
#   falsche Magic, mtime +-1 Mikrosekunde, Groesse +-1; Nutzdaten leer/lang; Cache-Ordner fehlt / verschachtelt ohne Elternordner /
#   nicht schreibbar (chmod 555); Flush; Save ohne Commit (Abbruch); Save zweimal.
#  FileTransaction: Ziel in fehlendem Ordner, Ziel schon vorhanden, vorhandene .tmp (Datei/Verzeichnis), Commit ohne Schreiben,
#   Abandon (tmp bleibt), Zerstoerung ohne Commit (tmp weg), SetPath, zwei Transaktionen auf demselben Ziel.
#  FileMapping: fehlt, leer, 1 Byte, 4096, Verzeichnis, chmod 000, 1 GiB genau und 1 GiB + 1 (sparse; nur im ersten Fall).
import random, os, sys, struct
random.seed(int(os.environ.get("SEED", "22")))
N = int(sys.argv[1]) if len(sys.argv) > 1 else 2000
ri = random.randint
ch = random.choice
MAGIC = 0xab352f8b

def hx(b):
    if isinstance(b, str):
        b = b.encode('latin-1')
    return bytes(b).hex() if b else "-"

def payload():
    r = ri(0, 4)
    if r == 0: return b""
    if r == 1: return bytes(ri(0, 255) for _ in range(ri(1, 40)))
    if r == 2: return b"x" * ri(1000, 9000)
    return bytes(ri(0, 255) for _ in range(ri(1, 200)))

def past(): return ri(978307200, 1600000000)          # 2001..2020
def future(): return ri(4102444800, 7258118400)       # 2100..2200
def old(): return ri(0, 946684800)                    # 1970..2000

def header(mt, size, magic=MAGIC):
    return struct.pack("<I", magic) + struct.pack("<q", mt * 1000000) + struct.pack("<Q", size)

def orig_content():
    r = ri(0, 5)
    if r == 0: return b""
    return bytes(ri(0, 255) for _ in range(ri(1, 60)))

def case_cache(k, out):
    p = "c%d_" % k
    o, cdir, nm = p + "orig", p + "cache", "n" + str(ri(0, 3))
    nested = ri(0, 9) == 0
    if nested: cdir = p + "fehlt/cache"
    st = {"mt": ch([past, future])(), "size": 0, "exists": True}
    cont = orig_content(); st["size"] = len(cont)
    kind = ri(0, 19)
    if kind == 0: st["exists"] = False
    elif kind == 1:
        st["exists"] = False; out.append("mkd " + o)
    else:
        out.append("mk %s %s" % (o, hx(cont))); out.append("mt %s %d" % (o, st["mt"]))
    out.append("fc_new " + cdir)
    cpath = cdir + "/" + nm
    if ri(0, 5) == 0: out.append("mkd " + cdir)
    for _ in range(ri(2, 9)):
        op = ri(0, 30)
        if op <= 3:
            out.append("fc_save %s %s %s %s" % (nm, o, hx(payload()), ch("cccx")))
        elif op <= 6:
            out.append("fc_load %s %s" % (nm, o))
        elif op == 7:
            out.append("fc_flush " + nm)
        elif op == 8 and st["exists"]:       # mtime der Quelle wechseln
            st["mt"] = ch([past, future])(); out.append("mt %s %d" % (o, st["mt"]))
        elif op == 9 and st["exists"]:       # Groesse wechseln
            cont = orig_content() + b"z"; st["size"] = len(cont)
            out.append("mk %s %s" % (o, hx(cont))); out.append("mt %s %d" % (o, st["mt"]))
        elif op == 10:                        # Cache-Datei auf anderen Zeitstempel (Quelle neuer / Cache neuer)
            out.append("mt %s %d" % (cpath, ch([old, past, future])()))
        elif op == 11 and st["exists"]:      # Cache von Hand mit (fast) richtigem Kopf
            mt, sz = st["mt"], st["size"]
            v = ri(0, 8)
            if v == 0: h = header(mt, sz)
            elif v == 1: h = header(mt, sz, MAGIC ^ (1 << ri(0, 31)))
            elif v == 2: h = struct.pack("<I", MAGIC) + struct.pack("<q", mt * 1000000 + ch([-1, 1])) + struct.pack("<Q", sz)
            elif v == 3: h = header(mt, sz + ch([-1, 1]) if sz else 1)
            elif v == 4: h = header(mt, sz)[:ri(0, 19)]
            elif v == 5: h = header(mt + ch([-1, 1]), sz)
            elif v == 6: h = header(mt, sz) + payload()
            elif v == 7: h = header(mt, sz)[:4] + b"\x00" * ri(0, 16)
            else: h = bytes(ri(0, 255) for _ in range(ri(0, 30)))
            out.append("mkd " + cdir)
            out.append("mk %s %s" % (cpath, hx(h)))
            if ri(0, 1): out.append("mt %s %d" % (cpath, ch([past, old, future])()))
        elif op == 12:                        # Quelle weg / Verzeichnis
            out.append("rm " + o)
            if ri(0, 1): out.append("mkd " + o)
            st["exists"] = False
        elif op == 13 and not nested:         # Cache-Ordner nicht schreibbar
            out.append("chm " + cdir + " 555"); out.append("fc_save %s %s %s c" % (nm, o, hx(payload()))); out.append("chm " + cdir + " 755")
        elif op == 14:                        # Cache-Pfad ist ein Verzeichnis (nur Laden)
            out.append("rm " + cpath); out.append("mkd " + cpath); out.append("fc_load %s %s" % (nm, o)); out.append("rmd " + cpath)
        elif op == 15:
            out.append("cat " + cpath); out.append("md " + cpath)
        elif op == 16:                        # offener Schreibstrom: tmp sichtbar, Ziel erscheint von Hand, dann Abbruch oder Uebernahme
            out.append("fc_save %s %s %s k" % (nm, o, hx(payload()))); out.append("ls " + p)
            if ri(0, 1): out.append("mk %s %s" % (cpath, hx(payload())))
            if ri(0, 1): out.append("fo_write " + hx(payload()))
            out.append("ls " + p)
            out.append(ch(["fo_commit", "fo_end", "fo_end"])); out.append("ls " + p); out.append("md " + cpath); out.append("cat " + cpath)
        elif op == 17:                        # alte .tmp-Datei / Verzeichnis als .tmp liegt schon da
            dirfall = ri(0, 1) == 0
            if not dirfall: out.append("mk %s.tmp %s" % (cpath, hx(payload())))
            else:
                out += ["rmd " + o, "rm " + o, "mk %s %s" % (o, hx(payload())), "mt %s %d" % (o, past()), "mkd " + cdir, "mk %s %s" % (cpath, hx(b"L" * ri(300, 600))), "mkd %s.tmp" % cpath]
            out.append("fc_save %s %s %s %s" % (nm, o, hx(payload()), "k" if dirfall else ch("ckk")))
            out.append("ls " + p); out.append("cat " + cpath); out.append("fo_end"); out.append("ls " + p); out.append("cat " + cpath)
        elif op == 18:                        # Ziel ist ein Verzeichnis: Umbenennen scheitert, tmp wird (nicht) geloescht
            out.append("rm " + cpath); out.append("mkd " + cdir); out.append("mkd " + cpath)
            out.append("fc_save %s %s %s c" % (nm, o, hx(payload()))); out.append("ls " + p)
            out.append("rmd " + cpath); out.append("rm %s.tmp" % cpath)
        elif op == 19 and st["exists"]:       # gleiche mtime an Quelle und Cache: Cache bleibt gueltig
            t = ch([past, old])()
            out.append("mt %s %d" % (o, t)); out.append("fc_save %s %s %s c" % (nm, o, hx(payload())))
            out.append("mt %s %d" % (cpath, t)); out.append("fc_load %s %s" % (nm, o)); st["mt"] = t
            out.append("mt %s %d" % (cpath, t + ch([-1, 1]))); out.append("fc_load %s %s" % (nm, o))
        elif op == 22 and st["exists"]:       # Quelle aendert nur die mtime (gleiche Groesse): Cache ungueltig
            t = ch([past, old])()
            out.append("mt %s %d" % (o, t)); out.append("fc_save %s %s %s c" % (nm, o, hx(payload())))
            out.append("mt %s %d" % (o, t - ch([1, 5, 3600]))); out.append("fc_load %s %s" % (nm, o)); st["mt"] = t - 1
        elif op == 23 and st["exists"]:       # zu kurzer Cache (0..3 Byte = ohne vollstaendige Magic; 4..19 = ohne vollstaendigen Kopf)
            out.append("mkd " + cdir); out.append("mk %s %s" % (cpath, hx(bytes(ri(0, 255) for _ in range(ri(0, 19))) or b"")))
            out.append("fc_load %s %s" % (nm, o)); out.append("ls " + p)
        elif op == 24 and st["exists"]:       # Cache liegt da, ist aber nicht lesbar (open scheitert nach erfolgreichem stat)
            out.append("fc_save %s %s %s c" % (nm, o, hx(payload()))); out.append("chm %s 0" % cpath)
            out.append("fc_load %s %s" % (nm, o)); out.append("chm %s 644" % cpath); out.append("ls " + p)
        elif op == 20:                        # Schreibfehler (Dateigroessengrenze): Fehlertext + aufgeraeumter tmp
            out.append("fc_save %s %s %s %s%d" % (nm, o, hx(b"y" * ri(1, 300)), ch("cck"), ch([0, 0, 4, 4, 10, ri(1, 120)])))
            out.append("ls " + p); out.append("fo_end"); out.append("ls " + p)
        elif op == 21 and st["exists"]:       # Magic von Hand falsch, Kopf sonst richtig, Cache neuer als Quelle
            mt, sz = st["mt"], st["size"]
            out.append("mkd " + cdir); out.append("mk %s %s" % (cpath, hx(header(mt, sz, MAGIC ^ (1 << ri(0, 31))))))
            out.append("mt %s %d" % (cpath, 4102444800 if mt >= 4102444800 else 1999999999)); out.append("fc_load %s %s" % (nm, o)); out.append("ls " + p)
        else:
            out.append("fc_load %s %s" % (nm, o))
        out.append("ls " + p)
    out.append("chm %s 755" % cdir)

def case_txn(k, out):
    p = "c%d_" % k
    f = ch([p + "ziel", p + "ziel", p + "fehlt/ziel", p + "ziel"])
    g = p + "ziel2"
    if ri(0, 3) == 0: out.append("mk %s %s" % (p + "ziel", hx(payload())))
    if ri(0, 5) == 0: out.append("mk %s %s" % (p + "ziel.tmp", hx(payload())))
    if ri(0, 8) == 0: out.append("mkd " + p + "ziel.tmp")
    if ri(0, 9) == 0: out.append("mkd " + p + "ziel")
    slots = [0]
    out.append("ft_new 0 " + f)
    if ri(0, 6) == 0:
        out.append("ft_new 1 " + f); slots.append(1)
    for _ in range(ri(0, 4)):
        op = ri(0, 4)
        if op <= 1: out.append("ft_write %d %s" % (ch(slots), hx(payload())))
        elif op == 2: out.append("ft_tmp %d" % ch(slots))
        elif op == 3: out.append("ft_set %d %s" % (ch(slots), ch([g, p + "fehlt/x", p + "ziel"])))
        else: out.append("ls " + p)
    gesetzt = ri(0, 2) == 0
    if gesetzt:                           # anderer Zielpfad per SetPath, schreiben und uebernehmen
        out.append("ft_set 0 " + g); out.append("ft_write 0 %s" % hx(payload())); out.append("ft_commit 0"); out.append("ls " + p)
    s = ch(slots)
    out.append("ls " + p)
    end = 3 if gesetzt else ri(0, 5)
    if end <= 1: out.append("ft_commit %d" % s)
    elif end == 2: out.append("ft_abandon %d" % s)
    elif end == 3: pass
    elif end == 4:
        out.append("ft_write %d %s" % (s, hx(payload()))); out.append("ft_commit %d" % s)
    else:
        out.append("ft_write %d %s" % (s, hx(payload()))); out.append("ft_abandon %d" % s)
    out.append("ls " + p)
    for x in slots: out.append("ft_end %d" % x)
    out.append("ls " + p)
    out.append("cat " + f)
    out.append("cat " + p + "ziel2")

def map_variante(p, f, r, out):
    if r == 0: pass
    elif r == 1: out.append("mk %s -" % f)
    elif r == 2: out.append("mk %s %s" % (f, hx(b"A")))
    elif r == 3: out.append("mk %s %s" % (f, hx(bytes(ri(0, 255) for _ in range(4096)))))
    elif r == 4: out.append("mkd " + f)
    elif r == 5:
        out.append("mk %s %s" % (f, hx(payload() or b"q"))); out.append("chm %s 0" % f)
    elif r == 6: out.append("mk %s %s" % (f, hx(bytes(ri(0, 255) for _ in range(ri(1, 33))))))
    else: out.append("mk %s %s" % (f, hx(bytes(ri(0, 255) for _ in range(ri(33, 5000))))))
    out.append("fm " + f)
    out.append("chm %s 644" % f)
    out.append("rm " + f); out.append("rmd " + f)

def case_map(k, out, first):
    p = "c%d_" % k
    f = p + "datei"
    if first:
        out.append("sparse %s 1073741824" % f); out.append("fm " + f)
        out.append("sparse %s 1073741825" % f); out.append("fm " + f)
        out.append("sparse %s 1073741823" % f); out.append("fm " + f)
        out.append("rm " + f)
        for r in range(8): map_variante(p, f, r, out)       # jede Art einmal sicher (leer, 1 Byte, Verzeichnis, ohne Leserecht ...)
    map_variante(p, f, ri(0, 9), out)
    out.append("ls " + p)

out = []
# fester Fall: .tmp ist ein Verzeichnis -> Rueckfall auf O_TRUNC am Ziel (alte, laengere Datei muss gekuerzt werden)
out += ["mk cf_orig 00112233", "mt cf_orig 1067943888", "mkd cf_cache", "mk cf_cache/n0 " + hx(b"L" * 400), "mkd cf_cache/n0.tmp",
        "fc_new cf_cache", "fc_save n0 cf_orig " + hx(b"abc") + " k", "ls cf_", "cat cf_cache/n0", "fo_end", "ls cf_", "cat cf_cache/n0",
        # Ordner nicht schreibbar: .tmp kann nicht angelegt, alte Datei nicht geloescht werden -> Rueckfall oeffnet sie mit O_TRUNC
        "mkd cg_cache", "mk cg_cache/n0 " + hx(b"M" * 400), "mk cg_orig 00112233", "mt cg_orig 1067943888", "fc_new cg_cache", "chm cg_cache 555",
        "fc_save n0 cg_orig " + hx(b"abc") + " k", "ls cg_", "cat cg_cache/n0", "fo_end", "chm cg_cache 755", "ls cg_", "cat cg_cache/n0"]
k = 0
while len(out) < N:
    r = ri(0, 9)
    if r < 6: case_cache(k, out)
    elif r < 8: case_txn(k, out)
    else: case_map(k, out, not any(l.startswith("sparse") for l in out))
    k += 1
if k == 0 or not any(l.startswith("sparse") for l in out):
    pass
print("\n".join(out[:N]))
