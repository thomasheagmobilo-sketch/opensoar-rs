#!/bin/bash
# Zusatzlauf vlimi (cova12): Dateiausgabe von IMI::FlightDownload / IMIDevice::DownloadFlight unter Fehlerbedingungen
# (FileOutputStream + BufferedOutputStream: tmp+rename, Fehlertexte). Aufruf: extra_vlimi.sh <treiber>
# Beide Treiber lesen VLIMI_DLPATH als Zielpfad. Die Eingaben (idl/idevdl) kommen aus dem Generator (Zahl wie vergleich.sh).
md5() { if command -v md5 >/dev/null; then command md5; else md5sum | cut -d" " -f1; fi; }   # Linux (CI): md5sum statt macOS-md5
BIN=$(cd "$(dirname "$1")" && pwd)/$(basename "$1"); D=$(dirname "$0"); W=$(mktemp -d ${VGL_TMP:-/Volumes/Arbeit/bau/tmp}/xv.XXXXXX); trap 'chmod -R u+w $W; rm -rf $W' EXIT
python3 $D/gen_vlimi.py ${XN:-2000} | grep -E '^(idl|idevdl) ' > $W/all.txt; (head -${XL:-150} $W/all.txt; tail -${XT:-40} $W/all.txt) > $W/in.txt; rm -f $W/all.txt
# cova15: Pufferkante (ibos) und Fluege rund um 32768 Byte fuer den Schreibfehler beim ersten Flush
python3 $D/gen_vlimi.py ${XN:-2000} | grep -E '^ibos ' > $W/ib.txt
# LIM: Dateigroessenlimit nur fuer den Treiber (Ausgabe geht ueber eine Pipe, die das Limit nicht trifft)
run() { echo "== $1"; ( cd $W; [ -n "$LIM" ] && ulimit -S -f $LIM; trap '' XFSZ; VLIMI_DLPATH="${2#$W/}" TMPDIR=$W "$BIN" < ${IN:-$W/in.txt} ) | cat > $W/o.txt; md5 < $W/o.txt; python3 $D/extra_vlimi_msgs.py < $W/o.txt | grep -i "failed to\|^[0-9]* -"; ls -A $W | grep -v '^in.txt$' | grep -v '^o.txt$' | sed "s#^#rest: #"; }
# 1 Zielordner schreibgeschuetzt (EACCES beim Anlegen), Zieldatei fehlt
mkdir $W/ro; chmod 555 $W/ro; run "ro_dir" $W/ro/x.igc
# 2 Zieldatei im schreibgeschuetzten Ordner existiert (tmp scheitert, Rueckfall O_TRUNC klappt, rename scheitert)
mkdir $W/ro2; echo alt > $W/ro2/x.igc; chmod 555 $W/ro2; run "ro_dir_mit_datei" $W/ro2/x.igc; { wc -c < $W/ro2/x.igc || echo fehlt; } 2>/dev/null   # ohne Pfad im Text (mktemp-Name wechselt); als root (Docker) verschwindet die Datei in beiden Treibern
# 3 Pfad durch Datei blockiert (ENOTDIR)
echo x > $W/blk; run "enotdir" $W/blk/x.igc
# 4 Ziel ist Verzeichnis (tmp klappt, rename scheitert, tmp geloescht)
mkdir $W/zd; run "ziel_ist_verz" $W/zd
# 5 .tmp ist Verzeichnis (tmp scheitert, Rueckfall direkt, rename scheitert, tmp bleibt)
mkdir $W/y.igc.tmp; run "tmp_ist_verz" $W/y.igc
# 6 Dateigroessenlimit 1 KiB (EFBIG/ENOSPC beim Schreiben)
LIM=1 run "ulimit1" $W/z.igc
# 7 Limit 0 (erstes write schon EFBIG)
LIM=0 run "ulimit0" $W/z0.igc
LIM=3 run "ulimit3" $W/z3.igc
LIM=31 run "ulimit31" $W/z31.igc
LIM=33 run "ulimit33" $W/z33.igc
LIM=48 run "ulimit48" $W/z48.igc
LIM=64 run "ulimit64" $W/z64.igc
# 8 ueberlanger Dateiname (ENAMETOOLONG, auch fuer .tmp)
L=$(python3 -c "print('a'*300)"); run "namelang" $W/$L.igc
# 9 Normalfall
run "normal" $W/ok.igc
# cova15: Pufferkante direkt (ibos) unter Dateigroessenlimits (Blockgroesse 512 Byte: 63 = 32256, 64 = 32768, 65 = 33280, 128 = 65536) und auf /dev/full (erster Flush scheitert)
export IN=$W/ib.txt
run "ibos_normal" $W/ib.igc
for L in 0 1 63 64 65 66 128 129; do LIM=$L run "ibos_ulimit$L" $W/ib$L.igc; done
run "ibos_devfull" /dev/full
run "ibos_ro_dir" $W/ro/x.igc
run "ibos_ziel_ist_verz" $W/zd
run "ibos_tmp_ist_verz" $W/y.igc
unset IN
# cova15: Fluege rund um die Grenze auf /dev/full (erster Flush scheitert, auch bei Signatur) und unter 64-Block-Limit
python3 $D/gen_vlimi.py ${XN:-2000} | grep -E '^(idl|idevdl) ' | sed -n '100,240p' > $W/gr.txt
export IN=$W/gr.txt
run "grenze_devfull" /dev/full
LIM=64 run "grenze_ulimit64" $W/g64.igc
LIM=65 run "grenze_ulimit65" $W/g65.igc
unset IN
# w25: Fluege, bei denen der Puffer erst waehrend der G-Saetze voll wird (imi_protocol: Pruefung nach write_signature).
# Die Gruppe "grenze" oben enthaelt solche Fluege nicht; Groessen gemessen, siehe berichte/w25.md. N spielt fuer diese Zeilen keine Rolle.
VLIMI_W25=1 python3 $D/gen_vlimi.py 0 > $W/w25.txt
export IN=$W/w25.txt
run "w25_normal" $W/w25n.igc
LIM=0 run "w25_ulimit0" $W/w25a.igc
LIM=1 run "w25_ulimit1" $W/w25b.igc
unset IN
