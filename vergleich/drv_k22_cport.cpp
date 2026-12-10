// Referenz-Treiber k22 (ConfiguredPort): ruft die ORIGINAL-Quelle src/Device/Port/ConfiguredPort.cpp auf (woertliche Kopie in
// ref/k22c_stub, damit ihre #include "UDPPort.hpp" usw. die Aufzeichner-Attrappen dort treffen; wird von bau_drv.sh kopiert).
// Echt: DeviceConfig (Device/Config.hpp), Auswahl/Fehlertexte/PTY-Dateisystemzugriffe.  Attrappen: TTY-/UDP-/TCP-/TCPClient-/K6Bt-Port.
// Ohne ANDROID, _WIN32, NDEBUG-frei (DumpPort-Zweig entfaellt).  Arbeitsordner = Wegwerf-Ordner unter $TMPDIR, relative Pfade.
// Zeilen: open TYP BAUD K6BT(0/1) IP PORT PFAD | mkd NAME | mkf NAME   ("-" = leer)
#define PN_ANDROID_AUS
#include "plattform_nachstellen.h"
#ifndef NDEBUG
#define NDEBUG 1
#endif
#include <cstdio>
#include <cstdlib>
#include <cstring>
#include <filesystem>
#include <string>
#include <vector>
#include <fcntl.h>
#include <unistd.h>
#include <sys/stat.h>
#include <system_error>
#include "Device/Config.hpp"

// DeviceConfig::MaybeBluetooth() wie in Device/Config.cpp (HAVE_POSIX-Fassung); Config.cpp selbst braucht Asset/Language.
bool DeviceConfig::MaybeBluetooth() const noexcept {
  if (port_type == PortType::RFCOMM) return true;
  if (port_type == PortType::SERIAL && path.Contains("/rfcomm")) return true;
  return false;
}
#include "ConfiguredPort.cpp"

int main() {
  const char *td = getenv("TMPDIR"); std::string base = td && *td ? td : "/tmp";
  std::string tpl = base + "/k22c.XXXXXX"; std::vector<char> tb(tpl.begin(), tpl.end()); tb.push_back(0);
  if (!mkdtemp(tb.data())) return 1;
  std::string W = tb.data();
  if (chdir(W.c_str()) != 0) return 1;
  EventLoop el; Cares::Channel ch; DataHandler h;
  static char cmd[16], a1[200], a2[200], a3[200], a4[200], a5[200], a6[200], line[2000];
  while (fgets(line, sizeof line, stdin)) {
    a1[0] = a2[0] = a3[0] = a4[0] = a5[0] = a6[0] = 0;
    if (sscanf(line, "%15s %199s %199s %199s %199s %199s %199s", cmd, a1, a2, a3, a4, a5, a6) < 1) continue;
    std::string c = cmd;
    if (c == "mkd") puts(mkdir(a1, 0777) == 0 ? "OK" : "E");
    else if (c == "mkf") { int fd = open(a1, O_WRONLY | O_CREAT | O_TRUNC, 0666); if (fd >= 0) close(fd); puts(fd >= 0 ? "OK" : "E"); }
    else if (c == "open") {
      DeviceConfig cfg{};
      cfg.port_type = (DeviceConfig::PortType)(uint8_t)atoi(a1);
      cfg.baud_rate = (unsigned)atoll(a2);
      cfg.k6bt = atoi(a3) != 0;
      if (strcmp(a4, "-")) cfg.ip_address.SetASCII(a4);
      cfg.tcp_port = (unsigned)atoll(a5);
      if (strcmp(a6, "-")) cfg.path.SetASCII(a6);
      std::string out;
      try {
        auto p = OpenPort(el, ch, cfg, nullptr, h);
        out = p ? "OK " + p->desc : "NULL";
      } catch (const std::exception &e) { out = std::string("E:") + e.what(); }
      if (strcmp(a6, "-")) {
        struct stat st; char buf[300];
        if (lstat(a6, &st) != 0) out += " L=-";
        else if (S_ISLNK(st.st_mode)) { ssize_t n = readlink(a6, buf, sizeof buf - 1); buf[n < 0 ? 0 : n] = 0; out += std::string(" L=l:") + buf; }
        else out += S_ISDIR(st.st_mode) ? " L=d" : " L=f";
      }
      puts(out.c_str());
    }
    else puts("?");
    fflush(stdout);
  }
  std::error_code ec; std::filesystem::remove_all(W, ec);
  return 0;
}
