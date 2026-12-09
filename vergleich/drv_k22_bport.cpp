// Referenz-Treiber k22 (BufferedPort): ruft die ORIGINAL-Quelle src/Device/Port/BufferedPort.cpp (per #include) einstaengig auf.
// thread/Cond.hxx und die Uhr sind Attrappen (ref/k22_stub, ref/vt): WaitRead ohne Daten laesst die virtuelle Uhr ablaufen.
// Zeilen (Antwort je Zeile):  d HEX  (DataReceived) | r N (Read) | w MS (WaitRead) | f | s | g | h 0|1 (Rueckgabe des Handlers)
#include <cstdio>
#include <cstdlib>
#include <cstring>
#include <string>
#include <vector>
#include "Device/Port/BufferedPort.hpp"
#include "Device/Error.hpp"
#include "Operation/Cancelled.hpp"
#include "Device/Port/BufferedPort.cpp"

struct H : DataHandler {
  bool ret = true; unsigned calls = 0; size_t bytes = 0;
  bool DataReceived(std::span<const std::byte> s) noexcept override { ++calls; bytes += s.size(); return ret; }
};
struct TP : BufferedPort {
  using BufferedPort::BufferedPort;
  PortState GetState() const noexcept override { return PortState::READY; }
  std::size_t Write(std::span<const std::byte> s) override { return s.size(); }
  bool Drain() override { return true; }
  void SetBaudrate(unsigned) override {}
  unsigned GetBaudrate() const noexcept override { return 0; }
};
static std::string Hex(const std::vector<unsigned char> &v) { if (v.empty()) return "-"; std::string r; char b[3]; for (unsigned char c : v) { snprintf(b, 3, "%02x", c); r += b; } return r; }

int main() {
  H h; TP p(nullptr, h);
  char line[70000];
  while (fgets(line, sizeof line, stdin)) {
    char c[8] = {0}; static char a[66000]; a[0] = 0;
    if (sscanf(line, "%7s %65999s", c, a) < 1) continue;
    std::string out;
    long long t0 = w8c_vnow_ns();
    if (!strcmp(c, "d")) {
      std::vector<unsigned char> v; if (strcmp(a, "-")) for (size_t i = 0; i + 1 < strlen(a); i += 2) v.push_back((unsigned char)strtoul(std::string(a + i, 2).c_str(), nullptr, 16));
      bool r = p.DataReceived(std::span<const std::byte>((const std::byte *)v.data(), v.size()));
      out = std::string("D ") + (r ? "1" : "0");
    } else if (!strcmp(c, "r")) {
      std::vector<unsigned char> v(atoi(a));
      size_t n = p.Read(std::span<std::byte>((std::byte *)v.data(), v.size())); v.resize(n);
      out = "R " + Hex(v);
    } else if (!strcmp(c, "w")) {
      try { p.WaitRead(std::chrono::milliseconds(atoll(a))); out = "OK"; }
      catch (const OperationCancelled &) { out = "C"; }
      catch (const DeviceTimeout &e) { out = std::string("T:") + e.what(); }
    } else if (!strcmp(c, "f")) { p.Flush(); out = "F"; }
    else if (!strcmp(c, "s")) { out = std::string("S ") + (p.StopRxThread() ? "1" : "0"); }
    else if (!strcmp(c, "g")) { out = std::string("G ") + (p.StartRxThread() ? "1" : "0"); }
    else if (!strcmp(c, "h")) { h.ret = atoi(a) != 0; out = "H"; }
    else out = "?";
    printf("%s | avail=%zu run=%d hcalls=%u hbytes=%zu dt=%lld\n", out.c_str(), p.buffer.GetAvailable(), (int)p.running, h.calls, h.bytes, (w8c_vnow_ns() - t0) / 1000000);
    fflush(stdout);
  }
  return 0;
}
