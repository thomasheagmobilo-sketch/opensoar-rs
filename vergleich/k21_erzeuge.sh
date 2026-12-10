#!/bin/bash
# k21: erzeugt die generierten Eingabe-Kopfdateien des Originals (wie build/generate.mk) nach ref/k21_gen/ und die Ereignis-Attrappen
# (InputEvents::event* als leere Funktionen, damit der Referenztreiber linkt). Quelle nur lesen: $OSRC.
set -e; R=$(cd "$(dirname "$0")/.." && pwd); OSRC=${OSRC:-/Volumes/XCSoarCS/OpenSoar}; G=$R/ref/k21_gen; mkdir -p $G
T=$OSRC/tools; I=$OSRC/src/Input
perl $T/Text2Event.pl $I/InputEvents.hpp > $G/InputEvents_Text2Event.hpp
perl $T/Text2GCE.pl $I/InputQueue.hpp > $G/InputEvents_Text2GCE.hpp
perl $T/Text2NE.pl $I/InputQueue.hpp > $G/InputEvents_Text2NE.hpp
perl $T/xci2cpp.pl $OSRC/Data/Input/default.xci > $G/InputEvents_default.hpp
# Attrappen: void InputEvents::eventX(const char *) {}
sed -n 's/.*&InputEvents::\(event[A-Za-z0-9_]*\) }.*/void InputEvents::\1(const char *) {}/p' $G/InputEvents_Text2Event.hpp > $G/event_stubs.inc
echo "k21_gen erzeugt: $(wc -l < $G/InputEvents_Text2Event.hpp) Ereignisse"
