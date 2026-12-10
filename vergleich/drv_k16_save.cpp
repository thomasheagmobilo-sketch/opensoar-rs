// Referenz-Treiber k16_save: ORIGINAL Task/Serialiser.cpp + Task/SaveFile.cpp (SaveTask) + Task/DefaultTask.cpp (LoadDefaultTask).
// Eingabe: "save <xml-hex>" liest die Aufgabe mit TaskFile::GetTask (.tsk), schreibt sie mit SaveTask, gibt die Datei als Hex aus
// und die Rundreise (lesen -> schreiben) als "same" oder Hex. "def <typ> <xml-hex|->" ruft LoadDefaultTask mit Default.tsk im Datenordner.
#include "k2d_dump.hpp"
#include "Task/Serialiser.cpp"
#include "Task/SaveFile.cpp"
#include "Task/DefaultTask.cpp"
#include "LocalPath.hpp"
#include <sys/stat.h>

static std::string ReadAll(const std::string &p) {
  std::string r; FILE *fp = fopen(p.c_str(), "rb"); if (!fp) return r;
  char buf[4096]; size_t n; while ((n = fread(buf, 1, sizeof buf, fp)) > 0) r.append(buf, n); fclose(fp); return r;
}
static void WriteAll(const std::string &p, const std::string &d) {
  FILE *fp = fopen(p.c_str(), "wb"); if (fp) { fwrite(d.data(), 1, d.size(), fp); fclose(fp); }
}

int main() {
  const char *td = getenv("TMPDIR"); if (!td || !*td) td = "/tmp";
  const std::string dir = std::string(td) + "/k16_ref_" + std::to_string((long)getpid());
  mkdir(dir.c_str(), 0700);
  SetPrimaryDataPath(Path(dir.c_str()));
  const std::string in = dir + "/in.tsk", out = dir + "/out.tsk", out2 = dir + "/out2.tsk", def = dir + "/Default.tsk";
  std::string line;
  while (std::getline(std::cin, line)) {
    auto f = SplitS(line, ' ');
    TaskBehaviour tb; tb.SetDefaults();
    if (f[0] == "save") {
      WriteAll(in, Txt(f[1]));
      auto task = TaskFile::GetTask(Path(in.c_str()), tb, nullptr, 0);
      if (!task) printf("NOTASK");
      else {
        SaveTask(Path(out.c_str()), *task);
        const std::string a = ReadAll(out);
        printf("SAVE "); HX(a);
        auto t2 = TaskFile::GetTask(Path(out.c_str()), tb, nullptr, 0);
        if (!t2) printf(" RT=NOTASK");
        else {
          SaveTask(Path(out2.c_str()), *t2);
          const std::string b = ReadAll(out2);
          if (a == b) printf(" RT=same"); else { printf(" RT="); HX(b); }
        }
      }
    } else if (f[0] == "def") {
      tb.task_type_default = (TaskFactoryType)strtoul(f[1].c_str(), nullptr, 10);
      if (f[2] == "-") remove(def.c_str()); else WriteAll(def, Txt(f[2]));
      auto task = LoadDefaultTask(tb, nullptr);
      DumpTask(*task);
    }
    printf("\n");
  }
  remove(in.c_str()); remove(out.c_str()); remove(out2.c_str()); remove(def.c_str());
  rmdir(dir.c_str());
  return 0;
}
