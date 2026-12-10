#!/bin/bash
# w33: Gegenprobe zur Ueberlaufpruefung. Baut eine absichtliche Ueberlaufstelle in den Treiber drv_math ein.
#   ueberlauf_gegenprobe.sh einbauen   (vor dem Bau; veraendert math_core/src/bin/drv_math.rs im Arbeitsbaum)
#   ueberlauf_gegenprobe.sh pruefe     (Umgebung wie ueberlauf.sh, RS_DIR = Ordner mit dem veraenderten Treiber)
# "pruefe" gibt 0 nur zurueck, wenn ueberlauf.sh rot wird UND der Grund die eingebaute Ueberlaufpanik ist.
set -u -o pipefail
V=$(cd "$(dirname "$0")/.." && pwd); Q=$V/../math_core/src/bin/drv_math.rs
case "${1:-}" in
einbauen)
  python3 - "$Q" <<'PY'
import re, sys
p = sys.argv[1]
s, n = re.subn(r'(fn main\(\)[^\n]*\{\n)', r'\1    std::hint::black_box(std::hint::black_box(u8::MAX) + 1); // GEGENPROBE w33\n', open(p).read(), count=1)
if n != 1: sys.exit("Gegenprobe: fn main in drv_math.rs nicht gefunden")
open(p, 'w').write(s)
PY
  ;;
pruefe)
  rc=0; aus=$("$V/ci/ueberlauf.sh" 50 math 2>&1) || rc=$?
  printf '%s\n' "$aus"
  if [ "$rc" != 0 ] && printf '%s\n' "$aus" | grep -q 'attempt to add with overflow'; then echo "Gegenprobe ok: Auswertung wird rot (Rueckgabe $rc)"; else echo "Gegenprobe FEHLGESCHLAGEN: Rueckgabe $rc, Ueberlaufpruefung blind"; exit 1; fi
  ;;
*) echo "Aufruf: $0 einbauen|pruefe"; exit 2;;
esac
