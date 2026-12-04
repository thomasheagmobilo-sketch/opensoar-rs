#!/bin/bash
# MASSGEBLICHER Differenztest auf der Zielplattform: Android-C++-Referenz (NDK-clang, libc++, bionic-libm,
# Original-.cpp, -ffp-contract=off) gegen Rust (aarch64-linux-android), ausgeführt per adb auf dem Poco F5.
# Aufruf: vergleich/pruefe_android.sh [anzahl=500]   Umgebung: ADB_SERIAL, MODS
[ "$POCO_SPERRE" = gehalten ] || { echo "FEHLER: Poco nur über /Volumes/Arbeit/bau/poco_mit_sperre.sh (gemeinsame Gerätesperre)" >&2; exit 3; }
set -e; trap 'echo "ABBRUCH pruefe_android: Modul ${m:-vor Schleife}, Zeile $LINENO, rc $?" >&2' ERR; R=$(cd "$(dirname "$0")/.." && pwd); N=${1:-500}
NDK=${NDK:-$HOME/Library/Android/sdk/ndk/28.2.13676358/toolchains/llvm/prebuilt/darwin-x86_64/bin}
ADB="$HOME/Library/Android/sdk/platform-tools/adb ${ADB_SERIAL:+-s $ADB_SERIAL}"
W=$(mktemp -d ${VGL_TMP:-/Volumes/Arbeit/bau/tmp}/vgl.XXXXXX); trap 'rm -rf "$W"' EXIT; D=/data/local/tmp/osrs; M="${MODS:-$(ls $R/vergleich/gen_*.py | sed 's|.*/gen_||;s|\.py||' | tr '\n' ' ')}"
# andr1 03.12.: Original hat nicht initialisierte GlideResult/time_elapsed (GlideResult.cpp:9-22, TaskMinTarget.cpp:14); Android-Stapel liefert je Stufe andere Reste, Rust nimmt 0 -> Referenz mit Null-Vorbelegung (Klasse C, berichte/andr1.md)
EXTRA_FL="-DANDROID -ftrivial-auto-var-init=zero" CXX="$NDK/aarch64-linux-android30-clang++" AR=$NDK/llvm-ar OBJ_DIR=$R/ref/objt_android_zi OUT_DIR=$R/ref/android \
  $R/vergleich/bau_ref_mac.sh | grep -E "FAIL: [1-9]|FEHLER" || true
(cd $R && CARGO_TARGET_AARCH64_LINUX_ANDROID_LINKER=$NDK/aarch64-linux-android30-clang cargo build -q --release --target aarch64-linux-android --bins)
$ADB shell mkdir -p $D/c $D/r
cd $R/vergleich; summe=0
for m in $M; do
  NMEA_ANDROID=1 python3 gen_$m.py $N > $W/ein.txt
  $ADB push $W/ein.txt $D/ein_$m.txt >/dev/null 2>&1; $ADB push $R/ref/android/drv_$m $D/c/ >/dev/null 2>&1
  $ADB push $R/target/aarch64-linux-android/release/drv_$m $D/r/ >/dev/null 2>&1
  $ADB shell "mkdir -p $D/t; export OSRS_TMP=$D/t; chmod 755 $D/c/drv_$m $D/r/drv_$m; $D/c/drv_$m < $D/ein_$m.txt > $D/c/aus_$m.txt; echo C-rc=\$? >&2; $D/r/drv_$m < $D/ein_$m.txt > $D/r/aus_$m.txt" 2>$W/rc.txt
  $ADB pull $D/c/aus_$m.txt $W/c.txt >/dev/null 2>&1; $ADB pull $D/r/aus_$m.txt $W/r.txt >/dev/null 2>&1
  n=$(paste -d'\t' $W/ein.txt $W/c.txt $W/r.txt | awk -F'\t' '$2!=$3' | wc -l | tr -d ' ')
  paste -d'\t' $W/ein.txt $W/c.txt $W/r.txt | awk -F'\t' '$2!=$3' > ${VGL_TMP:-/Volumes/Arbeit/bau/tmp}/android_diff_$m.txt
  echo "$m: Zeilen $(wc -l <$W/ein.txt|tr -d ' ')/$(wc -l <$W/c.txt|tr -d ' ')/$(wc -l <$W/r.txt|tr -d ' ') $(tr -d '\r' <$W/rc.txt) Abweichungen $n"
  summe=$((summe+n))
done
echo "ANDROID SUMME Abweichungen: $summe"; rm -rf $W
