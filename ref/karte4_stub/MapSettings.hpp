// karte4: Ausschnitt aus MapSettings.hpp (AircraftSymbol wortgleich, terrain.enable, aircraft_symbol)
#pragma once
#include <cstdint>
enum class AircraftSymbol : uint8_t {
  SIMPLE,
  DETAILED,
  SIMPLE_LARGE,
  HANGGLIDER,
  PARAGLIDER,
};
struct MapSettings {
  struct { bool enable; } terrain;
  AircraftSymbol aircraft_symbol;
};
