// Referenz-Treiber k16_store: ORIGINAL Task/TaskStore.cpp (Scan ueber VisitDataFiles/LocalPath, Namensbildung, Sortierung, GetTask).
// Zeile: "store <extra> <n> {<relpfad-hex> <daten-hex>}*": legt die Dateien in den Datenordner, scannt, gibt je Eintrag
// Name, relativen Pfad und die geladene Aufgabe (DumpTask, zweiter Aufruf muss gleich sein) aus.
#include "k2d_dump.hpp"
// LogFile.cpp liegt nicht in der Bibliothek: LogError (nur Protokoll) als Stummel
#include "LogFile.hpp"
void LogError(std::exception_ptr) noexcept {}
#include "Task/TaskStore.cpp"
#include "LocalPath.hpp"
#include <sys/stat.h>
#include <set>

static void WriteAll(const std::string &p, const std::string &d) {
  FILE *fp = fopen(p.c_str(), "wb"); if (fp) { fwrite(d.data(), 1, d.size(), fp); fclose(fp); }
}

int main() {
  const char *td = getenv("TMPDIR"); if (!td || !*td) td = "/tmp";
  const std::string dir = std::string(td) + "/k16_store_" + std::to_string((long)getpid());
  mkdir(dir.c_str(), 0700);
  SetPrimaryDataPath(Path(dir.c_str()));
  std::string line;
  while (std::getline(std::cin, line)) {
    auto f = SplitS(line, ' ');
    const bool extra = f[1] == "1";
    const unsigned n = (unsigned)strtoul(f[2].c_str(), nullptr, 10);
    std::vector<std::string> files; std::set<std::string, std::greater<>> dirs;
    for (unsigned i = 0; i < n; ++i) {
      const std::string rel = Txt(f[3 + 2 * i]);
      for (size_t p = rel.find('/'); p != std::string::npos; p = rel.find('/', p + 1)) {
        const std::string d = dir + "/" + rel.substr(0, p);
        mkdir(d.c_str(), 0700); dirs.insert(d);
      }
      WriteAll(dir + "/" + rel, Txt(f[4 + 2 * i]));
      files.push_back(dir + "/" + rel);
    }
    TaskStore store;
    store.Scan(extra);
    printf("STORE %u", store.Size());
    TaskBehaviour tb; tb.SetDefaults();
    for (unsigned i = 0; i < store.Size(); ++i) {
      printf(" ["); HX(store.GetName(i)); printf("|");
      const std::string path = store.GetPath(i).c_str();
      HX(path.compare(0, dir.size() + 1, dir + "/") == 0 ? path.substr(dir.size() + 1) : path); printf("|");
      const OrderedTask *t = store.GetTask(i, tb, nullptr);
      if (!t) printf("NULL"); else DumpTask(*t);
      const OrderedTask *t2 = store.GetTask(i, tb, nullptr);
      printf("|%d]", (int)(t == t2));
    }
    printf("\n");
    for (const auto &p : files) remove(p.c_str());
    for (const auto &d : dirs) rmdir(d.c_str());
  }
  rmdir(dir.c_str());
  return 0;
}
