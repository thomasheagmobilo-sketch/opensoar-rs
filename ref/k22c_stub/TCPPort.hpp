#pragma once
#include <stdexcept>
#include "ConfiguredPort.hpp"
class TCPPort : public Port {
public:
  TCPPort(EventLoop &, unsigned port, PortListener *, DataHandler &) {
    if (port == 0) throw std::runtime_error("Cannot bind");
    desc = "TCPL:" + std::to_string(port);
  }
};
