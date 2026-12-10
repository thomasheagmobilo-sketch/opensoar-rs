#!/bin/bash
# k27: erzeugt (ueber k21_erzeuge.sh) die generierten Eingabe-Kopfdateien nach ref/k21_gen/ und zusaetzlich die
# aufzeichnenden Ereignis-Attrappen event_rec.inc: void InputEvents::eventX(const char *m) { k27_event("eventX", m); }
# Ausgenommen sind die Funktionen, die in den eingebundenen Originaldateien selbst stehen (InputEvents.cpp, Page, ThermalAssistant, Traffic).
set -e; R=$(cd "$(dirname "$0")/.." && pwd); "$R/vergleich/k21_erzeuge.sh" >/dev/null; G=$R/ref/k21_gen
sed -n 's/.*&InputEvents::\(event[A-Za-z0-9_]*\) }.*/\1/p' $G/InputEvents_Text2Event.hpp \
  | grep -v -x -e eventLockScreen -e eventPage -e eventThermalAssistant -e eventFLARMRadar -e eventFlarmTraffic -e eventTraffic -e eventFlarmDetails \
  | sed 's/.*/void InputEvents::&(const char *m) { k27_event("&", m); }/' > $G/event_rec.inc
echo "k27: $(wc -l < $G/event_rec.inc) aufzeichnende Ereignisse"
