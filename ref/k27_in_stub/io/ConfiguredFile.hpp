#pragma once
#include "io/FileReader.hxx"
#include "k27_rec.hpp"
#include <memory>
#include <string_view>
inline std::unique_ptr<FileReader> OpenConfiguredFile(std::string_view key) {
  k27_rec("OpenConfiguredFile", std::string(key).c_str());
  if (!k27_file_present) return nullptr;
  return std::make_unique<FileReader>();
}
