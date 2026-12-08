#!/usr/bin/env python3
# Erzeugt Testeingaben fuer drv_k19_noaa (NOAADownloader: Antwortparser METAR/TAF, URL-Bau, ParseDateTime/-Decoded).
# Aufruf: gen_k19_noaa.py [anzahl] > eingaben.txt. Textargumente = Hex der Bytes ("-" = leer), Zahlen dezimal.
# Zeilen: "metar JETZT CODE BODY [netzfehler]", "taf ...", "pdt BODY", "pdd BODY". Die Uhr JETZT ist fest (Unix-Sekunden).
# Erzwungen: kaputte Texte, ungueltige ICAO-Codes, fehlende/kaputte Zeitstempelzeile, abgeschnittene Antworten,
# \r\n gegen \n, leere Antwort, sehr lange Zeilen, Schaltjahr, Monats-/Jahreswechsel, Sonderzeichen in URL/Code.
import random, os, sys, calendar, datetime
random.seed(int(os.environ.get("SEED", "19")))
N = int(sys.argv[1]) if len(sys.argv) > 1 else 2000
ri = random.randint
ch = random.choice

def tx(b):
    if isinstance(b, str):
        b = b.encode('latin-1')
    return bytes(b).hex() if b else "-"

# feste Uhren: Schaltjahr-Rand, Monatswechsel, Jahreswechsel
UHREN = [
    calendar.timegm((2024, 2, 29, 12, 0, 0)), calendar.timegm((2024, 3, 1, 0, 30, 0)), calendar.timegm((2023, 3, 1, 0, 10, 0)),
    calendar.timegm((2025, 1, 1, 0, 5, 0)), calendar.timegm((2024, 12, 31, 23, 59, 0)), calendar.timegm((2028, 2, 29, 23, 0, 0)),
    calendar.timegm((2026, 12, 8, 10, 0, 0)), calendar.timegm((2100, 3, 1, 1, 0, 0)), calendar.timegm((2000, 2, 29, 6, 0, 0)),
    calendar.timegm((2026, 5, 31, 23, 50, 0)), calendar.timegm((2026, 6, 1, 0, 20, 0)),
]

def jetzt():
    if ri(0, 3) == 0:
        return ri(1577836800, 1893456000)
    return ch(UHREN) + ri(-3, 3) * ri(0, 90)

def vor(now, sekunden):
    return datetime.datetime.fromtimestamp(now - sekunden, datetime.timezone.utc)

def icao():
    r = ri(0, 9)
    if r < 5: return ch(["EDDL", "EDDH", "KTTN", "LSZH", "LOWI", "EGLL", "KJFK", "LFPG", "EDDM", "ESSA"])
    if r == 5: return "".join(ch("ABCDEFGHIJKLMNOPQRSTUVWXYZ0123456789") for _ in range(4))
    if r == 6: return "".join(ch("abcdefghijklmnopqrstuvwxyz") for _ in range(ri(0, 6)))
    if r == 7: return "".join(ch("ABCDEFGHIJKLMNOPQRSTUVWXYZ") for _ in range(ri(5, 30)))
    if r == 8: return "".join(ch("/\\.%&?# \"'<>äü-_:;\x00") for _ in range(ri(1, 6)))
    return "".join(ch("ABCD") for _ in range(ri(200, 400)))   # sehr lang -> URL auf 255 gekuerzt

def alter_s():
    r = ri(0, 9)
    if r < 3: return ri(0, 3600)
    if r < 5: return ri(3600, 23 * 3600 + 3000)
    if r == 5: return 24 * 3600 + ri(-2, 2)
    if r == 6: return 48 * 3600 + ri(-2, 2)
    if r == 7: return ri(24 * 3600, 60 * 3600)
    if r == 8: return ri(-7200, 0)        # Zeitstempel in der Zukunft
    return ri(0, 100 * 3600)

def eol():
    return ch(["\n", "\n", "\n", "\r\n"])

def ob_text():
    return ch(["EDDL 201950Z 22009KT 9999 FEW035 BKN038 16/11 Q1023 NOSIG", "KJFK 011651Z 18012G20KT 10SM FEW250 24/14 A3012",
               "LSZH 121120Z VRB02KT CAVOK 04/M02 Q1031", "", "   ", "X" * ri(1, 1500), "ob: nochmal", "über \x7f \x01 ctrl", "EDDL 2019\rKTTN 1020Z", "AB\rCD\r\nEF"])

def metar_body(now):
    a = alter_s()
    d = vor(now, a)
    e = eol()
    r = ri(0, 19)
    erste = ch(["Duesseldorf, Germany (EDDL) 51-18N 006-46E 41M", "Station", "", "Zeile mit / Schraegstrich", "A" * ri(1, 1300)])
    if r == 0: return ""
    if r == 1: return erste                         # kein Zeilenende
    if r == 2: return erste + e                      # nur eine Zeile
    if r == 3: return erste + e + "Sep 20, 2011 - 03:50 PM EDT" + e + "Wind: x" + e   # kein Schraegstrich
    # Zeitstempelzeile
    stil = ri(0, 15)
    ymd = "%04d.%02d.%02d" % (d.year, d.month, d.day)
    hm = "%02d%02d" % (d.hour, d.minute)
    if stil == 0: zs = "Sep 20, 2011 - 03:50 PM EDT / " + ymd + " " + hm + " UTC"
    elif stil == 1: zs = "x / " + ymd + " " + hm
    elif stil == 2: zs = "x / " + ymd.replace(".", "/") + " " + hm            # falsche Trenner
    elif stil == 3: zs = "x / " + "%d.%d.%d %d" % (d.year, d.month, d.day, int(hm))
    elif stil == 4: zs = "x / " + ymd + hm                                    # Leerzeichen fehlt
    elif stil == 5: zs = "x / "                                               # nach dem Schraegstrich nichts
    elif stil == 6: zs = "x / abc"
    elif stil == 7: zs = "x / %04d.%02d.%02d %s" % (ri(0, 3000), ri(0, 20), ri(0, 40), "%04d" % ri(0, 3500))
    elif stil == 8: zs = "x / " + ymd + " " + hm + "0" * ri(1, 30)
    elif stil == 9: zs = "x / " + ymd + "  " + hm                             # zwei Leerzeichen
    elif stil == 10: zs = "x / -" + ymd + " " + hm
    elif stil == 11: zs = "x / " + "9" * ri(18, 30) + ".01.01 0000"            # Ueberlauf
    elif stil == 12: zs = "a / b / " + ymd + " " + hm                         # zweiter Schraegstrich
    elif stil == 15: zs = "x / %04d.%02d.%02d %s" % (d.year - 1, d.month + 12, d.day, hm)   # Monat 13..24 = Folgejahr (timegm normalisiert)
    elif stil == 13: zs = "x /" + ymd + " " + hm
    else: zs = "x / " + ymd + " " + hm + " UTC"
    teile = [erste, zs, "Wind: from the SW (220 degrees) at 10 MPH (9 KT):0", "Sky conditions: mostly cloudy"]
    ob = ri(0, 9)
    if ob < 6: teile.append("ob: " + ob_text())
    elif ob == 6: teile.append("ob:" + ob_text())
    elif ob == 7: teile.append("ob:      ")
    elif ob == 8: teile.append("Ob: " + ob_text())          # falsche Schreibweise
    # ob == 9: keine ob-Zeile
    teile.append("cycle: 20")
    s = e.join(teile) + ch([e, "", e + e, " \t" + e])
    # Schadensarten
    m = ri(0, 9)
    if m == 0 and len(s) > 2: s = s[:ri(1, len(s) - 1)]                      # abgeschnitten
    elif m == 1: s = s.replace("\n", "\r\n") if "\r" not in s else s.replace("\r\n", "\n")
    elif m == 2: s = s.replace("ob:", "\nob:")                                # Leerzeile vor ob
    elif m == 3 and len(s) > 3:
        i = ri(0, len(s) - 1); s = s[:i] + "\x00" + s[i + 1:]                 # NUL mitten im Text
    elif m == 4: s = s + "\x00" + "ob: nach NUL"
    return s

def taf_body(now):
    a = alter_s()
    d = vor(now, a)
    e = eol()
    r = ri(0, 19)
    inh = ch(["TAF EDDL 011100Z 0112/0218 32010KT 9999 SCT040", "TAF", "", "äö", "T" * ri(1, 1400)])
    rest = e + "      TEMPO 0112/0119 4000 SHRA SCT030CB PROB30" + e + "      BECMG 0118/0121 32005KT"
    if r == 0: return ""
    stil = ri(0, 13)
    ymd = "%04d/%02d/%02d" % (d.year, d.month, d.day)
    hm = "%02d:%02d" % (d.hour, d.minute)
    if stil < 5: zs = ymd + " " + hm
    elif stil == 5: zs = ymd + " " + hm + ch(["", " ", "  x", "\t"])
    elif stil == 6: zs = ymd.replace("/", ".") + " " + hm
    elif stil == 7: zs = "%04d/%02d/%02d %02d:%02d" % (ri(0, 3000), ri(0, 20), ri(0, 40), ri(0, 30), ri(0, 70))
    elif stil == 8: zs = ymd + hm                                   # Leerzeichen fehlt
    elif stil == 9: zs = ymd + " " + hm.replace(":", "")            # Doppelpunkt fehlt
    elif stil == 10: zs = " " + ymd + " " + hm                      # fuehrendes Leerzeichen (strtoul ueberspringt)
    elif stil == 11: zs = "abc " + ymd
    elif stil == 12: zs = "9" * ri(18, 30) + "/1/1 0:0"
    else: zs = "-" + ymd + " " + hm
    if r == 1: return zs                                             # nach der Zeitangabe nichts
    if r == 2: return zs + e                                         # Zeilenende, aber kein Text
    s = zs + e + inh + ch([rest, "", e, " " * ri(1, 5), e + "\t "])
    m = ri(0, 9)
    if m == 0 and len(s) > 2: s = s[:ri(1, len(s) - 1)]
    elif m == 1: s = s.replace("\n", "\r\n") if "\r" not in s else s.replace("\r\n", "\n")
    elif m == 2 and len(s) > 3:
        i = ri(0, len(s) - 1); s = s[:i] + "\x00" + s[i + 1:]
    return s

def roh(n):
    return "".join(ch("0123456789/.: :\n\r-+abcZ\x00") for _ in range(ri(0, n)))

def pd_body():
    r = ri(0, 11)
    if r < 3:
        return "%d/%d/%d %d:%d" % (ri(0, 70000), ri(0, 300), ri(0, 300), ri(0, 300), ri(0, 300)) + ch(["", " x", "\n", "5"])
    if r == 3:
        return "%d.%d.%d %d" % (ri(0, 70000), ri(0, 300), ri(0, 300), ri(0, 99999)) + ch(["", " x", "\n"])
    if r == 4: return "%d.%d.%d %d" % (ri(1990, 2100), ri(1, 12), ri(1, 31), ri(0, 2359))
    if r == 5: return "%d/%d/%d %d:%d" % (ri(1990, 2100), ri(1, 12), ri(1, 31), ri(0, 23), ri(0, 59))
    if r == 6: return " +%d.%d.%d %d" % (ri(1, 2100), ri(1, 12), ri(1, 31), ri(0, 2359))
    if r == 7: return "-%d/%d/%d %d:%d" % (ri(1, 2100), ri(1, 12), ri(1, 31), ri(0, 23), ri(0, 59))
    if r == 8: return "%d%s%d%s%d %d" % (ri(0, 99999), ch("./ :x"), ri(0, 99999), ch("./ :x"), ri(0, 99999), ri(0, 99999))
    if r == 10: return "%d/%d/%d %d:" % (ri(1990, 2100), ri(1, 12), ri(1, 31), ri(0, 23)) + ch(["", " ", "\n", "x", "-5"])   # Minute fehlt
    if r == 11: return "%d.%d.%d " % (ri(1990, 2100), ri(1, 12), ri(1, 31)) + ch(["", " ", "x", "\n"])                       # Uhrzeit fehlt
    return roh(40)

lines = []
for i in range(N):
    k = i % 8
    now = jetzt()
    if k in (0, 1, 2):
        lines.append("metar %d %s %s" % (now, tx(icao()), tx(metar_body(now))) + (" 1" if ri(0, 40) == 0 else ""))
    elif k in (3, 4):
        lines.append("taf %d %s %s" % (now, tx(icao()), tx(taf_body(now))) + (" 1" if ri(0, 40) == 0 else ""))
    elif k == 5: lines.append("pdt " + tx(pd_body()))
    elif k == 6: lines.append("pdd " + tx(pd_body()))
    else:
        if ri(0, 1): lines.append("metar %d %s %s" % (now, tx(icao()), tx(metar_body(now))))
        else: lines.append("taf %d %s %s" % (now, tx(icao()), tx(taf_body(now))))
print("\n".join(lines))
