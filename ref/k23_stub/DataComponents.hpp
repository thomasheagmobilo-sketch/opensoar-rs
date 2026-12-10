// k23-Pruefhilfe: Wegpunktliste nur fuer den Details-Dialog (nicht geprueft)
#pragma once
#include <memory>
struct DataComponents { std::unique_ptr<int> waypoints, airspaces, terrain; };
extern DataComponents *data_components;
