// SPDX-License-Identifier: GPL-2.0-or-later
// Übersetzt aus OpenSoar/XCSoar (Copyright The XCSoar Project)
// Treiber k9_operation (C++-Referenz): src/Operation (Proxy/Sub/NoCancel/Pluggable/Verbose/Message, Null/Quiet, SetError).
// Eine Zeile = ein Szenario: "ch <Schichten|-> ops" | "sa <L|Q|M|V> ops" | "pl ops"; Operationen durch Leerzeichen,
// Argumente durch ':' (Hex; Texte als Hex-Bytes, "-" = leer). Ausgabe: Ergebnis je Operation, '|', Ereignisprotokoll.
// Dialog (ShowMessageBox) und Fortschrittsfenster (ProgressGlue) sind Attrappen, die ins Protokoll schreiben.
#include "Operation/SubOperationEnvironment.cpp"
#include "Operation/PluggableOperationEnvironment.cpp"
#include "Operation/VerboseOperationEnvironment.cpp"
#include "Operation/MessageOperationEnvironment.cpp"
#include "Operation/Operation.cpp"
#include "Operation/NoCancelOperationEnvironment.cpp"
#include "Operation/Operation.hpp"
#include "Operation/NoCancelOperationEnvironment.hpp"
#include "Operation/PluggableOperationEnvironment.hpp"
#include "ProgressGlue.hpp"
#include "Dialogs/Message.hpp"
#include <cstdio>
#include <cstdint>
#include <cstring>
#include <cstdlib>
#include <iostream>
#include <sstream>
#include <string>
#include <vector>
#include <functional>
#include <stdexcept>

static std::vector<std::string> LOG;
static std::vector<std::string> KEEP; /* Lebensdauer der geworfenen const char * */

static uint64_t X(const std::string &s) { return s.empty() ? 0 : std::strtoull(s.c_str(), nullptr, 16); }
static std::string TXT(const std::string &s) { std::string r; if (s == "-") return r; for (size_t i = 0; i + 1 < s.size(); i += 2) r += (char)std::strtol(s.substr(i, 2).c_str(), nullptr, 16); return r; }
static std::string HEX(const std::string &s) { if (s.empty()) return "-"; std::string r; char b[4]; for (unsigned char c : s) { std::snprintf(b, sizeof b, "%02x", c); r += b; } return r; }
static std::string H(uint64_t v) { char b[24]; std::snprintf(b, sizeof b, "%llx", (unsigned long long)v); return b; }
void k9_sleep_ms(unsigned ms) noexcept { LOG.push_back("Z" + H(ms)); }

void ProgressGlue::Create(const char *text) noexcept { LOG.push_back(text ? "GC" + HEX(text) : std::string("GC.")); }
void ProgressGlue::Close() noexcept { LOG.push_back("GX"); }
void ProgressGlue::SetValue(unsigned v) noexcept { LOG.push_back("GV" + H(v)); }
void ProgressGlue::SetRange(unsigned v) noexcept { LOG.push_back("GR" + H(v)); }
int ShowMessageBox(const char *text, const char *, unsigned) noexcept { LOG.push_back("M" + HEX(text)); return 0; }

struct Rec final : OperationEnvironment {
  bool cancelled = false;
  std::function<void()> handler;
  bool IsCancelled() const noexcept override { return cancelled; }
  void SetCancelHandler(std::function<void()> h) noexcept override { LOG.push_back("H"); handler = std::move(h); }
  void Sleep(std::chrono::steady_clock::duration d) noexcept override { LOG.push_back("S" + H((uint64_t)std::chrono::duration_cast<std::chrono::nanoseconds>(d).count())); }
  void SetErrorMessage(const char *t) noexcept override { LOG.push_back("E" + HEX(t)); }
  void SetText(const char *t) noexcept override { LOG.push_back("T" + HEX(t)); }
  void SetProgressRange(unsigned r) noexcept override { LOG.push_back("R" + H(r)); }
  void SetProgressPosition(unsigned p) noexcept override { LOG.push_back("P" + H(p)); }
};

struct Foo { virtual ~Foo() = default; };

[[noreturn]] static void thr(const std::vector<std::string> &c, size_t i) {
  const char k = c[i][0]; const std::string rest = c[i].substr(1);
  if (k == 'C') { KEEP.push_back(TXT(rest)); throw KEEP.back().c_str(); }
  if (k == 'O') throw 7;
  if (i + 1 < c.size()) {
    try { thr(c, i + 1); } catch (...) {
      if (k == 'S') std::throw_with_nested(std::runtime_error(TXT(rest)));
      std::throw_with_nested(Foo());
    }
  }
  throw std::runtime_error(TXT(rest));
}

static std::exception_ptr chain(const std::string &s) {
  std::vector<std::string> c; size_t a = 0, q;
  while ((q = s.find(',', a)) != std::string::npos) { c.push_back(s.substr(a, q - a)); a = q + 1; }
  c.push_back(s.substr(a));
  try { thr(c, 0); } catch (...) { return std::current_exception(); }
  return nullptr;
}

static std::string OUT;

static std::vector<std::string> split(const std::string &s, char ch) {
  std::vector<std::string> v; size_t a = 0, q;
  while ((q = s.find(ch, a)) != std::string::npos) { v.push_back(s.substr(a, q - a)); a = q + 1; }
  v.push_back(s.substr(a));
  return v;
}

static bool common(OperationEnvironment &env, const std::string &op, const std::vector<std::string> &a) {
  if (op == "c") OUT += env.IsCancelled() ? "c1" : "c0";
  else if (op == "h") { const unsigned id = (unsigned)X(a[0]); env.SetCancelHandler([id] { LOG.push_back("F" + H(id)); }); OUT += 'h'; }
  else if (op == "z") { env.Sleep(std::chrono::nanoseconds((int64_t)X(a[0]))); OUT += 'z'; }
  else if (op == "e") { env.SetErrorMessage(TXT(a[0]).c_str()); OUT += 'e'; }
  else if (op == "x") { env.SetError(chain(a[0])); OUT += 'x'; }
  else if (op == "t") { env.SetText(TXT(a[0]).c_str()); OUT += 't'; }
  else if (op == "r") { env.SetProgressRange((unsigned)X(a[0])); OUT += 'r'; }
  else if (op == "p") { env.SetProgressPosition((unsigned)X(a[0])); OUT += 'p'; }
  else return false;
  OUT += ' ';
  return true;
}

static bool recop(Rec &r, const std::string &op, const std::vector<std::string> &a) {
  if (op == "k") { r.cancelled = X(a[0]) != 0; OUT += 'k'; }
  else if (op == "f") { if (r.handler) { r.handler(); OUT += "f1"; } else OUT += "f0"; }
  else return false;
  OUT += ' ';
  return true;
}

static void run_chain(Rec &rec, const std::vector<std::string> &layers, size_t i, OperationEnvironment &env, const std::vector<std::string> &ops) {
  if (i == layers.size()) {
    for (const auto &o : ops) {
      auto p = split(o, ':'); std::vector<std::string> a(p.begin() + 1, p.end());
      if (!common(env, p[0], a) && !recop(rec, p[0], a)) OUT += "? ";
    }
    return;
  }
  auto p = split(layers[i], ':');
  if (p[0] == "P") { ProxyOperationEnvironment e(env); run_chain(rec, layers, i + 1, e, ops); }
  else if (p[0] == "S") { SubOperationEnvironment e(env, (unsigned)X(p[1]), (unsigned)X(p[2])); run_chain(rec, layers, i + 1, e, ops); }
  else { NoCancelOperationEnvironment e(env); run_chain(rec, layers, i + 1, e, ops); }
}

int main() {
  std::string line;
  while (std::getline(std::cin, line)) {
    LOG.clear(); OUT.clear();
    std::istringstream is(line); std::vector<std::string> t; std::string w;
    while (is >> w) t.push_back(w);
    if (t.empty()) { std::cout << "|\n"; continue; }
    Rec *rec = new Rec();
    if (t[0] == "ch") {
      std::vector<std::string> layers; if (t[1] != "-") layers = split(t[1], ',');
      run_chain(*rec, layers, 0, *rec, std::vector<std::string>(t.begin() + 2, t.end()));
    } else if (t[0] == "sa") {
      NullOperationEnvironment nul; QuietOperationEnvironment qu; MessageOperationEnvironment ms; VerboseOperationEnvironment vb;
      for (size_t i = 2; i < t.size(); ++i) {
        auto p = split(t[i], ':'); std::vector<std::string> a(p.begin() + 1, p.end());
        OperationEnvironment *env = t[1] == "L" ? (OperationEnvironment *)&nul : t[1] == "Q" ? (OperationEnvironment *)&qu : t[1] == "M" ? (OperationEnvironment *)&ms : (OperationEnvironment *)&vb;
        if (p[0] == "u" && t[1] == "V") { vb.UpdateLayout(); OUT += "u "; }
        else if (p[0] == "d" && t[1] == "V") { vb.Hide(); OUT += "d "; }
        else if (!common(*env, p[0], a)) OUT += "? ";
      }
    } else {
      Rec ra, rb; PluggableOperationEnvironment pl;
      for (size_t i = 1; i < t.size(); ++i) {
        auto p = split(t[i], ':'); std::vector<std::string> a(p.begin() + 1, p.end());
        const std::string &op = p[0];
        if (op == "ga") { pl.SetOperationEnvironment(ra); OUT += "ga "; }
        else if (op == "gb") { pl.SetOperationEnvironment(rb); OUT += "gb "; }
        else if (op == "gn") { pl.SetOperationEnvironment(nullptr); OUT += "gn "; }
        else if (op == "ka" || op == "kb" || op == "fa" || op == "fb") { if (!recop(op.back() == 'a' ? ra : rb, op.substr(0, 1), a)) OUT += "? "; }
        else if (!common(pl, op, a)) OUT += "? ";
      }
    }
    OUT += '|';
    for (size_t i = 0; i < LOG.size(); ++i) { if (i) OUT += ','; OUT += LOG[i]; }
    std::cout << OUT << "\n";
  }
}
