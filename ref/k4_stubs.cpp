// Pruefstuetze k4 (nicht aus OpenSoar): LogFile.cpp schreibt nur eine Protokolldatei; hier wird jede Meldung verworfen.
// (LogError mit zwei Argumenten steht schon in mac_stubs.cpp.)
#include "Interface.hpp"
#include <string_view>
#include <cstdarg>
SystemSettings CommonInterface::k4_system_settings;
void LogString(std::string_view) noexcept {}
void LogFormat(const char *, ...) noexcept {}
#include <exception>
void LogError(std::exception_ptr) noexcept {}
