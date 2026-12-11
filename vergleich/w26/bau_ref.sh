#!/bin/bash
# w26: C++-Referenz fuer die sechs Module aus dem Original (nur lesen)
cd /Volumes/Arbeit/bau/opensoar_rs_w26
export TMPDIR=/Volumes/Arbeit/bau/tmp OBJ_DIR=/Volumes/Arbeit/bau/tmp/tgt_w26/refobj OUT_DIR=/Volumes/Arbeit/bau/tmp/tgt_w26/ref
export ONLY_DRV=1
NUR=drv_devdrv nice -n 12 timeout 5400 vergleich/bau_ref_mac.sh
NUR=drv_nmea nice -n 12 timeout 3600 vergleich/bau_ref_mac.sh
nice -n 12 timeout 3600 vergleich/bau_k2e.sh k2e_glue k2e_io
nice -n 12 timeout 3600 vergleich/bau_k4.sh k4_flight k4_logger
echo ENDE
