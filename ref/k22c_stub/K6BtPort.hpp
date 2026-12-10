#pragma once
#include "ConfiguredPort.hpp"
class K6BtPort : public Port {
public:
  K6BtPort(std::unique_ptr<Port> port, unsigned baud_rate, PortListener *, DataHandler &) noexcept {
    desc = "K6BT(" + std::to_string(baud_rate) + "," + port->desc + ")";
  }
};
