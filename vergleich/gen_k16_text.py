#!/usr/bin/env python3
# Testeingaben fuer drv_k16_text (TypeStrings.cpp, ValidationErrorStrings.cpp): alle 9 Aufgabenarten, alle 19 Punktarten, alle 4096 Fehlermengen.
# Die Anzahl-Angabe wird nicht gebraucht (der Eingaberaum ist klein und wird vollstaendig abgedeckt).
for i in range(9): print("tf %d" % i)
for i in range(19): print("tp %d" % i)
for m in range(4096): print("val %d" % m)
