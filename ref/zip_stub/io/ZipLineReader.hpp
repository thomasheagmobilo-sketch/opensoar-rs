// SPDX-License-Identifier: GPL-2.0-or-later
// Pruefstuetze (nicht aus OpenSoar): ersetzt ZipLineReaderA durch einen Speicherleser,
// damit WorldFile.cpp ohne zzip/Dateisystem gegen Puffer getestet werden kann.
#pragma once
#include "io/BufferedLineReader.hpp"
#include "io/MemoryReader.hxx"
#include <cstddef>
#include <span>
#include <stdexcept>
#include <vector>

struct zzip_dir;

inline std::vector<std::byte> zipstub_content;
inline bool zipstub_missing = false;

struct ZipStubHolder {
  MemoryReader memory;
  ZipStubHolder()
    :memory((zipstub_missing
             ? throw std::runtime_error("Failed to open file")
             : std::span<const std::byte>(zipstub_content))) {}
};

class ZipLineReaderA : ZipStubHolder, public BufferedLineReader {
public:
  ZipLineReaderA(struct zzip_dir *, const char *)
    :ZipStubHolder(), BufferedLineReader(memory) {}
};
