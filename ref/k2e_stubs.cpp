// SPDX-License-Identifier: GPL-2.0-or-later
// Pruefstuetze k2e (nicht aus OpenSoar): LogFile.cpp schreibt nur eine Protokolldatei; hier wird jede Meldung
// aufgezeichnet, damit der Treibervergleich sie pruefen kann. Nur in libk2e.a, nie in libref_mac.a.
#include <exception>
#include <string>
#include <string_view>
#include <cstdarg>
#include <cstdio>
#include <fmt/format.h>
std::string k2e_log;
void LogString(std::string_view s) noexcept { k2e_log += "S:"; k2e_log.append(s); k2e_log += '\n'; }
void LogFormat(const char *f, ...) noexcept {
  char b[4096]; va_list a; va_start(a, f); vsnprintf(b, sizeof b, f, a); va_end(a);
  k2e_log += "F:"; k2e_log += b; k2e_log += '\n';
}
void LogVFmt(fmt::string_view f, fmt::format_args a) noexcept { k2e_log += "V:" + fmt::vformat(f, a) + "\n"; }
static void rec(std::exception_ptr e, const char *msg) noexcept {
  k2e_log += msg ? std::string("E:") + msg + "|" : std::string("E:");
  try { std::rethrow_exception(e); }
  catch (const std::exception &x) { k2e_log += x.what(); }
  catch (...) { k2e_log += "?"; }
  k2e_log += '\n';
}
void LogError(std::exception_ptr e) noexcept { rec(e, nullptr); }
void LogError(std::exception_ptr e, const char *msg) noexcept { rec(e, msg); }
// Computer/Settings.cpp ruft SetDefaults-Funktionen fremder Einstellungsklassen auf, die der Treiber nie erreicht
// (PlacesOfInterestSettings::SetHome/ClearHome brauchen sie nicht). Leere Stuetzen, damit libk2e linkt.
#include "Airspace/AirspaceComputerSettings.hpp"
#include "Computer/Wind/Settings.hpp"
#include "TeamCode/Settings.hpp"
#include "time/Zone.hxx"
void AirspaceComputerSettings::SetDefaults() {}
void WindSettings::SetDefaults() noexcept {}
void TeamCodeSettings::SetDefaults() {}
int GetTimeZoneOffset() noexcept { return 0; }
