#pragma once
#include <cstring>
#include <stdexcept>
#include "ConfiguredPort.hpp"
class TCPClientPort : public Port {
public:
  TCPClientPort(EventLoop &, Cares::Channel &, const char *host, unsigned port, PortListener *, DataHandler &) {
    if (strcmp(host, "bad") == 0) throw std::runtime_error("Cannot resolve");
    desc = std::string("TCPC:") + host + ":" + std::to_string(port);
  }
};
