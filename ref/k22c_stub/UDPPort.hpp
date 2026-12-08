#pragma once
#include <stdexcept>
#include "ConfiguredPort.hpp"
class UDPPort : public Port {
public:
  UDPPort(EventLoop &, unsigned port, PortListener *, DataHandler &) {
    if (port == 0) throw std::runtime_error("Cannot bind");
    desc = "UDP:" + std::to_string(port);
  }
};
