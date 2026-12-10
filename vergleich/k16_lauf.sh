#!/bin/bash
# Hilfsskript: Eingabe erzeugen und C++-Referenz laufen lassen (Aufruf: k16_lauf.sh save|text|store [N])
M=$1; N=${2:-2000}; cd "$(dirname "$0")"; T=/Volumes/Arbeit/bau/tmp
python3 gen_k16_$M.py $N > $T/ein_k16_$M.txt && TMPDIR=$T ../ref/drv_k16_$M < $T/ein_k16_$M.txt > $T/ref_k16_$M.txt; echo rc=$?
