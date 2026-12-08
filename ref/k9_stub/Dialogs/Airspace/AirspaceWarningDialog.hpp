// k9-Pruefhilfe
#pragma once
#include <string>
class ProtectedAirspaceWarningManager;
extern bool k9_dialog_visible;
extern void k9_log(const std::string &s);
inline void dlgAirspaceWarningsShowModal(ProtectedAirspaceWarningManager &, bool auto_close = false) { k9_log(auto_close ? "sh:1" : "sh:0"); }
inline bool dlgAirspaceWarningVisible() { return k9_dialog_visible; }
