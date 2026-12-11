// k22-Attrappe fuer Device/Port/ConfiguredPort.hpp: nur die Typen, die ConfiguredPort.cpp braucht; die Ports sind Aufzeichner
// (siehe TTYPort.hpp usw. in diesem Ordner).  Ohne ANDROID/_WIN32/NDEBUG-Zweige.
#pragma once
#include <memory>
#include <string>
namespace Cares { class Channel {}; }
class EventLoop {};
class PortListener {};
class DataHandler {};
struct DeviceConfig;
class Port { public: std::string desc; virtual ~Port() = default; };
std::unique_ptr<Port> OpenPort(EventLoop &event_loop, Cares::Channel &cares, const DeviceConfig &config, PortListener *listener, DataHandler &handler);
