// k3-Pruefhilfe: FileLineReaderA liest aus einem Speicherpuffer (k3_file_content) statt aus einer Datei;
// die Zeilenlogik ist die ECHTE BufferedReader::ReadLine, wie beim Original.
#pragma once
#include "io/LineReader.hpp"
#include "io/MemoryReader.hxx"
#include "io/BufferedReader.hxx"
#include "system/Path.hpp"
#include <span>
#include <string>
extern std::string k3_file_content;
class FileLineReaderA : public NLineReader {
  MemoryReader mem;
  BufferedReader buffered;
public:
  explicit FileLineReaderA(Path)
    : mem(std::as_bytes(std::span<const char>(k3_file_content.data(), k3_file_content.size()))), buffered(mem) {}
  char *ReadLine() override { return buffered.ReadLine(); }
};
