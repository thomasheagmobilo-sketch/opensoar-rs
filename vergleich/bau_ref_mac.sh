#!/bin/bash
# Mac-Referenzbau (Apple clang, Apple libm): alle Original-.cpp in ref/libref.a, dann jeden vergleich/drv_*.cpp dagegen linken.
# Quelle nur lesen: /Volumes/XCSoarCS/OpenSoar/src (Stand 682414863d, entspricht ~/opensoar-ng auf dem Pi).
set -u
R=$(cd "$(dirname "$0")/.." && pwd); OSRC=${OSRC:-/Volumes/XCSoarCS/OpenSoar}; S=$OSRC/src; OSDEP=${OSDEP:-$OSRC/output}; O=${OBJ_DIR:-$R/ref/objt_mac}; OUT=${OUT_DIR:-$R/ref}; mkdir -p $O $OUT
CXX=${CXX:-clang++}; AR=${AR:-ar}; case "${EXTRA_FL:-}" in *ANDROID*) TOPO_OUT=ANDROID;; esac
FL="-std=c++20 -O2 -ffp-contract=off -ftrivial-auto-var-init=zero -w -DUSE_MEMORY_CANVAS -DHAVE_POSIX -DFMT_HEADER_ONLY -I$R/ref -I$S -I$S/Engine -I$S/Math -I$OSDEP/src/fmt-11.1.4/include -I$OSDEP/src/boost_1_87_0 -isystem /opt/homebrew/include ${EXTRA_FL:-}"
# -ftrivial-auto-var-init=zero: wie pruefe_android.sh (andr1, 03.12.). Das Original liest nicht initialisierten Stapel (GlideResult.hpp:96 time_elapsed, TaskMinTarget.hpp:26 res); lokal zufaellig 0, auf GitHub macos-15 nicht -> engine_task taskmgr2 6 Abweichungen (04.12.)
{ ls $S/Math/*.cpp $S/Geo/*.cpp $S/Geo/*/*.cpp $S/time/*.cpp $S/time/Convert.cxx $S/Units/*.cpp $S/Atmosphere/*.cpp $S/Rough/*.cpp 2>/dev/null
  for f in Parser Polar Shape PolarStore; do echo $S/Polar/$f.cpp; done
  ls $S/Engine/GlideSolvers/*.cpp $S/Engine/Navigation/*.cpp $S/Engine/ThermalBand/*.cpp $S/Engine/Util/*.cpp $S/Engine/PathSolvers/*.cpp 2>/dev/null
  sed "s|^|$S/|" $R/ref/engine_task_srcs.txt; echo $S/util/StringUtil.cpp; } | sort -u > $O/liste.txt
command -v md5 >/dev/null && HASHCMD="md5 -q" || HASHCMD=md5sum   # CI (Linux): md5sum statt macOS-md5
HS=$(cat $(find $R/ref/time $R/ref/vt $R/ref/noassert $R/ref/zip_stub $R/ref/terrain_stub $R/ref/k1_terrain_stub -type f 2>/dev/null | sort) 2>/dev/null | $HASHCMD)   # 02.12.: Ersatz-Kopfdateien im Stempel, sonst bleiben alte Objekte (vlimi 31169 Abw. durch Port.o ohne Uhr-Attrappe)
fail=0
while read f; do o=$O/$(echo ${f#$S/} | tr '/' '_').o; FLO=$FL; case "$f:$CXX" in */UnitsGlue.cpp:*android*|*/LocalPath.cpp:*android*|*/system/FileUtil.cpp:*android*) FLO=${FL/-DANDROID/};; *android*) ;; esac   # UnitsGlue: Android-Zweig fragt Gerätesprache per JNI (keine JVM im Prüftreiber)   # TaskBestMc: kein -O0 mehr; Abweichung kam von [[gnu::pure]] an find_zero, Rust bildet das -O2-Verhalten nach (30.11.)
  case "$f" in */Device/*) FLO="-I$R/ref/vt $FLO";; esac
  case "$f" in */json/*) FLO="$FLO -DBOOST_JSON_STANDALONE";; esac   # k2d: Boost.JSON wie libjson.mk
  case "$f" in */Task/PolylineDecoder.cpp|*/Task/XCTrackTask*.cpp) FLO="$FLO -include $R/ref/k2d_fast32.h";; esac   # k2d: int_fast32_t = int64_t wie Android arm64 (Apple: int32_t)
  case "$f" in */Device/Driver/EW.cpp) FLO="$FLO -funsigned-char";; esac   # w8d: EW.cpp druckt IDString[i] (char) mit %02X; Android arm64 hat unsigned char, Apple arm64 signed -> Mac-Bau wie Android   # w8c: virtuelle Uhr (ref/vt/time/TimeoutClock.hpp) fuer alle Geraete-Quellen
  case "$f" in */Engine/Route/*.cpp|*/Engine/Task/AbstractTask.cpp|*/Device/Driver/*|*/Device/Driver.cpp|*/Engine/Task/Unordered/*.cpp|*/Math/Filter.cpp|*/Math/Angle.cpp|*/Math/KalmanFilter1d.cpp) FLO="$FLO -I$R/ref/noassert";; esac   # Release wie Android: assert(!force_full_update) in AbstractTask::Update feuert sonst bei AbortTask. NDEBUG ginge nicht (Layout-Unterschied, ODR), darum assert.h-Ersatz (30.11.)
  case "$f" in */Engine/Task/Ordered/*.cpp|*/Engine/Task/Points/*.cpp) FLO="$FLO -I$R/ref/noassert";; esac   # w24: Release wie Android (assert(search_min.IsValid()) in SampledTaskPoint::GetLocationMin feuert bei Punkt ohne UpdateOZ, Rust liest den Vorgabewert)
  case "$f" in */Geo/Flat/FlatProjection.cpp) FLO="$FLO -I$R/ref/noassert";; esac   # k17: Release wie Android (assert(IsValid()) in ProjectInteger feuert bei degenerierter Projektion: Luftraeume am Pol/aufeinander)
  case "$f" in $S/FLARM/*|$S/Profile/FlarmProfile.cpp) FLO="$FLO -I$R/ref/noassert";; esac   # k5: Release wie Android (assert in Computer/NameDatabase/ColorDatabase feuert sonst bei Pflichtfaellen)
  case "$f" in $S/Computer/*|$S/NMEA/Derived.cpp|$S/NMEA/ThermalLocator.cpp) FLO="$FLO -I$R/ref/noassert";; esac   # k1: Release wie Android (StateClock/FlyingComputer/Wind-Asserts feuern bei Pflichtfaellen wie Zeitsprung rueckwaerts)
  case "$f" in */Terrain/*.cpp) FLO="$FLO -I$S/Terrain";; esac   # w9a: jasper-Kopf <jasper/jas_seq.h> aus Terrain/
  case "$f" in */Terrain/HeightMatrix.cpp) FLO="$FLO -DENABLE_OPENGL";; esac   # w9a: Variante mit GeoBounds statt WindowProjection
  case "$f" in */Waypoint/WaypointReader.cpp) FLO="-I$R/ref/zip_stub $FLO";; esac   # k2b: zzip-Kopf-Stuetze (ReadWaypointFile mit Zip-Verzeichnis wird nicht getestet)
  case "$f" in */Waypoint/Factory.cpp) FLO="-I$R/ref/terrain_stub $FLO";; esac   # k2b: synthetisches Gelaende statt Rasterdatei
  case "$f" in */Waypoint/*.cpp|*/io/BufferedCsvReader.cpp|*/io/StringConverter.cpp) FLO="$FLO -funsigned-char";; esac   # k2b: Android arm64 = unsigned char, Apple signed (wie EW.cpp)
  case "$f" in */Terrain/WorldFile.cpp) FLO="-I$R/ref/zip_stub $FLO";; esac   # w9a: Speicherleser statt zzip
  case "$f" in */Profile/PathValue.cpp|*/system/FileUtil.cpp|*/LocalPath.cpp) FLO="$FLO -I$S/unix";; esac   # w9p: <windef.h> (MAX_PATH 4096) liegt in src/unix
  case "$f" in */Weather/Rasp/RaspStore.cpp) FLO="-I$R/ref/zip_stub $FLO -I$S/unix";; esac   # w9w: Zip-Verzeichnis aus Namensliste statt zzip, <windef.h> (MAX_PATH)
  case "$f" in */Weather/Rasp/RaspStyle.cpp) FLO="$FLO -I$S/Terrain";; esac   # w9w: Terrain/RasterRenderer.hpp
  case "$f" in */Engine/Airspace/AirspacesTerrain.cpp) FLO="-I$R/ref/terrain_stub $FLO";; esac   # w5.2: synthetisches Gelaende statt Rasterdatei (ref/terrain_stub)
  case "$f" in */Topography/*) FLO="-I$R/ref/zip_stub $FLO -I$S/Topography -I$S/unix -I$OSDEP/${TOPO_OUT:-UNIX}/include";; esac   # w9t: windef.h, zzip-Stuetze, MakeResource.hpp
  case "$f" in */Topography/Index.cpp) FLG="$FLO -DENABLE_OPENGL -DParseTopographyIndexLine=ParseTopographyIndexLine_GL"; og=$O/Topography_Index_GL.cpp.o; [ -f $og ] || $CXX $FLG -c $f -o $og 2>$O/fehler.txt || echo "FAIL Index_GL";; esac   # w9t: zweite Variante (OpenGL-Zweig)
  case "$f" in *.c) CC=${CXX/clang++/clang}; FLC=$(echo "$FLO" | sed 's/-std=c++20//'); st="$CC $FLC $f $HS"; [ -f $o ] && [ $f -nt $o ] && rm -f $o; [ -f $o ] && [ "$(cat $o.fl 2>/dev/null)" = "$st" ] || { rm -f $o; echo "$st" > $o.fl; } ; [ -f $o ] || $CC $FLC -c $f -o $o 2>$O/fehler.txt || { echo "FAIL ${f#$S/}: $(grep -m1 error $O/fehler.txt)"; fail=$((fail+1)); }; continue;; esac
  src=$f; case "$f:$CXX" in */LocalPath.cpp:*android*) ;; */LocalPath.cpp:*) src=$R/ref/LocalPath_mac.cpp; sed -e '/^#import <Foundation/d' -e 's/^    id fileManager = .*$//' -e '/^      \[fileManager createDirectory/d' $f > $src;; esac   # w9p Mac: Objective-C-Zweig (Apple, Verzeichnis anlegen) ist in C++ nicht uebersetzbar; Android baut das Original unveraendert
  st="$CXX $FLO $src $HS"; [ -f $o ] && [ $f -nt $o ] && rm -f $o; [ -f $o ] && [ "$(cat $o.fl 2>/dev/null)" = "$st" ] || { rm -f $o; echo "$st" > $o.fl; } ; [ -f $o ] || $CXX $FLO -c $src -o $o 2>$O/fehler.txt || { echo "FAIL ${f#$S/}: $(grep -m1 error $O/fehler.txt)"; fail=$((fail+1)); }; done < $O/liste.txt   # Flag-Stempel $o.fl: Neubau, sobald Flags/Quelle sich ändern (01.12., Angle.o-Fall)
[ -f $O/egm.o ] || $CXX $FL -c $R/ref/egm96s_dem.cpp -o $O/egm.o
$CXX $FL -c $R/ref/mac_stubs.cpp -o $O/stubs.o
rm -f $O/libref_mac.a; $AR rcs $O/libref_mac.a $(ls $O/*.o | grep -v -e '/egm.o$' -e '/stubs.o$')
echo "Objekte: $(ls $O/*.o | wc -l | tr -d ' '), FAIL: $fail"
[ -n "${ONLY_LIB:-}" ] && exit 0   # k1: nur die Bibliothek bauen, Treiber einzeln mit bau_drv.sh
for d in $R/vergleich/drv_*.cpp; do n=$(basename $d .cpp); case $n in ${NUR:-drv_*}) ;; *) continue;; esac   # NUR: Auswahl fuer lokale Nachpruefung
  case $n in drv_k2e_*|drv_k4_*) continue;; esac   # k2e/k4: eigene Bibliotheken libk2e.a/libk4.a, Bau durch bau_k2e.sh/bau_k4.sh
  [ $n = drv_engine_task -o $n = drv_factory ] && extra=$R/ref/egm_stub.cpp || extra=$O/egm.o   # engine_task wie auf dem Pi mit EGM-Stummel
  FLD=$FL; case $n in drv_devdrv|drv_devdrv2|drv_devdrv3|drv_devdrv4|drv_devdrv5|drv_devdrv6|drv_devdrv7|drv_devdrv8|drv_devdrv9|drv_devdrv10|drv_vlimi) FLD="-I$R/ref/vt $FL";; esac; [ $n = drv_contest -o $n = drv_engine_task -o $n = drv_factory -o $n = drv_devdrv2 -o $n = drv_devdrv9 -o $n = drv_k2_xml -o $n = drv_k2c_luftraum ] && FLD="$FLD -fno-access-control"; [ $n = drv_devdrv10 ] && FLD="-I$R/ref/fv_stub $FLD"; [ $n = drv_route ] && FLD="$FL -I$S/Terrain"   # jasper: gleicher Kopf wie die Bibliothek (JAS_ENABLE_32BIT aus src/Terrain/jasper/jas_config.h), sonst jas_seqent_t 64 Bit auf Android (int_fast32_t) und RasterTile::CopyFrom liest 32 Bit (02.12.)
  [ $n = drv_engine_task -o $n = drv_factory ] && FLD="-I$R/ref/noassert $FLD"   # w24: wie die Task-Quellen (Header-Inline-Instanzen)
  [ $n = drv_reach ] && FLD="-I$R/ref/noassert $FL -I$S/Terrain"   # tempo5: wie bau_drv.sh reach
  [ $n = drv_wege ] && FLD="-I$R/ref/noassert $FL -I$S/Terrain"   # wege1: wie bau_drv.sh wege
  [ $n = drv_reward ] && FLD="-I$R/ref/noassert $FL -fno-access-control -I$S/Terrain"   # w12: wie bau_drv.sh reward
  [ $n = drv_terrain ] && FLD="$FL -fno-access-control -I$S/Terrain -I$R/ref/zip_stub"; [ $n = drv_topo ] && FLD="-I$R/ref/zip_stub $FL -fno-access-control -I$S/Topography -I$S/unix -I$OSDEP/${TOPO_OUT:-UNIX}/include"   # drv_contest liest private Member der Solver
  [ $n = drv_weather ] && FLD="-I$R/ref/zip_stub $FL -I$S/Terrain -I$S/unix"   # w9w: Namenslisten-Zip, Stil-Tabellen
  [ $n = drv_k2b_wp ] && FLD="-I$R/ref/terrain_stub $FL -funsigned-char"   # k2b (k2e: echtes zzip, kein zip_stub)
  case $n in drv_k2d_*) FLD="$FLD -fno-access-control -include $R/ref/k2d_fast32.h";; esac   # k2d: Task-Dateileser (private Member ggf. lesen)
  case $n in drv_k16_*) FLD="$FLD -fno-access-control -include $R/ref/k2d_fast32.h -I$S/unix";; esac   # k16: wie bau_drv.sh (Task-Schreiber/-Verwaltung direkt im Treiber; windef.h aus unix/)
  [ $n = drv_basis_core ] && FLD="-I$S $FL -fno-access-control"   # 02.12.: prueft die ECHTE TimeoutClock (Original vor ref/time-Attrappe), Zugriff auf PeriodClock::last
  case $n in drv_k5_*) FLD="-I$R/ref/noassert $FL -fno-access-control";; esac   # k5: FLARM-Treiber (private Member lesen, assert aus)
  case $n in drv_k8_*) FLD="-I$R/ref/noassert $FL -fno-access-control -funsigned-char -I$S/unix";; esac   # k8: Audio-/TeamCode-/Plane-Quellen direkt im Treiber; unsigned char wie Android arm64; tchar.h aus unix/
  case $n in drv_k11_*) FLD="-I$R/ref/k11_stub -I$R/ref/noassert $FL -fno-access-control -funsigned-char -I$S/unix";; esac   # k11: Computer-Quellen (BasicComputer/ConditionMonitor/Stats/Log/Warning) direkt im Treiber, Message/Input/Logger als Aufzeichnung (ref/k11_stub)
  case $n in drv_k19_*) FLD="-I$R/ref/k19_stub -I$R/ref/noassert $FL -fno-access-control -funsigned-char -I$S/unix -I$S/Terrain";; esac   # k19: wie bau_drv.sh
  case $n in drv_k22_*) FLD="-I$R/ref/k22_stub -I$R/ref/vt -I$R/ref/noassert $FL -fno-access-control -funsigned-char -I$S/unix"; [ $n = drv_k22_cport ] && FLD="-I$R/ref/k22c_stub $FLD";; esac   # k22: wie bau_drv.sh
  case $n in drv_k3_*) FLD="-I$R/ref/k3_stub -I$R/ref/noassert $FL -fno-access-control -funsigned-char";; esac   # k3: Replay-Quellen direkt im Treiber (ref/k3_stub: Uhr, Timer, Blackboard), unsigned char wie Android arm64
  case $n in drv_k7_*) FLD="-I$R/ref/k7_stub -I$R/ref/noassert $FL -fno-access-control -funsigned-char";; esac   # k7: Tracking-Quellen direkt im Treiber, Netz/Ereignisse aus ref/k7_stub; unsigned char wie Android arm64
  case $n in drv_k1_*|drv_karte1_*) FLD="-I$R/ref/noassert $FL -fno-access-control";; esac   # k1
  case $n in drv_karte2_*|drv_karte3_*|drv_karte4_*) FLD="-I$R/ref/rec -I$R/ref/noassert ${FL/-DUSE_MEMORY_CANVAS/-DENABLE_OPENGL} -fno-access-control";; esac   # karte2: Aufzeichnungs-Canvas (ref/rec) statt Memory-Canvas; Quellen direkt im Treiber
  case $n in drv_karte4_*) FLD="-I$R/ref/karte4_stub $FLD";; esac   # karte4: Resources.hpp (+MAPSCALE) und MapLook-Stummel (+Kompass) vor ref/rec
  case $n in drv_k10_*) FLD="-I$R/ref/k10_stub -I$R/ref/k1_terrain_stub -I$R/ref/rec -I$R/ref/noassert ${FL/-DUSE_MEMORY_CANVAS/-DENABLE_OPENGL} -fno-access-control -funsigned-char -fwrapv -fno-vectorize -fno-slp-vectorize";; esac   # k10: Kreuzschnitt-Quellen direkt im Treiber, Aufzeichnungs-Canvas, Testkarte statt RasterTerrain, Resources aus ref/k10_stub; unsigned char wie Android arm64
  case $n in drv_k6_*) FLD="$FL -fno-access-control -funsigned-char";; esac   # k6: Formatter/Units, unsigned char wie Android arm64, Asserts wie im Original aktiv (nur gueltige Eingaben)
  [ $n = drv_k1_flug ] && FLD="-I$R/ref/k1_terrain_stub $FLD"   # k1c: Testkarte statt RasterTerrain (ThermalBase.cpp im Treiber), wie bau_drv.sh
  case $n in drv_k9_*) FLD="-I$R/ref/k9_stub -I$R/ref/noassert $FL -fno-access-control -funsigned-char";; esac   # k9: Operation/Monitor-Quellen direkt im Treiber (ref/k9_stub: Uhr, Timer, UI-Attrappen), unsigned char wie Android arm64
  case $n in drv_k12_*) FLD="-I$R/ref/k12_stub -I$R/ref/noassert $FL -fno-access-control -funsigned-char";; esac   # k12: wie bau_drv.sh
  case $n in drv_k14_*) FLD="-I$R/ref/vt -I$R/ref/noassert $FL -fno-access-control -funsigned-char -I$R/vergleich"; [ $n = drv_k14_md ] && { mkdir -p $R/ref/k14_md_stub; cp -p $S/Device/MultipleDevices.cpp $S/Device/MultipleDevices.hpp $R/ref/k14_md_stub/; FLD="-I$R/ref/k14_md_stub -I$S/Device $FLD"; };; esac   # k14: wie bau_drv.sh (virtuelle Uhr ref/vt, Skript-Port k14_harness.hpp, md: wortgleiche Kopie + Attrappen)
  case $n in drv_k18_*) FLD="-I$R/ref/noassert $FL -fno-access-control -funsigned-char -I$S/unix";; esac   # k18: wie bau_drv.sh
  [ $n = drv_k18_units ] && FLD="-I$R/ref/noassert $FL -fno-access-control -funsigned-char"
  [ $n = drv_k18_monitor ] && FLD="-I$R/ref/k9_stub -I$R/ref/noassert $FL -fno-access-control -funsigned-char"
  case $n in drv_k13_*) FLD="-I$R/ref/k13_stub -I$R/ref/noassert $FL -fno-access-control -funsigned-char -I$S/unix -I$S/Terrain";; esac   # k13: wie bau_drv.sh (jasper-Kopf aus Terrain/, tchar.h aus unix/)
  case $n in drv_k17_*) FLD="-I$R/ref/k13_stub -I$R/ref/noassert $FL -fno-access-control -funsigned-char -I$S/unix -I$S/Terrain";; esac   # k17: wie bau_drv.sh
  case $n in drv_w27_*) FLD="-I$R/ref/k13_stub -I$R/ref/noassert $FL -fno-access-control -funsigned-char -I$S/unix -I$S/Terrain";; esac   # w27: wie bau_drv.sh
  [ $n = drv_k17_wp ] && FLD="-I$R/ref/terrain_stub $FL -funsigned-char"   # k17: wie k2b_wp
  case $n in drv_k20_*) FLD="-I$R/ref/k20_stub -I$R/ref/noassert $FL -fno-access-control -funsigned-char -I$S/unix";; esac   # k20: wie bau_drv.sh
  case $n in drv_k21_*) "$R/vergleich/k21_erzeuge.sh"; FLD="-I$R/ref/k21_gen -I$R/ref/noassert $FL -fno-access-control -funsigned-char -I$S/unix";; esac   # k21: wie bau_drv.sh
  case $n in drv_k24_*) FLD="-I$R/ref/k24_stub -I$R/ref/noassert $FL -fno-access-control -funsigned-char -I$S/unix";; esac   # k24: MOFile/Table/Repository/Gesten/Ballast/Markers direkt im Treiber; PeriodClock mit virtueller Uhr aus ref/k24_stub   # k24: aus bau_drv.sh übertragen
  case $n in drv_k27_input|drv_k27_taskobs) "$R/vergleich/k27_erzeuge.sh"; FLD="-I$R/ref/k27_in_stub -I$R/ref/k21_gen -I$R/ref/k27_stub -I$R/ref/noassert $FL -fno-access-control -funsigned-char -I$S/unix";; drv_k27_*) FLD="-I$R/ref/k27_stub -I$R/ref/noassert $FL -fno-access-control -funsigned-char -I$S/unix";; esac   # k27: Blackboard/Input-Events; Uhr/Timer/Meldungen als Attrappen aus ref/k27_stub   # aus bau_drv.sh übertragen
  case $n in drv_k27b_*) FLD="-I$R/ref/k27b_stub -I$R/ref/noassert $FL -fno-access-control -funsigned-char -I$S/unix";; esac   # k27b: InputEventsTask/Settings/Airspace direkt im Treiber, Aussenwelt als Aufzeichnung
  case $n in drv_k27c_*) FLD="-I$R/ref/k27c_stub -I$R/ref/noassert $FL -fno-access-control -funsigned-char -I$S/unix"; [ "$OSRC" -ef /Volumes/XCSoarCS/OpenSoar ] && { echo "$n uebersprungen: nur gegen den Referenzstand (OSRC) bauen"; continue; };; esac   # k27c: InputEventsMap direkt im Treiber
  [ $n = drv_k24_misc ] && for f in BallastDumpManager.cpp BallastDumpManager.hpp; do cmp -s "$S/$f" "$R/ref/k24_stub/$f" || { echo "k24: $f weicht vom Original ab (ref/k24_stub neu kopieren)"; echo "$n FEHLER: Stub-Kopie veraltet"; }; done   # byte-gleiche Kopien: "time/PeriodClock.hpp" wird sonst relativ zu src/ aufgeloest (echte Uhr)   # k24: aus bau_drv.sh übertragen
  [ $n = drv_k25_console ] && FLD="-I$R/ref/k9_stub -I$R/ref/noassert $FL -fno-access-control -funsigned-char"   # k25: Console-Umgebung, ::Sleep aus k9_stub   # k25: aus bau_drv.sh übertragen
  case $n in drv_k25_menu|drv_k25_menu_nohttp|drv_k25_menudata) FLD="-I$R/ref/k25_stub -I$R/ref/k23_stub -I$R/ref/noassert $FL -fno-access-control -funsigned-char -I$S/unix";; esac   # k25: ExpandMacros direkt im Treiber (Stubs aus ref/k25_stub)   # k25: aus bau_drv.sh übertragen
  case $n in drv_k23_*|drv_k25_terrain) FLD="-I$R/ref/k23_stub -I$R/ref/noassert $FL -fno-access-control -funsigned-char -I$S/unix";; esac   # k23: InfoBoxes-Quellen direkt im Treiber (Stubs aus ref/k23_stub)   # k25: aus bau_drv.sh übertragen
  case $n in drv_k26_*) FLD="-I$R/ref/k26_stub -I$R/ref/noassert $FL -fno-access-control -funsigned-char -I$S/unix";; esac   # k26: InfoBox-Layout/Settings direkt im Treiber (Stubs aus ref/k26_stub)   # k26: aus bau_drv.sh übertragen
  [ $n = drv_k26_pages ] && cp -p $S/PageActions.cpp $R/ref/k26_stub/   # k26: wortgleiche Kopie, damit "Interface.hpp" usw. die Attrappen treffen   # k26: aus bau_drv.sh übertragen
  [ $n = drv_w27_ptm ] && { $CXX $FL -DNDEBUG -c $S/Geo/Flat/FlatEllipse.cpp -o $O/FlatEllipse_nd.o; extra="${extra:-} $O/FlatEllipse_nd.o"; }   # w27: Android-Release, assert(a*a >= c*c) feuert bei Ziel auf der Fokuslinie (Rundung)
  [ $n = drv_vlimi ] && for q in BrokenTime BrokenDateTime; do $CXX $FL -DNDEBUG -c $S/time/$q.cpp -o $O/${q}_nd.o; extra="${extra:-} $O/${q}_nd.o"; done   # w32: wie bau_drv.sh
  rm -f $OUT/$n   # 02.12.: kein Weitervergleichen gegen ein altes Binaer, wenn der Bau scheitert (basis_core lief so seit w8b gegen Stand 01.12.)
  $CXX $FLD $d $extra $O/stubs.o $O/libref_mac.a -o $OUT/$n 2>$O/link_$n.txt && echo "$n gebaut" || echo "$n FEHLER: $(grep -m2 -E 'error|\"' $O/link_$n.txt | tr '\n' ' ')"
done
# k2e: libk2e.a und drv_k2e_* mit derselben Umgebung (CXX, AR, EXTRA_FL, OBJ_DIR, OUT_DIR) wie die Bibliothek oben; Fehler sind hier sichtbar, nicht still (Android-CI 06.12.)
[ -n "${ONLY_DRV:-}" ] || "$R/vergleich/bau_k2e.sh" || echo "bau_k2e.sh FEHLER (Rueckgabe $?)"
# k4 (src/Logger): libk4.a und drv_k4_* mit derselben Umgebung
[ -n "${ONLY_DRV:-}" ] || "$R/vergleich/bau_k4.sh" || echo "bau_k4.sh FEHLER (Rueckgabe $?)"
# cova11 03.12.: route (Engine/Route/*.cpp und Treiber ohne assert, Android-Release; LinkCleared-assert e.first==e.second feuert bei Hoehen unter 0 m)
# Release wie Android (covc 01.12.): geo (Geo/Math.cpp mit NDEBUG), math2 (ZeroFinder-assert), profile (UTF8.cpp mit NDEBUG)
# werden mit bau_drv.sh neu gebaut (Bibliotheks-Asserts bleiben aktiv, nur diese Stellen laufen ohne assert)
[ -n "${ONLY_DRV:-}" ] || for m in geo math2 profile route; do NOASSERT=1 "$R/vergleich/bau_drv.sh" $m; done
