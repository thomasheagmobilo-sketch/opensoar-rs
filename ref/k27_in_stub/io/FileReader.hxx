#pragma once
#include "io/Reader.hxx"
#include <span>
#include <string>
#include <cstring>
#include <algorithm>
extern std::string k27_file;
extern bool k27_file_present;
class FileReader final : public Reader {
  size_t pos = 0;
public:
  size_t Read(std::span<std::byte> dest) override {
    size_t n = std::min(dest.size(), k27_file.size() - pos);
    memcpy(dest.data(), k27_file.data() + pos, n); pos += n; return n;
  }
};
