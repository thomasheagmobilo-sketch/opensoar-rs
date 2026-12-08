#!/bin/bash
# Probt einen Commit unter den Bedingungen der Pruefrechner, BEVOR er hochgeladen wird.
#   vorab.sh <arbeitsbaum> [commit]           frischer Checkout des Commits, exportiert wie welle_push.sh
#   vorab.sh --exportiert <pub-repo> <commit> bereits exportierter Commit (pre-push-Hook)
# Rueckgabe 0 = gruen. Was nicht pruefbar ist, steht als "UNGEPRÜFT: ..." in der Ausgabe.
# Umgebung: VORAB_N (Faelle, 200), VORAB_SCHALTER_STRENG=1, VORAB_PLATTFORMEN="mac android linux"
set -u
unset $(git rev-parse --local-env-vars 2>/dev/null) 2>/dev/null
[ -n "${VORAB_NICE:-}" ] || VORAB_NICE=1 exec nice -n 8 "$0" "$@"
HAUPT=/Volumes/Arbeit/bau/opensoar_rs
CACHE=${VORAB_CACHE:-/Volumes/Arbeit/bau/vorab_cache}
OPENSOAR=/Volumes/XCSoarCS/OpenSoar
export TMPDIR=/Volumes/Arbeit/bau/tmp CARGO_BUILD_JOBS=2
N=${VORAB_N:-200}; PAR=${VORAB_PAR:-2}; PL=${VORAB_PLATTFORMEN:-mac android linux}
mkdir -p "$CACHE" "$TMPDIR"
T0=$(date +%s); ROT=0; UNGEPRUEFT=""
rot() { echo "ROT: $*"; ROT=$((ROT+1)); }
offen() { UNGEPRUEFT="$UNGEPRUEFT
UNGEPRÜFT: $*"; }
ende() { echo "FEHLER: $*"; exit 2; }
schritt() { echo "== $* (nach $(( $(date +%s)-T0 )) s)"; }

# ---- nur ein Lauf zur Zeit (gemeinsame Zwischenspeicher, feste Pfade)
SP=$CACHE/sperre; w=0
while ! mkdir "$SP" 2>/dev/null; do
  p=$(cat "$SP/pid" 2>/dev/null); [ -n "$p" ] && ! kill -0 "$p" 2>/dev/null && { rm -f "$SP/pid"; rmdir "$SP"; continue; }
  [ $w = 0 ] && echo "warte auf anderen vorab-Lauf (PID $p)"; sleep 10; w=$((w+10)); [ $w -ge 3600 ] && ende "Sperre $SP seit 1 h belegt"
done
echo $$ > "$SP/pid"; trap 'rm -f "$SP/pid"; rmdir "$SP" 2>/dev/null' EXIT

L=$CACHE/lauf; B=$L/baum; mkdir -p $B $L/neu
leeren() { mkdir -p "$1"; find "$1" -mindepth 1 -delete; }
auschecken() { leeren "$3"; git -C "$1" archive "$2" | tar -x -C "$3" || ende "Checkout $2 aus $1"; }

# Export wie welle_push.sh: Exportskript aus master, Pruefkonfiguration aus master
exportieren() { # <repo> <commit> <ziel>
  local roh=$L/roh ms=$L/master
  auschecken "$1" "$2" "$roh"
  auschecken "$HAUPT" "$MASTER" "$ms"
  bash "$ms/vergleich/ci/export_oeffentlich.sh" "$roh" "$3" > $L/export.log 2>&1 || { tail -30 $L/export.log; return 1; }
  rsync -a --delete "$ms/.github/" "$3/.github/"
  [ -d "$ms/.circleci" ] && rsync -a --delete "$ms/.circleci/" "$3/.circleci/"
  [ -f "$ms/.gitlab-ci.yml" ] && cp "$ms/.gitlab-ci.yml" "$3/.gitlab-ci.yml"
  [ -d "$roh/.github" ] && (cd "$roh" && find .github -type f) | while read -r f; do [ -e "$ms/$f" ] || { mkdir -p "$3/$(dirname "$f")"; cp "$roh/$f" "$3/$f"; }; done
  return 0
}

MASTER=$(git -C $HAUPT rev-parse master) || ende "master nicht lesbar"
leeren $L/neu
if [ "${1:-}" = --exportiert ]; then
  SHA=$(git -C "$2" rev-parse "$3^{commit}") || ende "Commit $3 unbekannt"
  auschecken "$2" "$SHA" $L/neu; echo "vorab: exportierter Commit $SHA"
else
  [ $# -ge 1 ] || ende "Aufruf: vorab.sh <arbeitsbaum> [commit]"
  Q=$(cd "$1" && pwd); SHA=$(git -C "$Q" rev-parse "${2:-HEAD}^{commit}") || ende "Commit unbekannt"
  echo "vorab: $Q Commit $SHA (master $MASTER)"
  [ -z "$(git -C "$Q" status --porcelain 2>/dev/null)" ] || offen "Arbeitsbaum hat nicht committete Aenderungen - welle_push.sh laedt sie mit hoch, geprueft wird nur der Commit (der pre-push-Hook prueft sie)"
  exportieren "$Q" "$SHA" $L/neu || { rot "Export schlaegt fehl"; exit 1; }
fi
# fester Pfad (Objekt-Stempel), Inhalt jedesmal vollstaendig ersetzt; Zeitstempel neu, damit cargo nichts Altes nimmt
rsync -a --delete --checksum $L/neu/ $B/
find $B -type f \( -name '*.rs' -o -name 'Cargo.*' \) -exec touch {} +

# ---- Basis in master suchen (kleinste Zahl abweichender Dateien) und Aenderungen bestimmen
BASIS=$(python3 - "$HAUPT" "$MASTER" "$B" <<'PY'
import subprocess,sys,os,hashlib
repo,master,baum=sys.argv[1:]
neu={}
for w,d,fs in os.walk(baum):
    for f in fs:
        p=os.path.join(w,f); r=os.path.relpath(p,baum)
        if r.startswith(('.github','.circleci','.gitlab','target','ref/k')) or os.path.islink(p): continue
        b=open(p,'rb').read(); neu[r]=hashlib.sha1(b'blob %d\0'%len(b)+b).hexdigest()
best=None
for c in subprocess.check_output(['git','-C',repo,'rev-list','--max-count=120',master],text=True).split():
    t={}
    for l in subprocess.check_output(['git','-C',repo,'ls-tree','-r','-z',c]).split(b'\0'):
        if l:
            m,n=l.split(b'\t',1); t[n.decode()]=m.split()[2].decode()
    s=sum(1 for r,h in neu.items() if t.get(r)!=h)
    if best is None or s<best[0]: best=(s,c)
print(best[1])
PY
) || ende "Basis-Suche"
BE=$CACHE/basis_$BASIS
if [ ! -f $BE.ok ]; then leeren $BE; exportieren "$HAUPT" "$BASIS" $BE || ende "Export der Basis $BASIS"; touch $BE.ok; fi
echo "Basis in master: ${BASIS:0:8}"

python3 - "$B" "$BE" > $L/auswahl.txt <<'PY'
import os,sys,re,glob,filecmp,json,subprocess
b,a=sys.argv[1:]
diff=[]
for w,d,fs in os.walk(b):
    d[:]=[x for x in d if x not in ('.git','target','__pycache__')]
    for f in fs:
        p=os.path.join(w,f); r=os.path.relpath(p,b)
        if not os.path.isfile(os.path.join(a,r)) or not filecmp.cmp(p,os.path.join(a,r),shallow=False): diff.append(r)
meta=json.loads(subprocess.check_output(['cargo','metadata','--offline','--no-deps','--format-version','1'],cwd=b))
bins={}; pk={}
root=os.path.realpath(b)
for p in meta['packages']:
    pd=os.path.relpath(os.path.dirname(os.path.realpath(p['manifest_path'])),root); pk[pd]=p['name']
    for t in p['targets']:
        if 'bin' in t['kind']: bins.setdefault(t['name'],[]).append(p['name'])
gens={os.path.basename(x)[4:-3] for x in glob.glob(b+'/vergleich/gen_*.py')}
drvs={os.path.basename(x)[4:-4] for x in glob.glob(b+'/vergleich/drv_*.cpp')}
alle=gens|drvs
sel=set(); pakete=set()
for r in diff:
    m=re.match(r'vergleich/(?:drv|gen|extra)_(\w+)\.(?:cpp|py|sh)$',r) or re.match(r'vergleich/toleranz/(\w+)\.tsv$',r)
    if m: sel.add(m.group(1))
    elif re.match(r'vergleich/[^/]+\.(hpp|h|py)$',r):
        n=os.path.basename(r)
        for x in glob.glob(b+'/vergleich/drv_*.cpp')+glob.glob(b+'/vergleich/gen_*.py'):
            s=open(x,errors='replace').read()
            if (n in s) if n.endswith(('.h','.hpp')) else re.search(r'\b(import|from) %s\b'%n[:-3],s): sel.add(os.path.basename(x).split('_',1)[1].rsplit('.',1)[0])
        if n=='plattform_nachstellen.h': pass
    m=re.match(r'ref/(k\d+|karte\d+)\w*_stub/',r)
    if m: sel|={x for x in alle if x.startswith(m.group(1)+'_')}
    elif r.startswith('ref/') or re.match(r'vergleich/(bau_\w+\.sh|ci/\w+\.patch)$',r): print('GEMEINSAM',r)
    top=r.split('/')[0]
    if top in pk and (r.endswith('.rs') or r.endswith('Cargo.toml')):
        pakete.add(pk[top])
        m=re.match(r'[^/]+/src/bin/drv_(\w+?)(?:\.rs|/)',r)
        if m: sel.add(m.group(1))
        elif '/tests/' not in r: sel|={x for x in alle if pk[top] in bins.get('drv_'+x,[])}
sel&=alle
for x in sorted(sel):
    if x not in gens: print('WARN drv_%s.cpp ohne gen_%s.py: die CI vergleicht es nie'%(x,x)); continue
    if x not in drvs: print('ROT gen_%s.py ohne vergleich/drv_%s.cpp'%(x,x)); continue
    c=bins.get('drv_'+x,[])
    if len(c)!=1: print('ROT Rust-Programm drv_%s: %d mal im Workspace (genau 1 noetig)'%(x,len(c))); continue
    print('MODUL',x,c[0])
for p in sorted(pakete): print('PAKET',p)
for f in ('erwartet.txt','erwartet_android.txt'):
    for l in open(b+'/vergleich/ci/'+f):
        if l.strip() and not l.startswith('#') and l.split()[0] not in gens: print('ROT %s nennt unbekanntes Modul %s'%(f,l.split()[0]))
for w in sorted({r.split('/')[2] for r in diff if r.startswith('vergleich/mutanten/') and r.count('/')>2}):
    for p in sorted(glob.glob(b+'/vergleich/mutanten/%s/*.patch'%w)):
        if subprocess.run(['patch','-p1','--dry-run','-f','-s','-i',p],cwd=b,capture_output=True).returncode: print('ROT Mutanten-Patch passt nicht:',os.path.relpath(p,b))
    print('MUTANTEN',w)
PY
[ $? = 0 ] || { rot "Namenslisten/Workspace nicht auswertbar (cargo metadata)"; exit 1; }
MODS=$(awk '$1=="MODUL"{print $2}' $L/auswahl.txt | tr '\n' ' '); PAKETE=$(awk '$1=="PAKET"{print $2}' $L/auswahl.txt | tr '\n' ' ')
while read -r k rest; do case $k in ROT) rot "$rest";; WARN) echo "WARNUNG: $rest";; esac; done < $L/auswahl.txt
echo "Treiber: ${MODS:-keine}"; echo "Pakete: ${PAKETE:-keine}"
G=$(awk '$1=="GEMEINSAM"{print $2}' $L/auswahl.txt | head -8 | tr '\n' ' ')
[ -n "$G" ] && offen "gemeinsame Referenz-/Baudateien geaendert ($G...) - nur die ausgewaehlten Treiber wurden damit gebaut, nicht alle"
grep -q '^MUTANTEN' $L/auswahl.txt && offen "Mutanten-Laeufe (gegenversuch.yml): nur geprueft, ob die Patches passen, nicht ob sie rot werden"

# ---- Plattform-Schalter nur ueber vergleich/plattform_nachstellen.h
SCH='__APPLE__|ANDROID|__ANDROID__|KOBO|__linux__|__linux|__MACH__'
V=$( cd $B; { grep -rnE "^[[:space:]]*#[[:space:]]*(define|undef)[[:space:]]+($SCH)([^A-Za-z0-9_]|$)" vergleich ref --include='*.cpp' --include='*.hpp' --include='*.h' | grep -v '^vergleich/plattform_nachstellen\.h:'
  grep -nE "\-[DU] ?(__APPLE__|__ANDROID__|KOBO|__linux__)([^A-Za-z0-9_]|$)" vergleich/bau_*.sh; } | cut -c1-140 )
if [ -n "$V" ]; then
  if [ "${VORAB_SCHALTER_STRENG:-}" = 1 ] || git -C $HAUPT cat-file -e $MASTER:vergleich/plattform_nachstellen.h 2>/dev/null; then
    rot "Plattform-Schalter ausserhalb von plattform_nachstellen.h:"; echo "$V"
  else echo "WARNUNG (wird ROT, sobald plattform_nachstellen.h in master ist): Plattform-Schalter selbst gesetzt:"; echo "$V"; fi
fi

if [ -n "$MODS" ]; then
  # ---- Referenz wie in der CI: fester Commit + design_probe + Stand-Patches
  schritt "Referenz"
  OC=$(awk '$1=="OPENSOAR_COMMIT:"{print $2}' $B/.github/workflows/vergleich.yml)
  PATCHES=$(ls $B/vergleich/ci/opensoar_design_probe.patch $B/vergleich/ci/opensoar_*_stand.patch)
  RK=$( { echo $OC; for p in $PATCHES; do basename $p; cat $p; done; } | shasum | cut -c1-12)
  OS=$CACHE/ref_$RK
  if [ ! -f $OS.ok ]; then
    leeren $OS
    git -C $OPENSOAR archive $OC | tar -x -C $OS || ende "OpenSoar-Commit $OC nicht aus $OPENSOAR lesbar"
    for p in $PATCHES; do (cd $OS && patch -p1 -s -f -i $p) || { rot "Stand-Patch $(basename $p) passt nicht auf $OC"; exit 1; }; done
    touch $OS.ok
  fi
  DEP=$CACHE/deps; mkdir -p $DEP/src $DEP/UNIX/include $DEP/ANDROID/include
  # Kopfdateien einmal auf die schnelle Platte kopieren (Quelle liegt auf USB 2)
  for d in fmt-11.1.4/include boost_1_87_0/boost; do [ -f $DEP/src/$d.ok ] || { mkdir -p $DEP/src/$d && rsync -a $OPENSOAR/output/src/$d/ $DEP/src/$d/ && touch $DEP/src/$d.ok; } || ende "$d nicht kopierbar"; done
  cp $B/vergleich/ci/UNIX/include/MakeResource.hpp $DEP/UNIX/include/; cp $B/vergleich/ci/UNIX/include/MakeResource.hpp $DEP/ANDROID/include/
  grep -q 'for m in geo math2 profile route; do NOASSERT=1' $B/vergleich/bau_ref_mac.sh || rot "bau_ref_mac.sh: Nachbauzeile fuer geo/math2/profile/route geaendert - vorab.sh anpassen"

  # nur die ausgewaehlten Treiber im Pruefbaum lassen; bau_ref_mac.sh (wie CI) baut dann genau diese
  for f in $B/vergleich/drv_*.cpp; do m=$(basename $f .cpp); m=${m#drv_}; case " $MODS " in *" $m "*) ;; *) echo $f;; esac; done > $L/weg.txt
  mkdir -p $L/beiseite; leeren $L/beiseite
  while read -r f; do   # Treiber, die ein ausgewaehlter per #include braucht, bleiben als Quelle erhalten
    mv "$f" $L/beiseite/; done < $L/weg.txt
  nachholen=1; while [ $nachholen = 1 ]; do nachholen=0
    for inc in $(cat $B/vergleich/drv_*.cpp | grep -oE '#include "drv_\w+\.cpp"' | cut -d'"' -f2 | sort -u); do
      [ -f $B/vergleich/$inc ] || { [ -f $L/beiseite/$inc ] && { cp -p $L/beiseite/$inc $B/vergleich/; nachholen=1; } || { rot "#include $inc fehlt"; }; }; done; done

  bau_cpp() { # <plattform> <out>; Umgebung CXX/AR/EXTRA_FL ist gesetzt
    local key o log=$L/bau_$1.log
    key=$( { echo "$RK $1 ${EXTRA_FL:-} $($CXX --version | head -1)"; cd $B && sed -n '1,/ONLY_LIB/p' vergleich/bau_ref_mac.sh; cat ref/*.h ref/*.hpp 2>/dev/null; } | shasum | cut -c1-12)
    o=$CACHE/obj_$1_$key; export OSRC=$OS OSDEP=$DEP OBJ_DIR=$o OUT_DIR=$2; leeren $2
    # Schnellprobe (Sekunden): jeden Treiber nur uebersetzen, mit denselben Schaltern und Kopfpfaden - fehlende Koepfe sofort rot
    local W=$L/probe_$1; mkdir -p $W $o
    printf '#!/bin/bash\na=(); s=; for x in "$@"; do [ -n "$s" ] && { s=; continue; }; case "$x" in -o) s=1;; *.a|*.o|-l*|-static) ;; -c) ;; *) a+=("$x");; esac; done\ncase " $* " in *drv_*.cpp*) exec %s -fsyntax-only "${a[@]}";; esac\n' "$CXX" > $W/$(basename $CXX); chmod +x $W/$(basename $CXX)
    CXX=$W/$(basename $CXX) AR=true OBJ_DIR=$W/obj ONLY_DRV=1 $B/vergleich/bau_ref_mac.sh > $L/probe_$1.log 2>&1
    if grep -qE '(fatal )?error:' $L/probe_$1.log; then
      rot "$1: Treiber uebersetzt nicht (Protokoll $L/probe_$1.log)"; grep -E '(fatal )?error:' $L/probe_$1.log | sort -u | head -6 | sed "s|$CACHE/||g" | cut -c1-220
      unset OSRC OSDEP OBJ_DIR OUT_DIR; return 1
    fi
    # Bibliothek vorab in VORAB_PAR Teilen uebersetzen; der Lauf danach ist der unveraenderte CI-Weg und meldet Fehler
    sed 's|^while read f; do o=|i=0; while read f; do i=$((i+1)); [ $((i % PAR)) = $TEIL ] \|\| continue; o=|' $B/vergleich/bau_ref_mac.sh > $B/vergleich/.bau_teil.sh
    if grep -q 'TEIL' $B/vergleich/.bau_teil.sh; then
      mkdir -p $o; for t in $(seq 0 $((PAR-1))); do TEIL=$t PAR=$PAR ONLY_LIB=1 bash $B/vergleich/.bau_teil.sh >/dev/null 2>&1 & done; wait
    fi
    ONLY_DRV=1 $B/vergleich/bau_ref_mac.sh > $log 2>&1
    case " $MODS " in *" k2e_"*) $B/vergleich/bau_k2e.sh >> $log 2>&1 || echo "bau_k2e.sh FEHLER" >> $log;; esac
    case " $MODS " in *" k4_"*) $B/vergleich/bau_k4.sh >> $log 2>&1 || echo "bau_k4.sh FEHLER" >> $log;; esac
    for m in geo math2 profile route; do case " $MODS " in *" $m "*) NOASSERT=1 $B/vergleich/bau_drv.sh $m >> $log 2>&1 || echo "bau_drv $m FEHLER" >> $log;; esac; done
    grep -E 'FAIL|FEHLER' $log | grep -v 'FAIL: 0' | head -8 | cut -c1-400
    grep -qE 'FAIL: [1-9]|FEHLER' $log && rot "$1: C++-Referenzbau (Protokoll $log)"
    for m in $MODS; do [ -x $2/drv_$m ] || rot "$1: C++-Treiber drv_$m fehlt"; done
    unset OSRC OSDEP OBJ_DIR OUT_DIR
  }
  BINS=""; PA=""; for m in $MODS; do BINS="$BINS --bin drv_$m"; done
  for p in $(awk '$1=="MODUL"{print $3}' $L/auswahl.txt | sort -u); do PA="$PA -p $p"; done
  erw() { local e; e=$(awk -v m="$2" '$1==m{print $2}' $B/vergleich/ci/$1); echo ${e:-0}; }

  case " $PL " in *" android "*)
    schritt "Android: C++"
    NV=$(awk '$1=="NDK_VERSION:"{print $2}' $B/.github/workflows/android.yml)
    NDKB=$HOME/Library/Android/sdk/ndk/$NV/toolchains/llvm/prebuilt/darwin-x86_64/bin
    if [ ! -x $NDKB/llvm-ar ]; then rot "NDK $NV fehlt"; else
      export CXX=$NDKB/aarch64-linux-android30-clang++ AR=$NDKB/llvm-ar
      export EXTRA_FL="$(sed -nE 's/^ *export EXTRA_FL="(.*)"$/\1/p' $B/.github/workflows/android.yml | head -1)"
      [ -n "$EXTRA_FL" ] || rot "EXTRA_FL nicht in android.yml gefunden"
      # den Mac-Kopfordner gibt es auf dem Linux-Baurechner nicht
      sed -i '' 's| -isystem /opt/homebrew/include||' $B/vergleich/bau_ref_mac.sh $B/vergleich/bau_drv.sh $B/vergleich/bau_k2e.sh $B/vergleich/bau_k4.sh
      if bau_cpp android $L/ref_android; then
      unset EXTRA_FL
      schritt "Android: Rust"
      (cd $B && RUSTFLAGS="-C target-feature=+crt-static" CARGO_TARGET_AARCH64_LINUX_ANDROID_LINKER=$NDKB/aarch64-linux-android30-clang \
        cargo build --offline --release --quiet --target aarch64-linux-android --target-dir $CACHE/target_android $PA $BINS) > $L/cargo_android.log 2>&1 || { rot "Android: Rust-Bau"; grep -A5 '^error' $L/cargo_android.log | head -15; }
      schritt "Android: Vergleich (Docker linux/arm64, statisch)"
      leeren $L/rs_android; for m in $MODS; do cp $CACHE/target_android/aarch64-linux-android/release/drv_$m $L/rs_android/ 2>/dev/null; done
      mkdir -p $L/erg; leeren $L/erg
      docker run --rm -i -v $L:$L -e REF_DIR=$L/ref_android -e RS_DIR=$L/rs_android -e VGL_TMP=/tmp -e ERG_DIR=$L/erg -e NMEA_ANDROID=1 -e PYTHONDONTWRITEBYTECODE=1 \
        osrs-ci bash -c 'for m in '"$MODS"'; do '"$B"'/vergleich/ci/android_modul.sh $m '"$N"' | grep -v "^FELDER" | head -8 | cut -c1-250; done' > $L/vgl_android.log 2>&1
      sed 's/^/android /' $L/vgl_android.log
      for m in $MODS; do st=$(cut -d'|' -f5 $L/erg/$m.txt 2>/dev/null); [ "$st" = ok ] || rot "android $m: ${st:-kein Ergebnis} $(cut -d'|' -f3 $L/erg/$m.txt 2>/dev/null) Abweichungen"; done
      fi; unset EXTRA_FL
      offen "Android-C++ und -Rust werden hier mit dem NDK fuer macOS gebaut (CI: Linux-x86_64-Rechner, Gross-/Kleinschreibung der Pfade zaehlt dort); Lauf in Docker auf Apple-arm64 statt ubuntu-24.04-arm"
    fi;;
  *) offen "Plattform Android abgewaehlt";; esac

  case " $PL " in *" mac "*)
    schritt "Mac: C++"; for f in bau_ref_mac.sh bau_drv.sh bau_k2e.sh bau_k4.sh; do cp -p $L/neu/vergleich/$f $B/vergleich/$f; done; CXX=clang++; AR=ar; unset EXTRA_FL; export CXX AR
    if bau_cpp mac $L/ref_mac; then
    schritt "Mac: Rust"
    (cd $B && cargo build --offline --release --quiet --target-dir $CACHE/target_mac $PA $BINS) > $L/cargo_mac.log 2>&1 || { rot "Mac: Rust-Bau"; grep -A5 '^error' $L/cargo_mac.log | head -15; }
    schritt "Mac: Vergleich"
    for m in $MODS; do
      e=$(erw erwartet.txt $m); n=$N; [ "$e" != 0 ] && n=2000
      REF_DIR=$L/ref_mac RS_DIR=$CACHE/target_mac/release VGL_TMP=$TMPDIR $B/vergleich/vergleich.sh $m $n > $L/vgl_mac_$m.log 2>&1
      z=$(grep SUMME $L/vgl_mac_$m.log | tail -1 | grep -oE '[0-9]+' | head -1)
      if [ "$z" = "$e" ]; then echo "mac $m: SUMME $z"; else rot "mac $m: SUMME ${z:-fehlt} (erwartet $e)"; grep -A2 '^ABWEICHUNG' $L/vgl_mac_$m.log | head -6 | cut -c1-250; fi
    done
    fi
    offen "Mac-CI laeuft auf macos-15 mit anderem Apple clang/SDK als hier";;
  *) offen "Plattform Mac abgewaehlt";; esac
else
  offen "kein Vergleichstreiber geaendert - keine C++-Referenz gebaut"
fi

# ---- Linux (rust.yml): Bauen, Testen, Clippy der geaenderten Pakete mit der festgelegten Rust-Version
case " $PL " in *" linux "*)
  if [ -n "$PAKETE" ]; then
    schritt "Linux: Rust bauen, testen, clippy"
    TC=$(sed -nE 's/^channel *= *"(.*)"/\1/p' $B/rust-toolchain.toml); IMG=osrs-vorab:$TC
    docker image inspect $IMG >/dev/null 2>&1 || printf 'FROM osrs-ci\nRUN rustup toolchain install %s --profile minimal --component clippy\n' "$TC" | docker build -q -t $IMG - >/dev/null || rot "Docker-Image $IMG nicht baubar"
    PA=""; for p in $PAKETE; do PA="$PA -p $p"; done
    docker run --rm -v $B:$B:ro -v $CACHE/target_linux:/ziel -v $HOME/.cargo/registry:/root/.cargo/registry -w $B -e CARGO_TARGET_DIR=/ziel -e CARGO_BUILD_JOBS=2 $IMG \
      bash -c "cargo test --offline --release $PA 2>&1 && cargo clippy --offline $PA --all-targets -- -D warnings 2>&1" > $L/linux.log 2>&1 \
      && echo "linux: test + clippy gruen" || { rot "Linux: test/clippy (Protokoll $L/linux.log)"; grep -E -A5 '^(error|failures)|panicked' $L/linux.log | head -20; }
    offen "Linux-CI laeuft auf x86_64 (hier arm64); abhaengige, nicht geaenderte Pakete nicht getestet"
  fi;;
*) offen "Plattform Linux abgewaehlt";; esac
offen "uebrige Module (die CI vergleicht alle mit 2000 Faellen, hier nur geaenderte mit $N); bench.yml, CircleCI- und GitLab-Konfiguration"
echo "$UNGEPRUEFT"
D=$(( $(date +%s)-T0 ))
[ $ROT = 0 ] && { echo "VORAB GRUEN ${SHA:0:8} (${D} s)"; exit 0; }
echo "VORAB ROT ${SHA:0:8}: $ROT Befunde (${D} s)"; exit 1
