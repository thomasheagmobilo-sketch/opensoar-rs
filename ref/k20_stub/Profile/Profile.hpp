#pragma once
// Prüfstub (k20): Profil als Schlüssel/Wert-Tabelle im Treiber
namespace ProfileKeys { inline constexpr const char *WeatherStations = "WeatherStations"; }
namespace Profile {
const char *Get(const char *key, const char *default_value = nullptr) noexcept;
void Set(const char *key, const char *value) noexcept;
}
