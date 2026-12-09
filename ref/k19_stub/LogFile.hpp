// Pruefstuetze (nicht aus OpenSoar): LogError zaehlt nur
#pragma once
#include <exception>
inline int k19_log_errors = 0;
inline void k19_LogError(std::exception_ptr, const char *) { ++k19_log_errors; }
#define LogError k19_LogError
