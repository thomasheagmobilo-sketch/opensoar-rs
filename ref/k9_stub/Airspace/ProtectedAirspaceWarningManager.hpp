// k9-Pruefhilfe: Warnmanager-Attrappe. Die oberste Warnung setzt der Treiber; Quittierungen landen im Ereignisprotokoll.
#pragma once
#include "Engine/Airspace/Ptr.hpp"
#include "Engine/Airspace/AirspaceWarning.hpp"
#include <optional>
#include <string>
extern std::optional<AirspaceWarning> k9_top_warning;
extern int k9_airspace_index(const AbstractAirspace *a);
extern void k9_log(const std::string &s);
class ProtectedAirspaceWarningManager {
public:
  std::optional<AirspaceWarning> GetTopWarning() const noexcept { return k9_top_warning; }
  void AcknowledgeDay(ConstAirspacePtr a, bool = true) noexcept { k9_log("ad:" + std::to_string(k9_airspace_index(a.get()))); }
  void AcknowledgeWarning(ConstAirspacePtr a, bool = true) noexcept { k9_log("aw:" + std::to_string(k9_airspace_index(a.get()))); }
  void AcknowledgeInside(ConstAirspacePtr a, bool = true) noexcept { k9_log("ai:" + std::to_string(k9_airspace_index(a.get()))); }
};
