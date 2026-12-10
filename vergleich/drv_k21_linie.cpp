// Referenz-Treiber k21_linie: ORIGINAL Device/Util/LineSplitter.cpp (PortLineSplitter). Befehle: n (neuer Zerleger) | d <hex> (Bytes empfangen).
// Ausgabe: Rueckgabewert von DataReceived und die gemeldeten Zeilen (hex, durch ',' getrennt). Eine Zeile beginnend mit 'X' bricht ab (Rueckgabe false).
#include <string>
#include <string_view>
#include <span>
#include <memory>
#include <cstdio>
#include <cstdlib>
#include <cstring>
#include <cassert>
#include <iostream>
#include <algorithm>
#include "Device/Util/LineSplitter.hpp"

using namespace std;
#include "Device/Util/LineSplitter.cpp"

static void HX(const string &s){ if (s.empty()) { printf("-"); return; } for (unsigned char c : s) printf("%02x", c); }
static string Txt(const string &s){
  if (s == "-") return string();
  string r; for (size_t i = 0; i + 1 < s.size(); i += 2) r.push_back((char)strtoul(s.substr(i, 2).c_str(), nullptr, 16));
  return r;
}
static string g_lines; static bool g_first;
struct T final : PortLineSplitter {
  bool LineReceived(const char *line) noexcept override {
    if (!g_first) g_lines += ','; g_first = false;
    size_t n = strlen(line);
    static const char *hexd = "0123456789abcdef";
    if (n == 0) g_lines += '-';
    for (size_t i = 0; i < n; i++) { g_lines += hexd[(unsigned char)line[i] >> 4]; g_lines += hexd[(unsigned char)line[i] & 15]; }
    return line[0] != 'X';
  }
};

int main() {
  string line; auto sp = make_unique<T>();
  while (getline(cin, line)) {
    if (line == "n") { sp = make_unique<T>(); printf("N\n"); continue; }
    string d = Txt(line.substr(2));
    g_lines.clear(); g_first = true;
    bool (*volatile fn)(PortLineSplitter *, std::span<const std::byte>) = [](PortLineSplitter *p, std::span<const std::byte> s) { return p->DataReceived(s); };
    bool r = fn(sp.get(), std::span<const std::byte>((const std::byte *)d.data(), d.size()));
    printf("%d %s\n", (int)r, g_lines.empty() ? "-" : g_lines.c_str());
  }
  return 0;
}
