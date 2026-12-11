#!/bin/bash
# Baut EINEN C++-Referenztreiber neu (gegen vorhandene libref_mac.a). Aufruf: bau_drv.sh math2
# Gleiche Umgebung wie bau_ref_mac.sh (CXX, OBJ_DIR, OUT_DIR, EXTRA_FL), damit der Android-Bau die Release-Sonderfaelle auch bekommt (01.12.)
set -e; R=$(cd "$(dirname "$0")/.." && pwd); OSRC=${OSRC:-/Volumes/XCSoarCS/OpenSoar}; S=$OSRC/src; OSDEP=${OSDEP:-$OSRC/output}; O=${OBJ_DIR:-$R/ref/objt_mac}; OUT=${OUT_DIR:-$R/ref}; CXX=${CXX:-clang++}; n=drv_$1
FL="-std=c++20 -O2 -ffp-contract=off -w -DUSE_MEMORY_CANVAS -DHAVE_POSIX -DFMT_HEADER_ONLY -I$R/ref -I$S -I$S/Engine -I$S/Math -I$OSDEP/src/fmt-11.1.4/include -I$OSDEP/src/boost_1_87_0 -isystem /opt/homebrew/include ${EXTRA_FL:-}"
FLD=$FL; [ $1 = weather ] && FLD="-I$R/ref/zip_stub $FL -I$S/Terrain -I$S/unix"
[ $1 = contest -o $1 = engine_task -o $1 = factory -o $1 = devdrv2 -o $1 = devdrv9 -o $1 = k2_xml -o $1 = k2c_luftraum ] && FLD="$FL -fno-access-control"
case $1 in k2d_*) FLD="$FLD -fno-access-control -include $R/ref/k2d_fast32.h";; esac
case $1 in k16_*) FLD="$FLD -fno-access-control -include $R/ref/k2d_fast32.h -I$S/unix";; esac   # k16: Task-Schreiber/-Verwaltung (Serialiser, SaveFile, DefaultTask, TaskStore, TypeStrings, ValidationErrorStrings) direkt im Treiber; windef.h aus unix/
[ $1 = basis_core ] && FLD="-I$S $FL -fno-access-control"   # 02.12.: echte TimeoutClock statt ref/time-Attrappe
[ $1 = terrain ] && FLD="$FL -fno-access-control -I$S/Terrain -I$R/ref/zip_stub"   # tol2: wie bau_ref_mac.sh
[ $1 = route ] && FLD="$FL -I$S/Terrain"   # jasper-Kopf wie Bibliothek (JAS_ENABLE_32BIT), siehe bau_ref_mac.sh
[ $1 = reach ] && FLD="-I$R/ref/noassert $FL -I$S/Terrain"   # tempo5: wie route, Release-Asserts aus
[ $1 = wege ] && FLD="-I$R/ref/noassert $FL -I$S/Terrain"   # wege1: wie reach
[ $1 = reward ] && FLD="-I$R/ref/noassert $FL -fno-access-control -I$S/Terrain"   # w12: RewardRoutePlanner.cpp direkt im Treiber, Release-Asserts aus wie Android
case $1 in devdrv|devdrv2|devdrv3|devdrv4|devdrv5|devdrv6|devdrv7|devdrv8|devdrv9|devdrv10|vlimi) FLD="-I$R/ref/vt $FLD";; esac   # w8c: virtuelle Uhr
[ $1 = devdrv10 ] && FLD="-I$R/ref/fv_stub $FLD"   # w8e: FreeVario.cpp ohne die Interface/CalculationThread-Kopfkette (Stubs)
[ $1 = k2b_wp ] && FLD="-I$R/ref/terrain_stub $FL -funsigned-char"   # k2b
case $1 in k11_*) FLD="-I$R/ref/k11_stub -I$R/ref/noassert $FL -fno-access-control -funsigned-char -I$S/unix";; esac   # k11: Computer-Quellen direkt im Treiber, Message/Input/Logger als Aufzeichnung
[ -n "${NOASSERT:-}" ] && FLD="-I$R/ref/noassert $FLD"
case $1 in k7_*) FLD="-I$R/ref/k7_stub -I$R/ref/noassert $FL -fno-access-control -funsigned-char";; esac   # k7
case $1 in k1_*|karte1_*) FLD="-I$R/ref/noassert $FL -fno-access-control";; esac
case $1 in karte2_*|karte3_*|karte4_*) FLD="-I$R/ref/rec -I$R/ref/noassert ${FL/-DUSE_MEMORY_CANVAS/-DENABLE_OPENGL} -fno-access-control";; esac   # karte2: Aufzeichnungs-Canvas
case $1 in karte4_*) FLD="-I$R/ref/karte4_stub $FLD";; esac   # karte4: Resources.hpp (+MAPSCALE) und MapLook-Stummel (+Kompass) vor ref/rec
case $1 in k5_*) FLD="-I$R/ref/noassert $FL -fno-access-control";; esac   # k5: FLARM-Treiber wie bau_ref_mac.sh
case $1 in k8_*) FLD="-I$R/ref/noassert $FL -fno-access-control -funsigned-char -I$S/unix";; esac   # k8: Audio-/TeamCode-/Plane-Quellen direkt im Treiber; unsigned char wie Android arm64; tchar.h aus unix/
case $1 in k3_*) FLD="-I$R/ref/k3_stub -I$R/ref/noassert $FL -fno-access-control -funsigned-char";; esac   # k3: Replay-Quellen direkt im Treiber, Uhr/Timer/Blackboard aus ref/k3_stub; unsigned char wie Android arm64
[ $1 = k25_console ] && FLD="-I$R/ref/k9_stub -I$R/ref/noassert $FL -fno-access-control -funsigned-char"   # k25: Console-Umgebung, ::Sleep aus k9_stub
case $1 in k6_*) FLD="$FL -fno-access-control -funsigned-char";; esac   # k6: Formatter/Units, unsigned char wie Android arm64
[ $1 = k1_flug ] && FLD="-I$R/ref/k1_terrain_stub $FLD"   # k1b: Testkarte statt RasterTerrain (ThermalBase.cpp im Treiber)   # k1: private Member lesen, Release-Asserts wie Android
case $1 in k10_*) FLD="-I$R/ref/k10_stub -I$R/ref/k1_terrain_stub -I$R/ref/rec -I$R/ref/noassert ${FL/-DUSE_MEMORY_CANVAS/-DENABLE_OPENGL} -fno-access-control -funsigned-char -fwrapv -fno-vectorize -fno-slp-vectorize";; esac   # k10: Kreuzschnitt-Quellen direkt im Treiber, Aufzeichnungs-Canvas, Testkarte statt RasterTerrain, Resources aus ref/k10_stub; unsigned char wie Android arm64
case $1 in k9_*) FLD="-I$R/ref/k9_stub -I$R/ref/noassert $FL -fno-access-control -funsigned-char";; esac   # k9: wie bau_ref_mac.sh
case $1 in k12_*) FLD="-I$R/ref/k12_stub -I$R/ref/noassert $FL -fno-access-control -funsigned-char";; esac   # k12: GlideComputerAirData u.a. direkt im Treiber, Testkarte statt RasterTerrain
[ $1 = k14_md ] && { mkdir -p $R/ref/k14_md_stub; cp -p $S/Device/MultipleDevices.cpp $S/Device/MultipleDevices.hpp $R/ref/k14_md_stub/; }   # k14: wortgleiche Kopie, damit "Descriptor.hpp" die Attrappe trifft
case $1 in k14_*) FLD="-I$R/ref/vt -I$R/ref/noassert $FL -fno-access-control -funsigned-char -I$R/vergleich";; esac
[ $1 = k14_md ] && FLD="-I$R/ref/k14_md_stub -I$S/Device $FLD"   # k14: Treiber-Rest (Nano/Eos/NMEAReader/DumpPort), Skript-Port aus k14_harness.hpp, virtuelle Uhr, unsigned char wie Android arm64
case $1 in k19_*) FLD="-I$R/ref/k19_stub -I$R/ref/noassert $FL -fno-access-control -funsigned-char -I$S/unix -I$S/Terrain";; esac   # k19: NOAADownloader/PCMet/RaspCache-Quellen direkt im Treiber, Netz/Raster/Profil aus ref/k19_stub (Aufzeichnung), feste Uhr
case $1 in k13_*) FLD="-I$R/ref/k13_stub -I$R/ref/noassert $FL -fno-access-control -funsigned-char -I$S/unix -I$S/Terrain";; esac   # k13: GlideComputer/TaskComputer/RouteComputer u.a. direkt im Treiber, echte RasterMap (synthetische Kacheln), virtuelle PeriodClock
case $1 in k18_*) FLD="-I$R/ref/noassert $FL -fno-access-control -funsigned-char -I$S/unix";; esac   # k18: Cloud-/net-Quellen direkt im Treiber, Uhren als Attrappe (now() im Treiber), unsigned char wie Android arm64
[ $1 = k18_units ] && FLD="-I$R/ref/noassert $FL -fno-access-control -funsigned-char"   # k18_units: wie k6, Release-Asserts aus
[ $1 = k18_monitor ] && FLD="-I$R/ref/k9_stub -I$R/ref/noassert $FL -fno-access-control -funsigned-char"   # k18_monitor: wie k9
case $1 in k17_*) FLD="-I$R/ref/k13_stub -I$R/ref/noassert $FL -fno-access-control -funsigned-char -I$S/unix -I$S/Terrain";; esac   # k17: Airspace/NearestAirspace u.a. direkt im Treiber (wie k13)
case $1 in w27_*) FLD="-I$R/ref/k13_stub -I$R/ref/noassert $FL -fno-access-control -funsigned-char -I$S/unix -I$S/Terrain";; esac   # w27: ProtectedTaskManager/RoutePlanner direkt im Treiber (wie k13)
[ $1 = k17_wp ] && FLD="-I$R/ref/terrain_stub $FL -funsigned-char"   # k17: wie k2b_wp (Terrain-Stub)
[ $1 = k22_cport ] && { mkdir -p $R/ref/k22c_stub; cp -p $S/Device/Port/ConfiguredPort.cpp $R/ref/k22c_stub/; }   # k22: wortgleiche Kopie, damit "UDPPort.hpp" usw. die Attrappen treffen
case $1 in k22_*) FLD="-I$R/ref/k22_stub -I$R/ref/vt -I$R/ref/noassert $FL -fno-access-control -funsigned-char -I$S/unix"; [ $1 = k22_cport ] && FLD="-I$R/ref/k22c_stub $FLD";; esac   # k22: Port/io/system-Quellen direkt im Treiber, Attrappen aus ref/k22_stub, virtuelle Uhr ref/vt
case $1 in k20_*) FLD="-I$R/ref/k20_stub -I$R/ref/noassert $FL -fno-access-control -funsigned-char -I$S/unix";; esac   # k20: Glue/Warnkopie/NOAA direkt im Treiber (Stubs aus ref/k20_stub)
case $1 in k24_*) FLD="-I$R/ref/k24_stub -I$R/ref/noassert $FL -fno-access-control -funsigned-char -I$S/unix";; esac   # k24: MOFile/Table/Repository/Gesten/Ballast/Markers direkt im Treiber; PeriodClock mit virtueller Uhr aus ref/k24_stub
case $1 in k27_input|k27_taskobs) "$R/vergleich/k27_erzeuge.sh"; FLD="-I$R/ref/k27_in_stub -I$R/ref/k21_gen -I$R/ref/k27_stub -I$R/ref/noassert $FL -fno-access-control -funsigned-char -I$S/unix";; k27_*) FLD="-I$R/ref/k27_stub -I$R/ref/noassert $FL -fno-access-control -funsigned-char -I$S/unix";; esac   # k27: Blackboard/Input-Events; Uhr/Timer/Meldungen als Attrappen aus ref/k27_stub
case $1 in k27b_*) FLD="-I$R/ref/k27b_stub -I$R/ref/noassert $FL -fno-access-control -funsigned-char -I$S/unix";; esac   # k27b: InputEventsTask/Settings/Airspace direkt im Treiber, Aussenwelt als Aufzeichnung
[ $1 = k24_misc ] && for f in BallastDumpManager.cpp BallastDumpManager.hpp; do cmp -s "$S/$f" "$R/ref/k24_stub/$f" || { echo "k24: $f weicht vom Original ab (ref/k24_stub neu kopieren)"; exit 1; }; done   # byte-gleiche Kopien: "time/PeriodClock.hpp" wird sonst relativ zu src/ aufgeloest (echte Uhr)
case $1 in k25_menu|k25_menu_nohttp|k25_menudata) FLD="-I$R/ref/k25_stub -I$R/ref/k23_stub -I$R/ref/noassert $FL -fno-access-control -funsigned-char -I$S/unix";; esac   # k25: ExpandMacros direkt im Treiber (Stubs aus ref/k25_stub)
case $1 in k23_*|k25_terrain) FLD="-I$R/ref/k23_stub -I$R/ref/noassert $FL -fno-access-control -funsigned-char -I$S/unix";; esac   # k23: InfoBoxes-Quellen direkt im Treiber (Stubs aus ref/k23_stub)
case $1 in k26_*) FLD="-I$R/ref/k26_stub -I$R/ref/noassert $FL -fno-access-control -funsigned-char -I$S/unix";; esac   # k26: InfoBox-Layout/Settings direkt im Treiber (Stubs aus ref/k26_stub)
[ $1 = k26_pages ] && cp -p $S/PageActions.cpp $R/ref/k26_stub/   # k26: wortgleiche Kopie, damit "Interface.hpp" usw. die Attrappen treffen
case $1 in k21_*) "$R/vergleich/k21_erzeuge.sh"; FLD="-I$R/ref/k21_gen -I$R/ref/noassert $FL -fno-access-control -funsigned-char -I$S/unix";; esac   # k21: Input-Quellen (Parser/Config/Keys/Lookup/Defaults/Queue) und LineSplitter direkt im Treiber; Tabellen aus tools/*.pl (k21_erzeuge.sh); Linux-Tastencodes (USE_POLL_EVENT im Treiber)
case $1 in k27c_*) FLD="-I$R/ref/k27c_stub -I$R/ref/noassert $FL -fno-access-control -funsigned-char -I$S/unix"
  [ "$OSRC" -ef /Volumes/XCSoarCS/OpenSoar ] && { echo "k27c: nur gegen den Referenzstand bauen (OSRC=<Export von OPENSOAR_COMMIT>), nicht gegen den Arbeitsstand"; exit 1; };; esac   # k27c: InputEventsMap direkt im Treiber
# geo: Geo/Math.cpp mit NDEBUG (Android-Release: Konvergenz-assert entfaellt, Rueckgabe ohne Schreiben)
NDO=""; if [ $1 = geo ]; then $CXX $FL -DNDEBUG -c $S/Geo/Math.cpp -o $O/Geo_Math_nd.o; NDO=$O/Geo_Math_nd.o; fi
# profile: util/UTF8.cpp mit NDEBUG (Release: assert(ValidateUTF8) entfaellt; string_view-Fassung von TruncateStringUTF8 mit abgeschnittener Sequenz)
if [ $1 = profile ]; then $CXX $FL -DNDEBUG -c $S/util/UTF8.cpp -o $O/UTF8_nd.o; NDO=$O/UTF8_nd.o; fi
# w27_ptm: Geo/Flat/FlatEllipse.cpp mit NDEBUG (wie bau_ref_mac.sh)
if [ $1 = w27_ptm ]; then $CXX $FL -DNDEBUG -c $S/Geo/Flat/FlatEllipse.cpp -o $O/FlatEllipse_nd.o; NDO=$O/FlatEllipse_nd.o; fi
# w32: Volkslogger-Zeitrechnung mit NDEBUG (Android-Release: FromSecondOfDay-/IsPlausible-assert entfaellt; TND-Zeitwert >= 86400 aus dem Geraet)
if [ $1 = vlimi ]; then for q in BrokenTime BrokenDateTime; do $CXX $FL -DNDEBUG -c $S/time/$q.cpp -o $O/${q}_nd.o; NDO="$NDO $O/${q}_nd.o"; done; fi
rm -f $OUT/$n; $CXX $FLD $R/vergleich/$n.cpp $NDO $O/egm.o $O/stubs.o $O/libref_mac.a -o $OUT/$n && echo "$n gebaut"
