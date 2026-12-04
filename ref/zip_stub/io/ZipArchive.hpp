// SPDX-License-Identifier: GPL-2.0-or-later
// Pruefstuetze (nicht aus OpenSoar): ersetzt ZipArchive (zzip) durch eine Namensliste, damit RaspStore.cpp
// gegen vorgegebene Zip-Verzeichnisse getestet werden kann. Ersetzt NUR die Datenquelle.
#pragma once
#include "system/Path.hpp"
#include <cstddef>
#include <stdexcept>
#include <string>
#include <vector>

inline std::vector<std::string> zipstub_arch_names;
inline bool zipstub_arch_missing = false;
inline std::string zipstub_arch_last;

class ZipArchive {
  size_t pos = 0;

public:
  explicit ZipArchive(Path path) {
    zipstub_arch_last = path.c_str();
    if (zipstub_arch_missing)
      throw std::runtime_error("zip");
  }

  bool Exists(const char *name) const noexcept {
    for (const auto &e : zipstub_arch_names)
      if (e == name)
        return true;
    return false;
  }

  std::string NextName() noexcept {
    if (pos >= zipstub_arch_names.size())
      return std::string();
    return zipstub_arch_names[pos++];
  }
};
