// k9-Pruefhilfe
#pragma once
#include <string>
extern void k9_log(const std::string &s);
inline bool PlayResource(const char *name) { k9_log(std::string("ps:") + name); return true; }
