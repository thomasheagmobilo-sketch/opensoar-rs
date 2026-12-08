#pragma once
#include <cstring>
#include <stdexcept>
#include <string>
#include "ConfiguredPort.hpp"
class TTYPort : public Port {
public:
  TTYPort(EventLoop &, PortListener *, DataHandler &) { desc = "TTY"; }
  void Open(const char *path, unsigned baud) {
    if (strstr(path, "bad") != nullptr) throw std::runtime_error("Open failed");
    desc += std::string(" open ") + path + " " + std::to_string(baud);
  }
  const char *OpenPseudo() { desc += " pseudo"; return "/dev/pts/k22"; }
};
