// Referenz-Treiber k22 (TTYEnumerator): ruft die ORIGINAL-Quelle src/Device/Port/TTYEnumerator.cpp (per #include) auf, aber gegen ein
// Testverzeichnis statt /dev: opendir("/dev") -> opendir("./dv"), "/dev/%s" -> "./dv/%s" (gleiche Laenge 5, damit die Kuerzung bei
// 64 Byte unveraendert greift); Arbeitsverzeichnis = Wegwerf-Ordner unter $TMPDIR.  Ausgabe: Pfade mit "/dev/" statt "./dv/", sortiert.
// Zeilen: mkdv | rmdv | mk NAMEHEX ART (c = Symlink auf /dev/null, f = Datei, d = Ordner, b = ins Leere, n = Symlink auf Datei) | rm NAMEHEX | enum
#include <cstdio>
#include <cstdlib>
#include <cstring>
#include <cstdarg>
#include <algorithm>
#include <filesystem>
#include <string>
#include <vector>
#include <dirent.h>
#include <fcntl.h>
#include <unistd.h>
#include <sys/stat.h>
#include "util/CharUtil.hxx"
#include "util/StringCompare.hxx"
#include "system/FileUtil.hpp"
#include "system/Path.hpp"

static DIR *k22_opendir(const char *p) { return opendir(strcmp(p, "/dev") == 0 ? "./dv" : "./?"); }
static int k22_snprintf(char *b, size_t n, const char *fmt, const char *name) {
  if (strcmp(fmt, "/dev/%s") != 0) abort();
  return snprintf(b, n, "./dv/%s", name);
}
#define opendir(p) k22_opendir(p)
#define snprintf(b, n, f, x) k22_snprintf(b, n, f, x)
#include "Device/Port/TTYEnumerator.hpp"
#include "Device/Port/TTYEnumerator.cpp"
#undef opendir
#undef snprintf

static std::string Nm(const std::string &s) { std::string r; for (size_t i = 0; i + 1 < s.size(); i += 2) r.push_back((char)strtoul(s.substr(i, 2).c_str(), nullptr, 16)); return r; }

int main() {
  const char *td = getenv("TMPDIR"); std::string base = td && *td ? td : "/tmp";
  std::string tpl = base + "/k22t.XXXXXX"; std::vector<char> tb(tpl.begin(), tpl.end()); tb.push_back(0);
  if (!mkdtemp(tb.data())) return 1;
  std::string W = tb.data();
  if (chdir(W.c_str()) != 0) return 1;
  char cmd[16], a1[400], a2[16]; char line[2000];
  while (fgets(line, sizeof line, stdin)) {
    a1[0] = a2[0] = 0;
    if (sscanf(line, "%15s %399s %15s", cmd, a1, a2) < 1) continue;
    std::string c = cmd;
    if (c == "mkdv") puts(mkdir("dv", 0777) == 0 ? "OK" : "E");
    else if (c == "rmdv") { std::error_code ec; std::filesystem::remove_all("dv", ec); puts("OK"); }
    else if (c == "mk") {
      std::string p = "dv/" + Nm(a1); std::string k = a2; bool ok;
      if (k == "c") ok = symlink("/dev/null", p.c_str()) == 0;
      else if (k == "f") { int fd = open(p.c_str(), O_WRONLY | O_CREAT | O_TRUNC, 0666); ok = fd >= 0; if (ok) close(fd); }
      else if (k == "d") ok = mkdir(p.c_str(), 0777) == 0;
      else if (k == "b") ok = symlink("/nonexistent/k22", p.c_str()) == 0;
      else { int fd = open("regular", O_WRONLY | O_CREAT, 0666); if (fd >= 0) close(fd); ok = symlink("../regular", p.c_str()) == 0; }
      puts(ok ? "OK" : "E");
    }
    else if (c == "rm") { std::string p = "dv/" + Nm(a1); puts((unlink(p.c_str()) == 0 || rmdir(p.c_str()) == 0) ? "OK" : "E"); }
    else if (c == "enum") {
      TTYEnumerator e;
      if (e.HasFailed()) { puts("FAILED"); fflush(stdout); continue; }
      std::vector<std::string> v;
      while (const char *p = e.Next()) { std::string s = p; if (s.compare(0, 5, "./dv/") == 0) s = "/dev/" + s.substr(5); v.push_back(s); }
      std::sort(v.begin(), v.end());
      if (v.empty()) puts("-"); else { for (size_t i = 0; i < v.size(); ++i) printf("%s%s", i ? " " : "", v[i].c_str()); puts(""); }
    }
    else puts("?");
    fflush(stdout);
  }
  std::error_code ec; std::filesystem::remove_all(W, ec);
  return 0;
}
