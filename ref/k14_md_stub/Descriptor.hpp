// SPDX-License-Identifier: GPL-2.0-or-later
// k14: Aufzeichnungs-Attrappe für Device/Descriptor.hpp (nur die von MultipleDevices.cpp aufgerufenen Methoden); jeder Aufruf kommt ins Protokoll g_md.
#pragma once
#include <cstdint>
#include <cstring>
#include <string>
#include "Atmosphere/Pressure.hpp"
#include "RadioFrequency.hpp"
#include "TransponderCode.hpp"
#include "Operation/Operation.hpp"
#include "Device/Port/Listener.hpp"
#include "Dispatcher.hpp"

struct MoreData { int v = 0; };
struct DerivedInfo { int v = 0; };
class DeviceBlackboard {};
class NMEALogger {};
class DeviceFactory {};
inline std::string g_md;
inline bool g_md_vega[8];
inline std::string md_d(double d) { uint64_t u; std::memcpy(&u, &d, 8); char b[20]; std::snprintf(b, sizeof b, "%016llx", (unsigned long long)u); return b; }
inline void md_log(unsigned i, const std::string &s) { g_md += std::to_string(i) + ":" + s + ";"; }

class DeviceDescriptor {
  unsigned idx;
public:
  DeviceDescriptor(DeviceBlackboard &, NMEALogger *, DeviceFactory &, unsigned i, PortListener *) noexcept : idx(i) { md_log(idx, "new"); }
  ~DeviceDescriptor() noexcept { md_log(idx, "del"); }
  void SetDispatcher(DeviceDispatcher *d) noexcept { md_log(idx, "sd" + std::to_string(d->Exclude())); }
  void OnSysTicker() noexcept { md_log(idx, "tick"); }
  void Open(OperationEnvironment &env) noexcept { md_log(idx, std::string("open") + (env.IsCancelled() ? "C" : "-")); env.SetProgressPosition(idx); }
  void Close() noexcept { md_log(idx, "close"); }
  void AutoReopen(OperationEnvironment &env) noexcept { md_log(idx, std::string("reopen") + (env.IsCancelled() ? "C" : "-")); }
  bool IsVega() const noexcept { return g_md_vega[idx]; }
  void WriteNMEA(const char *text, OperationEnvironment &env) noexcept { md_log(idx, std::string("nmea=") + text + (env.IsCancelled() ? "C" : "-")); }
  void PutMacCready(double v, OperationEnvironment &env) noexcept { md_log(idx, "mc" + md_d(v) + (env.IsCancelled() ? "C" : "-")); }
  void PutBugs(double v, OperationEnvironment &env) noexcept { md_log(idx, "bugs" + md_d(v) + (env.IsCancelled() ? "C" : "-")); }
  void PutBallast(double f, double o, OperationEnvironment &env) noexcept { md_log(idx, "ball" + md_d(f) + "," + md_d(o) + (env.IsCancelled() ? "C" : "-")); }
  void PutVolume(unsigned v, OperationEnvironment &env) noexcept { md_log(idx, "vol" + std::to_string(v) + (env.IsCancelled() ? "C" : "-")); }
  void PutPilotEvent(OperationEnvironment &env) noexcept { md_log(idx, std::string("pev") + (env.IsCancelled() ? "C" : "-")); }
  void PutActiveFrequency(RadioFrequency f, const char *name, OperationEnvironment &env) noexcept { md_log(idx, "af" + std::to_string(f.IsDefined() ? f.GetKiloHertz() : 0) + "=" + name + (env.IsCancelled() ? "C" : "-")); }
  void PutStandbyFrequency(RadioFrequency f, const char *name, OperationEnvironment &env) noexcept { md_log(idx, "sf" + std::to_string(f.IsDefined() ? f.GetKiloHertz() : 0) + "=" + name + (env.IsCancelled() ? "C" : "-")); }
  void PutTransponderCode(TransponderCode c, OperationEnvironment &env) noexcept { md_log(idx, "tc" + std::to_string(c.GetCode()) + (env.IsCancelled() ? "C" : "-")); }
  void PutQNH(AtmosphericPressure p, OperationEnvironment &env) noexcept { md_log(idx, "qnh" + md_d(p.GetHectoPascal()) + (env.IsCancelled() ? "C" : "-")); }
  void OnSensorUpdate(const MoreData &b) noexcept { md_log(idx, "su" + std::to_string(b.v)); }
  void OnCalculatedUpdate(const MoreData &b, const DerivedInfo &c) noexcept { md_log(idx, "cu" + std::to_string(b.v) + "," + std::to_string(c.v)); }
};
