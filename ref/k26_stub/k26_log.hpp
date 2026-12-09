// k26-Pruefhilfe: Aufzeichnung der Aufrufe an Fenster/Aktionen (nur Reihenfolge, keine Oberflaeche)
#pragma once
#include <string>
inline std::string &k26_log() { static std::string s; return s; }
inline void k26_note(const char *t) { if (!k26_log().empty()) k26_log() += ','; k26_log() += t; }
