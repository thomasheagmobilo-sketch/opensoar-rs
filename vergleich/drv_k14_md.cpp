// SPDX-License-Identifier: GPL-2.0-or-later
// Übersetzt aus OpenSoar/XCSoar (Copyright The XCSoar Project)
// Prüftreiber k14 (MultipleDevices): die ORIGINAL-Datei Device/MultipleDevices.cpp (wortgleiche Kopie, siehe bau_drv.sh) gegen Aufzeichnungs-Attrappen von DeviceDescriptor/Dispatcher.
// Zeile: md <0> <cancel> <0> - <vegamaske 6 Zeichen> <befehl>...
//  befehle: tk Tick | op Open | cl Close | ar AutoReopen | hv HasVega | vw<text> VegaWriteNMEA | mc<d> | bg<d> | bl<d>:<d> | vo<u> | pe
//           af<khz>:<name> | sf<khz>:<name> (khz 0 = Null) | tc<code> | qn<d> | su<n> | cu<n>:<m>
//           al<id> AddPortListener | rl<id> RemovePortListener (Kennung wie Zeigeridentität) | ps PortStateChanged | pr<text> PortError
#include "k14_harness.hpp"
#include "MultipleDevices.cpp"

struct Lis : PortListener {
  unsigned id; std::string *log;
  Lis(unsigned i, std::string *l) : id(i), log(l) {}
  void PortStateChanged() noexcept override { *log += "L" + std::to_string(id) + ".state;"; }
  void PortError(const char *m) noexcept override { *log += "L" + std::to_string(id) + ".err=" + m + ";"; }
};

struct Lis0 : PortListener {   // ohne PortError-Override: Standardmethode der Basisklasse (tut nichts)
  unsigned id; std::string *log;
  Lis0(unsigned i, std::string *l) : id(i), log(l) {}
  void PortStateChanged() noexcept override { *log += "L" + std::to_string(id) + ".state;"; }
};

int main() {
  std::string line;
  while (std::getline(std::cin, line)) {
    std::istringstream is(line); std::vector<std::string> t; std::string w; while (is >> w) t.push_back(w);
    if (t.size() < 6) { std::puts("BAD"); continue; }
    SPort port; SEnv env; k14_setup(port, env, t);
    g_md.clear();
    for (unsigned i = 0; i < 8; i++) g_md_vega[i] = i < t[5].size() && t[5][i] == '1';
    std::string res, exc = "-";
    {
      DeviceBlackboard bb; NMEALogger nl; DeviceFactory fac;
      MultipleDevices md(bb, &nl, fac);
      std::vector<std::pair<unsigned, PortListener *>> lis;
      for (size_t k = 6; k < t.size(); k++) {
        const std::string &c = t[k]; std::string a = c.substr(2);
        auto d1 = [&](const std::string &s) { return std::strtod(s.c_str(), nullptr); };
        if (c == "tk") md.Tick();
        else if (c == "op") md.Open(env);
        else if (c == "cl") md.Close();
        else if (c == "ar") md.AutoReopen(env);
        else if (c == "hv") g_md += md.HasVega() ? "HV1;" : "HV0;";
        else if (c.rfind("vw", 0) == 0) md.VegaWriteNMEA(a.c_str(), env);
        else if (c.rfind("mc", 0) == 0) md.PutMacCready(d1(a), env);
        else if (c.rfind("bg", 0) == 0) md.PutBugs(d1(a), env);
        else if (c.rfind("bl", 0) == 0) { auto p = a.find(':'); md.PutBallast(d1(a.substr(0, p)), d1(a.substr(p + 1)), env); }
        else if (c.rfind("vo", 0) == 0) md.PutVolume(std::strtoul(a.c_str(), nullptr, 10), env);
        else if (c == "pe") md.PutPilotEvent(env);
        else if (c.rfind("af", 0) == 0 || c.rfind("sf", 0) == 0) {
          auto p = a.find(':'); unsigned khz = std::strtoul(a.substr(0, p).c_str(), nullptr, 10); std::string nm = a.substr(p + 1);
          RadioFrequency f = khz ? RadioFrequency::FromKiloHertz(khz) : RadioFrequency::Null();
          if (c[0] == 'a') md.PutActiveFrequency(f, nm.c_str(), env); else md.PutStandbyFrequency(f, nm.c_str(), env);
        }
        else if (c.rfind("tc", 0) == 0) md.PutTransponderCode(TransponderCode(std::strtoul(a.c_str(), nullptr, 10)), env);
        else if (c.rfind("qn", 0) == 0) md.PutQNH(AtmosphericPressure::HectoPascal(d1(a)), env);
        else if (c.rfind("su", 0) == 0) { MoreData b; b.v = std::atoi(a.c_str()); md.NotifySensorUpdate(b); }
        else if (c.rfind("cu", 0) == 0) { auto p = a.find(':'); MoreData b; DerivedInfo dd; b.v = std::atoi(a.substr(0, p).c_str()); dd.v = std::atoi(a.substr(p + 1).c_str()); md.NotifyCalculatedUpdate(b, dd); }
        else if (c.rfind("al", 0) == 0) { unsigned id = std::atoi(a.c_str()); PortListener *l = nullptr; for (auto &x : lis) if (x.first == id) l = x.second; if (!l) { l = id >= 5 ? (PortListener *)new Lis0(id, &g_md) : (PortListener *)new Lis(id, &g_md); lis.push_back({id, l}); } md.AddPortListener(*l); }
        else if (c.rfind("rl", 0) == 0) { unsigned id = std::atoi(a.c_str()); for (auto &x : lis) if (x.first == id) { md.RemovePortListener(*x.second); break; } }
        else if (c == "ps") md.PortStateChanged();
        else if (c.rfind("pr", 0) == 0) md.PortError(a.c_str());
        else g_md += "?;";
      }
      for (auto &x : lis) delete x.second;
    }
    res = g_md;
    std::puts(k14_tail(res, exc, port, env).c_str());
  }
  return 0;
}
