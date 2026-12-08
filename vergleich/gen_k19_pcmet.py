#!/usr/bin/env python3
# Erzeugt Testeingaben fuer drv_k19_pcmet (PCMet/Images.cpp: Bildseite + Bildname, PCMet/Overlays.cpp: Label, Suchmuster,
# neuester Overlay im Cache, Download-URL und Zeiten). Aufruf: gen_k19_pcmet.py [anzahl] > eingaben.txt.
# Textargumente = Hex ("-" = leer), Zahlen dezimal. Zeilen:
#   img TYP GEBIET WUSER WPASS BODY NETFEHLER DLFEHLER VORHANDENE_DATEIEN
#   ovl STUFE SCHRITT GEBIET JAHR MONAT TAG STUNDE FUSER FPASS DLFEHLER
#   ovc NAME:ART:VERSATZ,...       (ART f = Datei, d = Ordner; mtime = Uhr + VERSATZ Sekunden)
# Erzwungen: Sonderzeichen in URL/Gebiet, Dateinamen ohne oder mit falschem Zeitstempel, doppelte Zeitstempel,
# Schaltjahr, Monats-/Jahreswechsel, kaputte HTML-Seiten, sehr lange URLs, Namen die schon im Cache liegen.
import random, os, sys
random.seed(int(os.environ.get("SEED", "19")))
N = int(sys.argv[1]) if len(sys.argv) > 1 else 2000
ri = random.randint
ch = random.choice

def tx(b):
    if isinstance(b, str):
        b = b.encode('utf-8')
    return bytes(b).hex() if b else "-"

TYPEN = ["rad_lokal/einzelstandorte.htm", "rad/index.htm", "sat/index.htm"]
GEB = ["pro", "de", "eu", "vis_hrv_eu", "ir_108_sdl", "eddl", "umd"]

def wirr(n=8):
    return "".join(ch("abcXYZ019/\\.%&?#= \"'<>_-:;+~") for _ in range(ri(0, n)))

def typ():
    r = ri(0, 9)
    if r < 5: return ch(TYPEN)
    if r < 7: return wirr()
    if r == 7: return "T" * ri(230, 400)           # URL > 255 -> gekuerzt
    if r == 8: return "räd/ü.htm"
    return ""

def geb():
    r = ri(0, 9)
    if r < 5: return ch(GEB)
    if r < 7: return wirr()
    if r == 7: return "G" * ri(230, 400)
    if r == 8: return "aö b"
    return ""

def cred():
    r = ri(0, 7)
    if r < 3: return ""
    if r < 5: return "user" + str(ri(0, 99))
    if r == 5: return "p@ss:w/rd %&ä"
    if r == 6: return "Z" * ri(60, 90)             # > 63 -> gekuerzt
    return wirr(12)

def bildname():
    r = ri(0, 11)
    if r < 4: return "pcmet_%02d%02d%02d_%04d.png" % (ri(0, 99), ri(1, 12), ri(1, 31), ri(0, 2359))
    if r == 4: return "bild.gif"
    if r == 5: return "a b%20c&d?e.png"
    if r == 6: return "äö.png"
    if r == 7: return "x" * ri(240, 300) + ".png"  # Name sehr lang
    if r == 8: return ".versteckt"
    if r == 9: return "a=b;c"
    return "n" + str(ri(0, 5))

def srcpfad(name):
    r = ri(0, 11)
    if r < 6: return "/fw/bilder/" + ch(["sat", "rad", "x"]) + "/" + name
    if r == 6: return "/" + name
    if r == 7: return "/fw/bilder/" + "d/" * ri(60, 150) + name    # lang -> URL gekuerzt
    if r == 8: return "/ende/"                                   # Name leer
    if r == 9: return "/"
    if r == 10: return "/a//" + name
    return "/" + wirr(30) + "/" + name

NEEDLE = '<img name="bild" src="/'

def body(name):
    s = srcpfad(name)
    r = ri(0, 19)
    kopf = ch(["", "<html><body>\n", "x" * ri(1, 400), "\r\n<img name=\"bild2\" src=\"/nein/x.png\">\n"])
    if r == 0: return ""
    if r == 1: return "<html>keine Bilder</html>"
    if r == 2: return kopf + NEEDLE[:-ri(1, 10)]                     # Nadel abgeschnitten
    if r == 3: return kopf + NEEDLE + "fw/bilder/x/" + name          # kein Anfuehrungszeichen
    if r == 4: return kopf + NEEDLE[:-1]                             # Nadel ohne Schraegstrich-Ende
    if r == 5: return kopf + '<img name="bild" src="' + s[1:] + '"'  # Schraegstrich fehlt
    if r == 6: return kopf + '<IMG NAME="BILD" SRC="' + s + '">'     # Gross-/Kleinschreibung
    if r == 7: return kopf + '<img name="bild" src="' + s + '">' + '<img name="bild" src="/zweites/andere.png">'
    if r == 8:
        b = kopf + '<img name="bild" src="' + s + '">'
        i = ri(0, len(b) - 1) if b else 0
        return b[:i] + "\x00" + b[i + 1:]                            # NUL im Text
    if r == 9: return kopf + '<img name="bild" src="' + s + '">\r\n'
    return kopf + '<img name="bild" src="' + s + '">' + ch(["", "\n", "</body></html>", " alt=x>"])

def hexbytes(b):
    return bytes(b).hex() if b else "-"

def gen_img():
    name = bildname()
    b = body(name)
    # Name, der wirklich aus dem Text kommt, notfalls leer
    exist = []
    if ri(0, 2) == 0:
        # sichere, anlegbare Namen: der erwartete Name (falls ASCII ohne Steuerzeichen) und Zufallsnamen
        if len(name) < 200: exist.append(name)
    for _ in range(ri(0, 2)):
        exist.append(ch(["bild.gif", "n1", "n2", "pcmet_010101_0000.png", "a b%20c&d?e.png", "z"]))
    ex = ",".join(tx(e.encode('utf-8')) + ("+d" if ri(0, 5) == 0 else "") for e in exist) if exist else "-"   # +d = Ordner statt Datei
    return "img %s %s %s %s %s %d %d %s" % (tx(typ()), tx(geb()), tx(cred()), tx(cred()), tx(b.encode('utf-8', 'surrogateescape')),
                                          1 if ri(0, 25) == 0 else 0, 1 if ri(0, 12) == 0 else 0, ex)

def datum():
    r = ri(0, 9)
    if r == 0: return (ch([1804, 2000, 2024, 2400, 2028]), 2, 29)
    if r == 1: return (ch([2023, 2024, 2100, 1900, 2499]), 3, 1)
    if r == 2: return (ch([2024, 2025, 1801]), 1, 1)
    if r == 3: return (ch([2024, 2025, 2499]), 12, 31)
    if r == 4: return (ri(1990, 2100), ri(1, 12), ri(28, 31))      # auch ungueltige Tage (z. B. 31. Feb.)
    return (ri(1801, 2499), ri(1, 12), ri(1, 28))

def gen_ovl():
    y, m, d = datum()
    h = ch([0, 1, 2, 3, 5, 6, 11, 12, 20, 21, 22, 23]) if ri(0, 1) else ri(0, 23)
    stufe = ch([3000, 0, 5, 999999, 1000000, 4294967295, ri(0, 20000)]) if ri(0, 2) == 0 else 3000
    schritt = ch([2, 3, 4, 5, 6, 0, 1, 7, 12, 21, 22, 23, 24, 25, 255, 256, 257, 300, 4294967295]) if ri(0, 2) == 0 else ri(2, 6)
    return "ovl %d %d %d %d %d %d %d %s %s %d" % (stufe, schritt, ri(0, 1), y, m, d, h, tx(cred()), tx(cred()), 1 if ri(0, 20) == 0 else 0)

def ovname(area, step, level=3000, hhmm=None):
    hh = hhmm if hhmm is not None else "%04d" % ch([0, 300, 600, 900, 1200, 1500, 1800, 2100])
    return "nb_cosde_ome_%s_lv_%06d_p_%03d_%s.tiff" % (area, level, step, hh)

def gen_ovc():
    n = ri(0, 14)
    versatz = random.sample([x for x in range(-5000, 5000) if abs(x) >= 5], n)
    teile = []
    for i in range(n):
        area = ch(["nord", "sued"]); step = ri(2, 6)
        r = ri(0, 19)
        if r < 9: nm = ovname(area, step)
        elif r == 9: nm = ovname(area, step).upper()                         # Grossschreibung (CASEFOLD)
        elif r == 10: nm = ovname(area, step)[:-5] + ".TIFF"
        elif r == 11: nm = ovname(area, step)[:-5] + ".tif"                  # falsche Endung
        elif r == 12: nm = ovname(area, step, level=ch([0, 500, 3001, 30000]))   # falsche Stufe
        elif r == 13: nm = ovname(area, ch([0, 1, 7, 22, 62]))               # falscher Schritt
        elif r == 14: nm = "." + ovname(area, step)                          # versteckt
        elif r == 15: nm = ovname(area, step, hhmm="")                       # Stern passt auf nichts
        elif r == 16: nm = ovname(area, step, hhmm="12_34_ab")              # Stern passt auf Unterstriche
        elif r == 17: nm = "x" + ovname(area, step)                          # Vorsatz
        elif r == 18: nm = ovname(area, step) + ".bak"                       # Nachsatz
        else: nm = ovname(area, step, hhmm=ch(["", "0000", "9999", "ab"]))   # doppelte Zeitstempel / ohne
        art = "d" if ri(0, 12) == 0 else "f"
        teile.append("%s:%s:%d" % (tx(nm.encode('utf-8')), art, versatz[i]))
    # doppelte Namen vermeiden (Dateisystem kennt jeden Namen nur einmal)
    gesehen = set(); uniq = []
    for t in teile:
        k = t.split(":")[0].lower()
        if k in gesehen: continue
        gesehen.add(k); uniq.append(t)
    return "ovc " + (",".join(uniq) if uniq else "-")

out = []
for i in range(N):
    k = i % 3
    out.append(gen_img() if k == 0 else gen_ovl() if k == 1 else gen_ovc())
print("\n".join(out))
