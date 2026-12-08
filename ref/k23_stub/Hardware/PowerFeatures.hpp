// Ersatz-Kopf (k23b, nur fuer k23_othernb): das Original setzt bei -DANDROID immer HAVE_BATTERY.
// Der Treiber bindet diese Datei mit zeitweise entferntem ANDROID ein; #pragma once des Originals haelt danach
// jede spaetere Einbindung (Hardware/Battery.hpp usw.) ohne HAVE_BATTERY.
#pragma once
#include_next "Hardware/PowerFeatures.hpp"
