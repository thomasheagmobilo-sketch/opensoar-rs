// Referenz-Treiber (Welle k25, Modul k25_menudata): Menu/MenuData.cpp direkt aus dem Original.
// Zeile: Befehle durch Leerzeichen: c | a:<label hex|-|N>:<ort>:<ereignis> | f:<ereignis> | l:<ort> | d:<ort>
// Ausgabe je Befehl: c -> C, a -> A, f -> F<index>, l -> L<ereignis>/<definiert>, d -> D<dynamisch>
#include "Menu/MenuData.cpp"
#include <cstdio>
#include <cstdlib>
#include <iostream>
#include <sstream>
#include <string>
#include <vector>
static std::string unhex(const std::string &h) {
  std::string r;
  for (size_t i = 0; i + 1 < h.size(); i += 2) r.push_back((char)std::strtoul(h.substr(i, 2).c_str(), nullptr, 16));
  return r;
}
int main() {
  std::string line;
  while (std::getline(std::cin, line)) {
    Menu m; m.Clear();   // MenuItem ohne Konstruktor: ohne Clear() unbestimmter Inhalt
    std::istringstream is(line);
    std::string cmd;
    std::vector<std::string> keep;
    keep.reserve(1000);
    std::string out;
    while (is >> cmd) {
      char buf[64];
      if (cmd == "c") { m.Clear(); out += "C "; }
      else if (cmd[0] == 'a') {
        std::vector<std::string> p; std::stringstream ss(cmd.substr(2)); std::string t;
        while (std::getline(ss, t, ':')) p.push_back(t);
        const char *label = nullptr;
        if (p[0] != "N") { keep.push_back(p[0] == "-" ? "" : unhex(p[0])); label = keep.back().c_str(); }
        m.Add(label, (unsigned)std::strtoul(p[1].c_str(), nullptr, 10), (unsigned)std::strtoul(p[2].c_str(), nullptr, 10));
        out += "A ";
      } else if (cmd[0] == 'f') {
        std::snprintf(buf, sizeof buf, "F%d ", m.FindByEvent((unsigned)std::strtoul(cmd.c_str() + 2, nullptr, 10))); out += buf;
      } else if (cmd[0] == 'l') {
        const auto &it = m[(unsigned)std::strtoul(cmd.c_str() + 2, nullptr, 10)];
        std::snprintf(buf, sizeof buf, "L%u/%d/", it.event, it.IsDefined() ? 1 : 0); out += buf;
        if (!it.label) out += "N"; else if (!*it.label) out += "-"; else for (const char *c = it.label; *c; ++c) { std::snprintf(buf, sizeof buf, "%02x", (unsigned char)*c); out += buf; }
        out += " ";
      } else if (cmd[0] == 'd') {
        const auto &it = m[(unsigned)std::strtoul(cmd.c_str() + 2, nullptr, 10)];
        std::snprintf(buf, sizeof buf, "D%d ", it.IsDynamic() ? 1 : 0); out += buf;
      }
    }
    std::printf("%s\n", out.c_str());
  }
  return 0;
}
