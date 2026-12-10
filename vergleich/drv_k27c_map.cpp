// Referenz-Treiber k27c_map: ORIGINAL Input/InputEventsMap.cpp (Referenzstand), Aussenwelt aus ref/k27c_stub.
// Eingabezeile: <ereignis> <misc hex|-> <Zustand...>, jede Zeile vollstaendig. Ausgabe: Einstellungen | Aufrufe (hex).
#include "k27c_welt.hpp"
#include "Input/InputEventsMap.cpp"
#include <iostream>
#include <vector>

int main() {
  std::string line;
  while (std::getline(std::cin, line)) {
    std::vector<std::string> t;
    for (size_t p = 0; p <= line.size();) { size_t q = line.find(' ', p); if (q == std::string::npos) q = line.size(); t.push_back(line.substr(p, q - p)); p = q + 1; }
    std::string misc;
    if (t[1] != "-") for (size_t i = 0; i + 1 < t[1].size(); i += 2) misc.push_back((char)strtoul(t[1].substr(i, 2).c_str(), nullptr, 16));
    size_t i = 1;
    auto n = [&] { return (int)strtol(t[++i].c_str(), nullptr, 10); };
    auto d = [&] { return strtod(t[++i].c_str(), nullptr); };
    auto &m = CommonInterface::map;
    m.auto_zoom_enabled = n(); m.circle_zoom_enabled = n();
    W.showmap = n(); W.hasmap = n(); W.active = n(); W.mappan = n(); W.valid = n(); W.list = n(); W.circling = n(); W.panning = n();
    W.ox = n(); W.oy = n(); W.scale = n(); W.mapscale = d(); W.vmin = d(); W.dist = d();
    CommonInterface::ui.display_mode = W.circling ? DisplayMode::CIRCLING : DisplayMode::CRUISE;
    k27c_log.clear();
    if (t[0] == "eventZoom") InputEvents::eventZoom(misc.c_str());
    else if (t[0] == "eventPan") InputEvents::eventPan(misc.c_str());
    else { puts("BAD"); continue; }
    printf("%d %d | ", (int)m.auto_zoom_enabled, (int)m.circle_zoom_enabled);
    if (k27c_log.empty()) printf("-"); else for (unsigned char ch : k27c_log) printf("%02x", ch);
    printf("\n");
  }
  return 0;
}
