// Referenz-Treiber k22 (Dateien): ruft die ORIGINAL-Quellen src/io/FileCache.cpp, FileTransaction.cpp und FileMapping.cpp
// (per #include) auf; FileOutputStream/FileReader/Open/FileUtil kommen aus der Bibliothek. Arbeitsordner W (mkdtemp in
// $TMPDIR) wird in allen Ausgaben als "$" geschrieben. Zeilen (Namen/Zahlen Klartext, Inhalte Hex, "-" = leer), Antwort je Zeile:
//   mk NAME HEX | mkd NAME | mt NAME SEKUNDEN | rm NAME | rmd NAME | chm NAME OKTAL | sparse NAME GROESSE | ls PRAEFIX | cat NAME
//   fc_new ORDNER | fc_save NAME ORIG HEX c|x | fc_load NAME ORIG | fc_flush NAME
//   ft_new ID ZIEL | ft_tmp ID | ft_write ID HEX | ft_commit ID | ft_abandon ID | ft_end ID | ft_set ID ZIEL
//   fc_save ... k (Strom bleibt offen) | fo_write HEX | fo_commit | fo_end | md NAME (Dateimodus oktal) ; Zusatz an c|k|x: Zahl = RLIMIT_FSIZE waehrend Save+Schreiben (z. B. c120)
//   fm NAME
#include <algorithm>
#include <cstdio>
#include <cstdlib>
#include <cstring>
#include <cstdint>
#include <filesystem>
#include <memory>
#include <map>
#include <stdexcept>
#include <string>
#include <vector>
#include <dirent.h>
#include <fcntl.h>
#include <unistd.h>
#include <sys/stat.h>
#include <sys/time.h>
#include <sys/resource.h>
#include <csignal>
#include "system/Path.hpp"
#include "system/FileUtil.hpp"
#include "io/Reader.hxx"
#include "io/FileReader.hxx"
#include "io/FileOutputStream.hxx"
#include "util/SpanCast.hxx"
#include "io/FileCache.hpp"
#include "io/FileTransaction.hpp"
#include "io/FileMapping.hpp"

#include "io/FileCache.cpp"
#include "io/FileTransaction.cpp"
#include "io/FileMapping.cpp"

static std::string W;
static std::string Txt(const std::string &s){
  if (s == "-") return std::string();
  std::string r; for (size_t i = 0; i + 1 < s.size(); i += 2) r.push_back((char)strtoul(s.substr(i, 2).c_str(), nullptr, 16));
  return r;
}
static std::string Hex(const std::string &s){ if (s.empty()) return "-"; std::string r; char b[3]; for (unsigned char c : s) { snprintf(b, 3, "%02x", c); r += b; } return r; }
static std::string Norm(std::string s){
  for (size_t p; (p = s.find(W)) != std::string::npos;) s.replace(p, W.size(), "$");
  return s;
}
static std::string P(const std::string &n){ return W + "/" + n; }

static void Walk(const std::string &rel, std::vector<std::string> &out){
  DIR *d = opendir(P(rel).c_str()); if (!d) return;
  while (dirent *e = readdir(d)) {
    std::string n = e->d_name; if (n == "." || n == "..") continue;
    std::string r = rel.empty() ? n : rel + "/" + n;
    struct stat st; if (lstat(P(r).c_str(), &st) < 0) continue;
    if (S_ISDIR(st.st_mode)) { out.push_back("d:" + r); Walk(r, out); }
    else out.push_back("f:" + r + ":" + std::to_string((long long)st.st_size));
  }
  closedir(d);
}

int main() {
  const char *td = getenv("TMPDIR"); std::string base = td && *td ? td : "/tmp";
  std::string tpl = base + "/k22f.XXXXXX"; std::vector<char> tb(tpl.begin(), tpl.end()); tb.push_back(0);
  if (!mkdtemp(tb.data())) return 1;
  W = tb.data();
  std::unique_ptr<FileCache> fc;
  std::unique_ptr<FileTransaction> ft[8];
  std::unique_ptr<FileOutputStream> fo;
  signal(SIGXFSZ, SIG_IGN);
  static char cmd[16], a1[40000], a2[40000], a3[40000], a4[16];
  static char line[130000];
  while (fgets(line, sizeof line, stdin)) {
    a1[0] = a2[0] = a3[0] = a4[0] = 0;
    int n = sscanf(line, "%15s %39999s %39999s %39999s %15s", cmd, a1, a2, a3, a4);
    if (n < 1) continue;
    std::string c = cmd, A1 = a1, A2 = a2, A3 = a3, A4 = a4;
    try {
      if (c == "mk") { FILE *f = fopen(P(A1).c_str(), "wb"); std::string t = Txt(A2); if (f) { if (t.size()) fwrite(t.data(), 1, t.size(), f); fclose(f); } puts(f ? "OK" : "E"); }
      else if (c == "mkd") { puts(mkdir(P(A1).c_str(), 0777) == 0 ? "OK" : "E"); }
      else if (c == "mt") { struct timeval tv[2]; tv[0].tv_sec = tv[1].tv_sec = atoll(A2.c_str()); tv[0].tv_usec = tv[1].tv_usec = 0; puts(utimes(P(A1).c_str(), tv) == 0 ? "OK" : "E"); }
      else if (c == "rm") { puts(unlink(P(A1).c_str()) == 0 ? "OK" : "E"); }
      else if (c == "rmd") { puts(rmdir(P(A1).c_str()) == 0 ? "OK" : "E"); }
      else if (c == "chm") { puts(chmod(P(A1).c_str(), (mode_t)strtoul(A2.c_str(), nullptr, 8)) == 0 ? "OK" : "E"); }
      else if (c == "sparse") { int fd = open(P(A1).c_str(), O_WRONLY | O_CREAT | O_TRUNC, 0666); bool ok = fd >= 0 && ftruncate(fd, atoll(A2.c_str())) == 0; if (fd >= 0) close(fd); puts(ok ? "OK" : "E"); }
      else if (c == "ls") { std::vector<std::string> v; Walk("", v); v.erase(std::remove_if(v.begin(), v.end(), [&](const std::string &e){ return e.compare(2, A1.size(), A1) != 0; }), v.end()); std::sort(v.begin(), v.end()); if (v.empty()) puts("-"); else { for (size_t i = 0; i < v.size(); ++i) printf("%s%s", i ? " " : "", v[i].c_str()); puts(""); } }
      else if (c == "cat") { struct stat sb; FILE *f = (stat(P(A1).c_str(), &sb) == 0 && !S_ISDIR(sb.st_mode)) ? fopen(P(A1).c_str(), "rb") : nullptr; if (!f) puts("M"); else { std::string s; char b[4096]; size_t k; while ((k = fread(b, 1, sizeof b, f)) > 0) s.append(b, k); fclose(f); puts(Hex(s).c_str()); } }
      else if (c == "fc_new") { fc = std::make_unique<FileCache>(AllocatedPath(std::string_view(P(A1)))); puts("OK"); }
      else if (c == "fc_save") {
        struct FsizeGuard { bool on; rlimit old; FsizeGuard(const std::string &a) : on(a.size() > 1) { if (on) { getrlimit(RLIMIT_FSIZE, &old); rlimit r = old; r.rlim_cur = (rlim_t)atoll(a.c_str() + 1); setrlimit(RLIMIT_FSIZE, &r); } } void Off() { if (on) { setrlimit(RLIMIT_FSIZE, &old); on = false; } } ~FsizeGuard() { Off(); } } guard(A4);
        auto os = fc->Save(A1.c_str(), Path(P(A2).c_str()));
        std::string t = Txt(A3); if (t.size()) os->Write(AsBytes(std::string_view(t)));
        guard.Off();
        if (A4[0] == 'c') os->Commit();
        else if (A4[0] == 'k') fo = std::move(os);
        puts("OK");
      }
      else if (c == "fo_write") { if (!fo) puts("N"); else { std::string t = Txt(A1); if (t.size()) fo->Write(AsBytes(std::string_view(t))); puts("OK"); } }
      else if (c == "fo_commit") { if (!fo) puts("N"); else { fo->Commit(); fo.reset(); puts("OK"); } }
      else if (c == "fo_end") { fo.reset(); puts("OK"); }
      else if (c == "md") { struct stat sb; if (stat(P(A1).c_str(), &sb) != 0) puts("M"); else printf("%o\n", (unsigned)(sb.st_mode & 0777)); }
      else if (c == "fc_load") {
        auto r = fc->Load(A1.c_str(), Path(P(A2).c_str()));
        if (!r) puts("N"); else { std::string s; std::byte b[4096]; size_t k; while ((k = r->Read(std::span<std::byte>(b, sizeof b))) > 0) s.append((const char *)b, k); printf("R:%s\n", Hex(s).c_str()); }
      }
      else if (c == "fc_flush") { fc->Flush(A1.c_str()); puts("OK"); }
      else if (c == "ft_new") { ft[atoi(A1.c_str()) & 7] = std::make_unique<FileTransaction>(Path(P(A2).c_str())); puts("OK"); }
      else if (c == "ft_tmp") { std::string t = ft[atoi(A1.c_str()) & 7]->GetTemporaryPath().c_str(); puts(Norm(t).c_str()); }
      else if (c == "ft_write") { std::string t = ft[atoi(A1.c_str()) & 7]->GetTemporaryPath().c_str(); FILE *f = fopen(t.c_str(), "ab"); std::string d = Txt(A2); if (f) { if (d.size()) fwrite(d.data(), 1, d.size(), f); fclose(f); } puts(f ? "OK" : "E"); }
      else if (c == "ft_commit") { ft[atoi(A1.c_str()) & 7]->Commit(); puts("OK"); }
      else if (c == "ft_abandon") { ft[atoi(A1.c_str()) & 7]->Abandon(); puts("OK"); }
      else if (c == "ft_end") { ft[atoi(A1.c_str()) & 7].reset(); puts("OK"); }
      else if (c == "ft_set") { ft[atoi(A1.c_str()) & 7]->SetPath(Path(P(A2).c_str())); puts("OK"); }
      else if (c == "fm") {
        FileMapping m{Path(P(A1).c_str())};
        std::span<const std::byte> s = m; std::string head((const char *)s.data(), std::min<size_t>(32, s.size())), tail((const char *)s.data() + s.size() - std::min<size_t>(32, s.size()), std::min<size_t>(32, s.size()));
        printf("OK %zu %s %s\n", (size_t)s.size(), Hex(head).c_str(), Hex(tail).c_str());
      }
      else puts("?");
    } catch (const std::exception &e) {
      std::string m = Norm(e.what());
#ifdef __APPLE__
      // macOS meldet mmap auf ein Verzeichnis als EINVAL, Linux/Android als ENODEV: auf den Android-Wert normieren
      if (c == "fm") { size_t q = m.rfind(": Invalid argument"); if (q != std::string::npos) m.replace(q, 18, std::string(": ") + strerror(ENODEV)); }
#endif
      printf("E:%s\n", m.c_str());
    }
    fflush(stdout);
  }
  ft[0].reset();
  for (auto &x : ft) x.reset();
  std::error_code ec; std::filesystem::permissions(W, std::filesystem::perms::owner_all, ec); std::filesystem::remove_all(W, ec);
  return 0;
}
