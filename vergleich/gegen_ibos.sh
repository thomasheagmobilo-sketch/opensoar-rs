#!/bin/bash
# cova15: Gegenversuche imi_out.rs (Pufferkante). Je Verfaelschung: bauen, ibos-Zeilen + Zusatzlauf gegen Referenz, zuruecknehmen.
# Aufruf: gegen_ibos.sh   (Ergebnis je Fall: ROT n = Zahl abweichender Ausgaben)
R=$(cd "$(dirname "$0")/.." && pwd); cd $R; export TMPDIR=/Volumes/Arbeit/bau/tmp CARGO_BUILD_JOBS=2
F=device_drivers/src/imi_out.rs; cp $F $TMPDIR/imi_out.rs.cova15sav; T=$(mktemp -d $TMPDIR/gi.XXXXXX)
python3 vergleich/gen_vlimi.py 300 | grep -a -E '^ibos ' > $T/ib.txt
ref/drv_vlimi < $T/ib.txt > $T/ib_ref.txt 2>/dev/null
XN=100 vergleich/extra_vlimi.sh ref/drv_vlimi > $T/x_ref.txt 2>&1
pruefe() { # Name, Python-Ersetzung alt, neu
  cp $TMPDIR/imi_out.rs.cova15sav $F
  python3 - "$2" "$3" <<'PY'
import sys
f="device_drivers/src/imi_out.rs"; s=open(f).read(); a,b=sys.argv[1],sys.argv[2]
assert s.count(a)>=1,(a); s=s.replace(a,b,1); open(f,"w").write(s)
PY
  cargo build --release -p device_drivers --bin drv_vlimi 2>&1 | grep -E "^error" | head -2
  target/release/drv_vlimi < $T/ib.txt > $T/ib_rs.txt 2>/dev/null
  XN=100 vergleich/extra_vlimi.sh target/release/drv_vlimi > $T/x_rs.txt 2>&1
  a=$(diff $T/ib_ref.txt $T/ib_rs.txt | grep -c '^<'); b=$(diff $T/x_ref.txt $T/x_rs.txt | grep -c '^<')
  echo "$1: ibos-Zeilen abweichend=$a Zusatzlauf-Zeilen abweichend=$b"
}
pruefe "G1 BUFFER_SIZE 32768->32767" "= 32768;" "= 32767;"
pruefe "G2 BUFFER_SIZE 32768->32769" "= 32768;" "= 32769;"
pruefe "G3 buf+src <= -> <" "self.buf.len() + src.len() <= BUFFER_SIZE" "self.buf.len() + src.len() < BUFFER_SIZE"
pruefe "G4 src.len <= -> <" "if src.len() <= BUFFER_SIZE" "if src.len() < BUFFER_SIZE"
pruefe "G5 flush vor Direktschreiben entfernt" "        self.flush();
        if self.err.is_some() {
            return;
        }
        if src.len()" "        if src.len()"
pruefe "G6 Fehlerpruefung nach flush entfernt" "        self.flush();
        if self.err.is_some() {
            return;
        }
        if src.len()" "        self.flush();
        if src.len()"
cp $TMPDIR/imi_out.rs.cova15sav $F; cargo build --release -p device_drivers --bin drv_vlimi 2>&1 | tail -1
rm -rf $T; rm -f $TMPDIR/imi_out.rs.cova15sav
