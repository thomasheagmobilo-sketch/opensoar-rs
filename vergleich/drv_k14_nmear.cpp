// SPDX-License-Identifier: GPL-2.0-or-later
// Übersetzt aus OpenSoar/XCSoar (Copyright The XCSoar Project)
// Prüftreiber k14 (NMEAReader): ORIGINAL Device/Util/NMEAReader.cpp (Android-Zweig der Prüfsumme) gegen den Skript-Port.
// Zeile: nr <ws[:adv[:fail]]> <cancel> <baud> <rx> <befehl>...
//  befehl: r<ms>            ReadLine (Zeitgrenze ms)
//          e<hexpraefix>:<ms>   ExpectLine
//          f                Flush
// Ausgabe res: je Befehl L<hex der Zeile> | N (nullptr), mit ';' getrennt, dann AV:<Bytes im Puffer>
#include "k14_harness.hpp"
#include "Device/Port/Port.hpp"
#include "NMEA/Checksum.hpp"
#include "time/TimeoutClock.hpp"
#include "util/StringCompare.hxx"
#include "Device/Util/NMEAReader.hpp"
#include <string.h>
#include <stdlib.h>
// Android-Maßstab: Prüfsumme über {start, asterisk}, nicht der Mac-Umweg bis zum NUL
#define PN_APPLE_AUS
#include "plattform_nachstellen.h"
#include "Device/Util/NMEAReader.cpp"

int main() {
  std::string line;
  while (std::getline(std::cin, line)) {
    std::istringstream is(line); std::vector<std::string> t; std::string w; while (is >> w) t.push_back(w);
    if (t.size() < 5) { std::puts("BAD"); continue; }
    SPort port; SEnv env; k14_setup(port, env, t);
    std::string res, exc = "-";
    PortNMEAReader reader(port, env);
    try {
      for (size_t k = 5; k < t.size(); k++) {
        const std::string &c = t[k];
        if (!res.empty()) res += ';';
        char *r = nullptr;
        if (c[0] == 'r') r = reader.ReadLine(TimeoutClock(std::chrono::milliseconds(std::strtol(c.c_str() + 1, nullptr, 10))));
        else if (c[0] == 'e') {
          size_t p = c.find(':'); std::string pre = unhex(c.substr(1, p - 1));
          r = reader.ExpectLine(pre.c_str(), TimeoutClock(std::chrono::milliseconds(std::strtol(c.c_str() + p + 1, nullptr, 10))));
        } else if (c[0] == 'f') { reader.Flush(); res += "F"; continue; }
        res += r ? "L" + hexs(r) : "N";
      }
    } K14_CATCHA(exc, res)
    res += " AV:" + std::to_string(reader.buffer.GetAvailable());
    std::puts(k14_tail(res, exc, port, env).c_str());
  }
  return 0;
}
