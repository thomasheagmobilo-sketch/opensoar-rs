// SPDX-License-Identifier: GPL-2.0-or-later
// Referenz-Treiber (Welle k25, Modul k25_console): src/Operation/ConsoleOperationEnvironment.cpp direkt aus dem Original,
// dazu Proxy/Sub/NoCancel darueber (Fortschritts-Abbildung bis zur Prozentausgabe).
// Zeile: "<Schichten|-> <Konsolenbereich hex|-> <Operationen>". Schichten (Komma): P | N | S:<start>:<ende> (Hex), aeusserste zuerst.
// Konsolenbereich = SetProgressRange DIREKT an der Konsole vor dem Aufbau der Schichten (Sub leitet den Bereich nicht weiter).
// Operationen (Leerzeichen): t:<hex> e:<hex> r:<hex> p:<hex> z:<ns hex> c h:<id>.
// Ausgabe: Ergebnisse '|' Ereignisprotokoll (O<hex> = stdout, X<hex> = stderr, Z<ms> = ::Sleep, F<id> = Abbruchhandler).
// printf/fprintf werden vor dem Einbinden des Originals auf Aufzeichnungsfunktionen umgeleitet (gleiche Formatzeichenketten).
#include <cstdio>
#include <cstdarg>
#include <cstdint>
#include <cstring>
#include <cstdlib>
#include <iostream>
#include <sstream>
#include <string>
#include <vector>
#include <functional>
static std::vector<std::string> LOG;
static std::string HEX(const std::string &s) { if (s.empty()) return "-"; std::string r; char b[4]; for (unsigned char c : s) { std::snprintf(b, sizeof b, "%02x", c); r += b; } return r; }
static std::string H(uint64_t v) { char b[24]; std::snprintf(b, sizeof b, "%llx", (unsigned long long)v); return b; }
static std::string K25FMT(const char *f, va_list ap) { char buf[512]; std::vsnprintf(buf, sizeof buf, f, ap); return buf; }
static int k25_printf(const char *f, ...) { va_list ap; va_start(ap, f); std::string s = K25FMT(f, ap); va_end(ap); LOG.push_back("O" + HEX(s)); return (int)s.size(); }
static int k25_fprintf(FILE *fp, const char *f, ...) { va_list ap; va_start(ap, f); std::string s = K25FMT(f, ap); va_end(ap); LOG.push_back((fp == stderr ? "X" : "O") + HEX(s)); return (int)s.size(); }
#define printf k25_printf
#define fprintf k25_fprintf
#include "Operation/ConsoleOperationEnvironment.cpp"
#undef printf
#undef fprintf
#include "Operation/SubOperationEnvironment.cpp"
#include "Operation/NoCancelOperationEnvironment.cpp"
#include "Operation/ProxyOperationEnvironment.cpp"
#include "Operation/Operation.cpp"
static uint64_t X(const std::string &s) { return s.empty() ? 0 : std::strtoull(s.c_str(), nullptr, 16); }
static std::string TXT(const std::string &s) { std::string r; if (s == "-") return r; for (size_t i = 0; i + 1 < s.size(); i += 2) r += (char)std::strtol(s.substr(i, 2).c_str(), nullptr, 16); return r; }
void k9_sleep_ms(unsigned ms) noexcept { LOG.push_back("Z" + H(ms)); }
static std::vector<std::string> split(const std::string &s, char ch) {
  std::vector<std::string> v; size_t a = 0, q;
  while ((q = s.find(ch, a)) != std::string::npos) { v.push_back(s.substr(a, q - a)); a = q + 1; }
  v.push_back(s.substr(a));
  return v;
}
static std::string OUT;
static ConsoleOperationEnvironment *CON;
static void ops(OperationEnvironment &env, const std::vector<std::string> &t) {
  for (size_t i = 2; i < t.size(); ++i) {
    auto p = split(t[i], ':'); const std::string &op = p[0];
    if (op == "c") OUT += env.IsCancelled() ? "c1" : "c0";
    else if (op == "h") { const unsigned id = (unsigned)X(p[1]); env.SetCancelHandler([id] { LOG.push_back("F" + H(id)); }); OUT += 'h'; }
    else if (op == "z") { env.Sleep(std::chrono::nanoseconds((int64_t)X(p[1]))); OUT += 'z'; }
    else if (op == "e") { env.SetErrorMessage(TXT(p[1]).c_str()); OUT += 'e'; }
    else if (op == "t") { env.SetText(TXT(p[1]).c_str()); OUT += 't'; }
    else if (op == "r") { env.SetProgressRange((unsigned)X(p[1])); OUT += 'r'; }
    else if (op == "p") { env.SetProgressPosition((unsigned)X(p[1])); OUT += 'p'; }
    else OUT += '?';
    OUT += ' ';
  }
}
static void run_chain(const std::vector<std::string> &layers, size_t i, OperationEnvironment &env, const std::vector<std::string> &t) {
  if (i == layers.size()) { ops(env, t); return; }
  auto p = split(layers[i], ':');
  if (p[0] == "P") { ProxyOperationEnvironment e(env); run_chain(layers, i + 1, e, t); }
  else if (p[0] == "S") { SubOperationEnvironment e(env, (unsigned)X(p[1]), (unsigned)X(p[2])); run_chain(layers, i + 1, e, t); }
  else { NoCancelOperationEnvironment e(env); run_chain(layers, i + 1, e, t); }
}
int main() {
  std::string line;
  while (std::getline(std::cin, line)) {
    LOG.clear(); OUT.clear();
    std::istringstream is(line); std::vector<std::string> t; std::string w;
    while (is >> w) t.push_back(w);
    if (t.size() < 3) { std::cout << "|\n"; continue; }
    CON = new ConsoleOperationEnvironment();   // value-init: range = 0 (im Original sonst uninitialisiert)
    if (t[1] != "-") CON->SetProgressRange((unsigned)X(t[1]));
    std::vector<std::string> layers; if (t[0] != "-") layers = split(t[0], ',');
    run_chain(layers, 0, *CON, t);
    OUT += '|';
    for (size_t i = 0; i < LOG.size(); ++i) { if (i) OUT += ','; OUT += LOG[i]; }
    std::cout << OUT << "\n";
    delete CON;
  }
}
