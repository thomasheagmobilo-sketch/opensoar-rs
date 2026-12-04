#!/usr/bin/env python3
# Erzeugt Testeingaben fuer drv_k2_xml (XML-Parser, Writer, DataNode). Aufruf: gen_k2_xml.py [anzahl] > eingaben.txt
# Textargumente = Hex der Bytes ("-" = leer), Doubles = Hex der Bits.
import random, struct, sys, os
random.seed(int(os.environ.get("SEED", "11")))
N = int(sys.argv[1]) if len(sys.argv) > 1 else 2000
ri = random.randint; ch = random.choice
h = lambda x: struct.pack('>d', x).hex()
def tx(b):
    if isinstance(b, str): b = b.encode('latin-1')
    return bytes(b).hex() if b else "-"
NAMES = ["a", "node", "Task", "wp", "X-y", "a.b", "n:s", "_u", "A1", "Point", "task", "TASK", "name"]
VALS = ["", "1", "-5", "12.5", "1e3", "abc", "true", "false", "0", "00:30", "12:34", "3.14159265358979", "&amp;", "&lt;&gt;&quot;&apos;", "a b", "&#65;", "&#x41;", "&#0;", "&#300;", "&bogus;", "-0", "1e400", "nan", "0x10", "  7", "4294967295", "99999999999", "ä"]
ATTR = ["a", "b", "name", "id", "x", "lat", "lon", "dur", "t", "from", "to", "flag", "c-d", "e.f"]
TXT = ["", "hello", "a &amp; b", "x&lt;y", "  sp  ", "line\nbreak", "tab\there", "&#10;", "&#9;x", "ende&", "&", "&#;", "&#9999999999;", "&#xyz;", "&gt;&gt;", "äö"]
def attrs():
    r = ""
    for _ in range(ri(0, 4)):
        q = ch(['"', "'"]) if ri(0, 9) else ch(['"', "'"])
        r += " " + ch(ATTR) + ch(["=", " = ", "="]) + q + ch(VALS) + q
    return r
def elem(d=0):
    n = ch(NAMES); t = ch(["full", "full", "full", "self", "mixed"])
    if t == "self" or d > 3: return "<" + n + attrs() + ch(["/>", " />"])
    s = "<" + n + attrs() + ">"
    for _ in range(ri(0, 3)):
        s += ch(["", "\n", "  ", "\t"]) + (elem(d + 1) if ri(0, 2) else ch(TXT))
    return s + ch(["", "\n"]) + "</" + n + ">"
def doc():
    s = ""
    k = ri(0, 9)
    if k < 3: s += '<?xml version="1.0" encoding="UTF-8"?>' + ch(["", "\n"])
    elif k == 3: s += '<?xml version="1.0"?>' + elem() + "\n"
    if ri(0, 7) == 0: s += "<!-- comment <x> -->" + ch(["", "\n"])
    if ri(0, 12) == 0: s += "<![CDATA[ raw <data> ]]>"
    if ri(0, 14) == 0: s += "<!DOCTYPE a>"
    s += elem()
    if ri(0, 6) == 0: s += "\n"
    return s
def mutate(s):
    b = bytearray(s.encode('utf-8'))
    for _ in range(ri(1, 3)):
        if not b: break
        k = ri(0, 5); i = ri(0, len(b) - 1)
        if k == 0: del b[i]
        elif k == 1: b[i] = ri(0, 255)
        elif k == 2: b[i:i] = bytes([ch(b"<>/=\"'&;!?-[] \n\x00")])
        elif k == 3: b = b[:i]
        elif k == 4: b[i:i] = b"<" + ch(NAMES).encode() + b">"
        else: b[i:i] = b"</" + ch(NAMES).encode() + b">"
    return bytes(b)
RAW = [b"", b"<", b">", b"<a>", b"</a>", b"<a/>", b"<a></a>", b"<a></b>", b"<?xml?>", b"<?xml ?><a/>", b"<?xml version=\"1\"?><a><b/></a>", b"<a b=c/>", b"<a b='c\"/>", b"<a b/>",
       b"<a b=\"1\" b=\"2\"/>", b"<a>text</a>", b"<a>&amp;&#65;&#x41;&lt;</a>", b"<!-- -->", b"<!--", b"<![CDATA[", b"<a><![CDATA[x]]></a>", b"  <a/>  ", b"x<a/>", b"<a/>x", b"<a/><b/>",
       b"<a\x00/>", b"<a>\x00</a>", b"<a>&#0;</a>", b"<a>&#256;</a>", b"<a>&#-5;</a>", b"<a b=\"&#0;&#255;\"/>", b"<A></a>", b"<a:b></a:b>", b"<a b = \"1\" / >", b"<a b=\"1\"/ >", b"<a></ a>", b"< a/>",
       b"<a>text<b/>tail</a>", b"<a>\n\t <b/> \n</a>", b"<a>&</a>", b"<a>&amp</a>", b"<a>&#</a>", b"<a>&#6", b"<a b=\"&", b"<?xml", b"<?", b"<?a?>", b"<!", b"<!x>", b"<a><!-- c --></a>", b"<a><?pi?></a>"]
ops = []
def add(s): ops.append(s)
for r in RAW:
    add("parse " + tx(r)); add("file " + tx(r))
n_par = max(400, N // 3)
for _ in range(n_par):
    d = doc(); b = d.encode('utf-8')
    if ri(0, 3) == 0: b = mutate(d)
    add("parse " + tx(b))
for _ in range(n_par // 3):
    d = doc(); b = d.encode('utf-8')
    if ri(0, 3) == 0: b = mutate(d)
    add("file " + tx(b))

# Schliessende Tags: jedes Zeichen nach dem Namen, Praefix-Namen, Gross/Klein, Dateiende (Nachbesserung k2)
AFTER = [bytes([c]) for c in range(0, 256)]
for nm_open, nm_close in [(b"abc", b"abc"), (b"abc", b"ABC"), (b"abc", b"ab"), (b"abc", b"abcd"), (b"abc", b"a"), (b"ab", b"abc"), (b"abc", b"aBc"), (b"abc", b"abx"), (b"a", b"a")]:
    for a in (AFTER if (nm_open, nm_close) == (b"abc", b"abc") else [bytes([c]) for c in b"\x00\t\n\x20=!/<>-:1zA?\"'\x7f\xff"]):
        add("parse " + tx(b"<" + nm_open + b">t</" + nm_close + a + b">"))
        add("parse " + tx(b"<" + nm_open + b"><x/></" + nm_close + a))
        add("parse " + tx(b"<" + nm_open + b"></" + nm_close + a + b"rest"))
    add("parse " + tx(b"<" + nm_open + b"></" + nm_close))
    add("parse " + tx(b"<" + nm_open + b">x</" + nm_close))
    add("file " + tx(b"<" + nm_open + b"></" + nm_close))
for a in (b" ", b"\t", b"\n", b"\r", b"=", b"/", b"<", b">", b"!", b"?", b"\"", b"'", b"-", b":", b"1", b"z", b"_", b"\x01", b"\x1f", b"\x7f", b"\xff"):
    add("parse " + tx(b"<abc " + a + b"x=\"1\"></abc" + a + b">"))
    add("parse " + tx(b"<abc><abc></abc" + a + b"></abc>"))
# Dateigrenze 65536
big = b"<a>" + b"x" * 65520 + b"</a>"
for L in (65530, 65535, 65536, 65537):
    pad = b"<a>" + b"y" * (L - 7) + b"</a>"
    add("file " + tx(pad)); add("parse " + tx(pad))
add("file " + tx(b"<a/>\x00<b/>"))
add("file " + tx(b"<a>" + b"&amp;" * 10000 + b"</a>"))
# Tiefe
add("parse " + tx(b"<a>" * 200 + b"</a>" * 200))
# DataNode lesen
def dn_attr_doc():
    parts = []
    for _ in range(ri(1, 7)):
        a = ch(ATTR); v = ch(VALS + [str(ri(-1000, 1000)), repr(random.uniform(-500, 500)), "%02d:%02d" % (ri(0, 25), ri(0, 70)), str(ri(0, 5000000000))])
        parts.append(" " + a + '="' + v + '"')
    kids = "".join("<" + ch(["c", "d", "C", "item"]) + ch(["/>", "></" + "c>"]) if False else ch(["<c/>", "<d/>", "<C/>", "<item/>", "<c a=\"1\"/>", "<c></c>", "<d><e/></d>"]) for _ in range(ri(0, 5)))
    return "<" + ch(NAMES) + "".join(parts) + ">" + kids + "</" + "x" + ">" if False else "<root" + "".join(parts) + ">" + kids + "</root>"
for _ in range(max(300, N // 3)):
    d = dn_attr_doc()
    if ri(0, 8) == 0: d = '<?xml version="1.0"?>' + d
    qs = [ch(ATTR + ["c", "d", "item", "C", "D", "ITEM", "b", "dur"]) for _ in range(ri(1, 4))]
    add("dnr " + tx(d) + " " + " ".join(tx(q) for q in qs))
# DataNode schreiben
def dnw():
    s = "dnw " + tx(ch(NAMES + ["root", "A&B", ""]))
    for _ in range(ri(0, 12)):
        k = ri(0, 11)
        if k == 0: s += " c " + tx(ch(NAMES + ["a<b", "a&b"]))
        elif k == 1: s += " u"
        elif k == 2: s += " a " + tx(ch(ATTR)) + " " + tx(ch(VALS + ["a\"b", "x'y", "<&>", "tab\t", "nl\n", "\x01\x1f"]).encode('latin-1', 'replace'))
        elif k == 3: s += " d " + tx(ch(ATTR)) + " " + h(ch([0.0, -0.0, 1.0, 0.1, 1e-5, 123456.789, 1e10, 1e100, -2.5e-7, 100000.0, 999999.5, 1234567.0, 0.0001, 0.00001234, float('inf'), float('nan'), random.uniform(-1e4, 1e4), random.uniform(-1, 1), 5e-324]))
        elif k == 4: s += " g " + tx(ch(ATTR)) + " " + h(random.uniform(-720, 720))
        elif k == 5: s += " i " + tx(ch(ATTR)) + " " + str(ri(-2147483648, 2147483647))
        elif k == 6: s += " n " + tx(ch(ATTR)) + " " + str(ri(0, 4294967295))
        elif k == 7: s += " b " + tx(ch(ATTR)) + " " + ch("01")
        elif k == 8: s += " r " + tx(ch(ATTR)) + " %d %d" % (ch([-1, 0, 5, 23, 12]), ri(0, 59))
        elif k == 9: s += " t " + tx(ch(ATTR)) + " " + str(ri(0, 100000))
        elif k == 10: s += " f " + tx(ch(ATTR)) + " " + h(ch([0.0, 1.0, 3600.5, 0.25, 1e7, 12345.678, random.uniform(0, 1e5), -1.0]))
        else: s += " a " + tx(ch(ATTR)) + " " + tx(ch(VALS))
    return s
for _ in range(max(300, N // 3)): add(dnw())
random.shuffle(ops)
print("\n".join(ops))
