// Referenz-Treiber (Welle k26, Modul k26_layout): InfoBoxes/InfoBoxLayout.cpp direkt aus dem Original.
// Eingabe: "L links oben rechts unten geometrie" (Calculate) oder "B geometrie quer index" (GetBorder).
#include "InfoBoxes/InfoBoxLayout.cpp"
#include <cstdio>
#include <iostream>
#include <sstream>
#include <string>
int main() {
  std::string line;
  while (std::getline(std::cin, line)) {
    std::istringstream is(line);
    std::string op; is >> op;
    if (op == "L") {
      long long l, t, r, b; int g;
      is >> l >> t >> r >> b >> g;
      PixelRect rc((int)l, (int)t, (int)r, (int)b);
      auto L = InfoBoxLayout::Calculate(rc, (InfoBoxSettings::Geometry)(uint8_t)g);
      std::printf("%d %d %u %u %u %d %d %d %d %d %d %d %d", (int)L.geometry, (int)L.landscape, L.control_size.width, L.control_size.height, L.count,
                  L.vario.left, L.vario.top, L.vario.right, L.vario.bottom, L.remaining.left, L.remaining.top, L.remaining.right, L.remaining.bottom);
      for (unsigned i = 0; i < L.count; i++)
        std::printf(" %d,%d,%d,%d", L.positions[i].left, L.positions[i].top, L.positions[i].right, L.positions[i].bottom);
      std::printf(" %d\n", (int)L.HasVario());
    } else if (op == "B") {
      int g, q; unsigned i;
      is >> g >> q >> i;
      std::printf("%d\n", InfoBoxLayout::GetBorder((InfoBoxSettings::Geometry)(uint8_t)g, q != 0, i));
    } else { std::printf("FEHLER Op %s\n", op.c_str()); return 1; }
  }
  return 0;
}
