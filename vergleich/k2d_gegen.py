# Dauerhafte Gegeneingaben (Opus-Widerleger k2d): Latin-1/Bytes > 127, Zeilen > 16 KiB und > 512 KiB (MAX_SIZE im
# Zeilenleser), reines CR, BOM, Namen > 200 Zeichen, JSON > 4096 Byte, Exponenten-Ueberlauf.
# gegen(M) liefert fertige Eingabezeilen fuer M in cup|igc|tsk|xctrack; die gen_k2d_*.py geben sie vor den Zufallszeilen aus.
from k2d_gen import tx, get, lst, mkdb, wps
def gegen(M):
    L = []
    WP = (b'name,code,country,lat,lon,elev,style,rwdir,rwlen,freq,desc\n'
          b'"A",A,DE,5100.000N,01000.000E,100m,1,,,,\n'
          b'"B",B,DE,5110.000N,01010.000E,100m,1,,,,\n'
          b'"C",C,DE,5120.000N,01000.000E,100m,1,,,,\n')
    def cup(body, idx=0, w=False):
        L.append(get(".cup", body, idx)); L.append(lst(".cup", body))
        if w: L.append(wps(body))   # Wegpunkt-Datenbank der Datei (Kurzname, Beschreibung, Bilder)
    if M == "cup":
        T = b'-----Related Tasks-----\n"T1","A","A","B","C","A"\n'
        cup(WP + T)
        cup(WP.replace(b"\n", b"\r") + T.replace(b"\n", b"\r"))         # reines CR
        cup(b"\xef\xbb\xbf" + WP + T)                                     # BOM
        cup(WP.replace(b'"A"', b'"\xc4rger, \xfc"') + T)                  # Latin-1 + Komma
        cup(WP.replace(b'"B"', b'"B ""x"""') + T.replace(b'"B"', b'"B ""x"""'))  # verdoppelte "
        cup(WP.replace(b"5100.000N", b"5100,000N") + T)                   # Komma-Dezimal
        for tt in [b"25:00:00", b"23:60:00", b"23:59:60", b"99:99:99", b"+1:00:00", b" 1:00:00", b"1:2", b"01:00", b"4294967:00:00"]:
            cup(WP + T + b"Options,TaskTime=" + tt + b",WpDis=False\n")
        for oz in [b"Style=+1,R1=+500m,A1=+45", b"Style= 1,R1= 500m,A1= 45", b"Style=1,R1=500,A1=45.5,R2=1e3m", b"Style=4294967297,R1=500m,A1=180",
                   b"Style=1,R1=-500m,A1=-45", b"Style=1,R1=500m,A1=45,A12=370.0", b"Style=1,R1=99999999999999999999m,A1=45", b"Style=1,R1=5.5km,A1=45,MaxAlt=1e5m",
                   b"Style=1,R1=500ml,A1=45,Line=1", b"Style=2,R1=500nm,A1=90,R2=10000m,A2=0"]:
            for idx in [b"0", b"1", b"2", b"+1", b"01", b"99", b"-1"]:
                cup(WP + T + b"Options,WpDis=False\nObsZone=" + idx + b"," + oz + b"\n")
        big = b"x" * 20000
        cup(WP.replace(b'"C"', b'"' + big + b'"') + T.replace(b'"C"', b'"' + big + b'"'))   # >16384
        big2 = b"y" * 600000
        cup(WP + T.replace(b'"T1"', b'"' + big2 + b'"'))                                    # >512 KiB
        many = b",".join([b'"T"'] + [b'"A"', b'"B"'] * 25 + [b'"C"'])
        cup(WP + b"-----Related Tasks-----\n" + many + b"\n")
        n250 = b"N" * 250
        cup(WP.replace(b'"C"', b'"' + n250 + b'"') + T.replace(b'"C"', b'"' + n250 + b'"'))   # Name > 200 Zeichen
        cup(WP.replace(b',desc\n', b',desc\n').replace(b'100m,1,,,,\n"B"', b'100m,1,,,,\xe4\xf6\n"B"') + T)   # Latin-1 in Beschreibung
        # Bytes > 127 in Kurzname (Spalte 2), Beschreibung (Spalte 11), Userdata (12) und Bildern (13)
        cup(b'name,code,country,lat,lon,elev,style,rwdir,rwlen,rwwidth,freq,desc,userdata,pics\n'
            b'"A",\xe4x,DE,5100.000N,01000.000E,100m,1,,,,,d\xfc,u\xdf,p\xe4;q\xff\n'
            b'"B",B,DE,5110.000N,01010.000E,100m,1,,,,\n"C",C,DE,5120.000N,01000.000E,100m,1,,,,\n' + T, w=True)
        cup(b'name,code,country,lat,lon,elev,style,rwdir,rwlen,rwwidth,freq,desc,userdata,pics\n'
            b'"A",\xc3\xa4\xff,DE,5100.000N,01000.000E,100m,1,,,,,\xc3,\xe2\x82,\xc3\xa4\n' + WP.split(b"\n", 1)[1] + T, w=True)   # gemischt/ungueltiges UTF-8
        cup(b'name,code,country,lat,lon,elev,style,rwdir,rwlen,freq,desc\n"A",' + b"S" * 300 + b',DE,5100.000N,01000.000E,100m,1,,,,' + b"D" * 300 + b'\n' + WP.split(b"\n", 1)[1] + T, w=True)
        cup(WP + T[:-5])                                                                     # abgeschnitten
        cup(WP + T + b"\x00junk\n")
    elif M == "igc":
        H = b"C060920151200000000000002Task\nC0000000N00000000ENone\nC5100000N01000000EStart\nC5110000N01010000ETP\nC5120000N01000000EFinish\nC0000000N00000000ENone\n"
        for d in [H, H.replace(b"\n", b"\r"), b"\xef\xbb\xbf" + H, H.replace(b"Task", b"T" * 300), H.replace(b"ETP", b"E" + b"P" * 300),
                  H.replace(b"ETP", b"E" + b"P" * 20000), H.replace(b"ETP", b"E" + b"P" * 600000), b"A" * 600000 + b"\n" + H,
                  H.replace(b"000002Task", b"000099Task") + b"C5110000N01010000ETP\n" * 99,
                  H.replace(b"ETP", b"ET\xe4\xc3\xa4P"), H[:-3], H.replace(b"\n", b"\n\n")]:
            L.append(get(".igc", d)); L.append(lst(".igc", d))
    elif M == "tsk":
        def T(name, extra=b""):
            return (b'<Task type="RT" foo="bar"' + extra + b'><Point type="Start"><Waypoint name="' + name +
                    b'" id="1"><Location latitude="51.0" longitude="10.0"/></Waypoint><ObservationZone type="Cylinder" radius="500"/></Point>'
                    b'<Point type="Finish"><Waypoint name="B" id="2"><Location latitude="51.1" longitude="10.1"/></Waypoint><ObservationZone type="Line" length="1000"/></Point></Task>')
        for d in [T(b"A"), T(b"&#228;&#x20AC;&#128512;"), T(b"&#0;"), T(b"&#xD800;"), T(b"&amp;&lt;&quot;&apos;&gt;"), T(b"&bogus;"),
                  T(b"x" * 20000), T(b"x" * 600000), T(b"A", b' aat_min_time="1e400"'), T(b"A", b' aat_min_time="-0"'), T(b"\xe4"), T(b"\xc3\xa4"),
                  T(b"A").replace(b'latitude="51.0"', b'latitude="51,0"'), T(b"A").replace(b'latitude="51.0"', b'latitude=" 51.0 "'),
                  T(b"A").replace(b'radius="500"', b'radius="nan"'), T(b"A").replace(b'radius="500"', b'radius="inf"'), T(b"A").replace(b'radius="500"', b'radius="0x10"')]:
                L.append(get(".tsk", d)); L.append(lst(".tsk", d))
        # Wegpunktsuche ueber rohe Namensbytes (Latin-1, normalisiert nur ASCII-Alphanumerisch), Kommentar mit Bytes > 127
        for nm, dbn, lon, lat in [(b"\xe4", b"\xe4", 10.0, 51.0), (b"\xe4", b"\xe4", 10.5, 51.5), (b"\xe4A", b"A", 10.0, 51.0), (b"\xe4A", b"\xc4A", 10.5, 51.5),
                                  (b"\xff\xfe", b"\xfe\xff", 10.5, 51.5), (b"x" * 250, b"x" * 250, 10.5, 51.5)]:
            for with_c in (False, True):
                d = T(nm)
                if with_c: d = d.replace(b'id="1"', b'id="1" comment="K\xf6\xdf"')
                L.append(get(".tsk", d, 0, mkdb([(dbn, lon, lat)])))
        # Namenstreffer (2 m daneben) gegen naechsten Wegpunkt (0 m): unterscheidet Namenssuche von Naechster-Suche
        for nm, dbn in [(b"\xe4A", b"A"), (b"\xe4A", b"\xc4A"), (b"A\xff", b"A"), (b"\xe4", b"\xc4")]:
            L.append(get(".tsk", T(nm), 0, mkdb([(b"X", 10.0, 51.0), (dbn, 10.00003, 51.0)])))
    elif M == "xctrack":
        def J(e="0", extra=""):
            return ('{"taskType":"CLASSIC","version":1,"earthModel":"WGS84"%s,"turnpoints":[{"type":"SSS","radius":400,"waypoint":{"name":"A","lat":51.0,"lon":10.0,"altSmoothed":100}},'
                    '{"radius":400,"waypoint":{"name":"B","lat":51.1,"lon":10.1,"altSmoothed":100}}],"sss":{"type":"RACE","direction":"ENTER"},"goal":{"type":"CYLINDER"}}' % extra).encode()
        for d in [J(), J(extra=',"e":-0'), J(extra=',"e":-0.0'), J(extra=',"x":1e99999999999999999999'), J(extra=',"x":-1e-99999999999999999999'),
                  J(extra=',"x":"' + "a" * 10000 + '"'), J(extra=',"x":[' + ",".join(["1"] * 3000) + ']'), J().replace(b'"radius":400', b'"radius":1e999'),
                  J().replace(b'"radius":400', b'"radius":4e9'), J().replace(b'"radius":400', b'"radius":-0'), J().replace(b'"radius":400', b'"radius":18446744073709551615'),
                  J().replace(b'"radius":400', b'"radius":18446744073709551616'), J().replace(b'"radius":400', b'"radius":-9223372036854775809'),
                  J().replace(b'"lat":51.0', b'"lat":51.00000000000000000000000000000000000000001'), J().replace(b'"lat":51.0', b'"lat":0.' + b"0" * 400 + b"1"),
                  J().replace(b'"lat":51.0', b'"lat":1' + b"0" * 400), J().replace(b'"version":1', b'"version":1.0')]:
            L.append(get(".xctsk", d)); L.append(lst(".xctsk", d))

    return L
