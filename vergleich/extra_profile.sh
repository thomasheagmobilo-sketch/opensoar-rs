#!/bin/bash
# Zusatzlauf profile: Schreibfehler beim Speichern (EFBIG durch Dateigroessenlimit), Rust file.rs save_file Zweig "write_all fehlgeschlagen".
# Aufruf: extra_profile.sh <treiber>   (gibt die Antworten aus)
# Limit 50 KiB (bash: 1024-Byte-Einheiten) = 51200 Byte (> profraw 30 KB), Wert 60000 Byte -> Schreiben der .tmp-Datei scheitert.
BIN=$1
V=$(python3 -c "print('61'*60000)")
W=$(python3 -c "print('62'*100)")
ulimit -f 50
trap '' XFSZ
printf 'set - s:%s:%s\nset - s:%s:%s\nset - s:%s:%s i:%s:5\n' 6b $V 6b $W 6b $V 6a | "$BIN"
