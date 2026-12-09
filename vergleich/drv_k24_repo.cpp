// Referenz-Treiber (Welle k24, Modul k24_repo): Repository/Parser.cpp + FileRepository.cpp der Originale.
// Zeile:  repo <Hex der Repository-Datei | -> {<Hex des Suchnamens | ->}*
// Die Datei wird an '\n' in Zeilen geteilt (ohne '\n'); die letzte Zeile ohne '\n' zaehlt, ein leerer Rest nicht.
// Ausgabe: R<ok> N<Anzahl> {F<name>|<desc>|<uri>|<area>|<typ>|<jahr>-<monat>-<tag>/<wochentag>|<hash>}* {Q<name>|<uri> | Q!}*   (Texte hex, leer = "-")
#include <cstdint>
#include <cstdio>
#include <cstring>
#include <cstdlib>
#include <string>
#include <vector>
#include <iostream>
#include <algorithm>
#include <array>
#include <list>
#include "Repository/Parser.cpp"
#include "Repository/FileRepository.cpp"

using namespace std;

static vector<string> split(const string &s, char sep){
  vector<string> v; string cur; for (char c : s) { if (c == sep) { v.push_back(cur); cur.clear(); } else cur.push_back(c); }
  v.push_back(cur); return v;
}
static string Txt(const string &s){
  if (s == "-") return string();
  string r; for (size_t i = 0; i + 1 < s.size(); i += 2) r.push_back((char)strtoul(s.substr(i, 2).c_str(), nullptr, 16));
  return r;
}
static string HxS(const string &s){
  if (s.empty()) return "-";
  string r; char b[3]; for (unsigned char c : s) { snprintf(b, 3, "%02x", c); r += b; }
  return r;
}

class MemReader : public NLineReader {
  vector<string> lines; size_t i = 0; string cur;
public:
  explicit MemReader(const string &data) {
    size_t p = 0;
    while (p < data.size()) {
      size_t q = data.find('\n', p);
      if (q == string::npos) { lines.push_back(data.substr(p)); break; }
      lines.push_back(data.substr(p, q - p)); p = q + 1;
    }
  }
  char *ReadLine() override {
    if (i >= lines.size()) return nullptr;
    cur = lines[i++];
    return cur.data();
  }
};

int main() {
  string line;
  while (getline(cin, line)) {
    if (line.empty()) { printf("\n"); continue; }
    vector<string> t = split(line, ' ');
    if (t[0] == "repo") {
      FileRepository repo;
      MemReader r(Txt(t[1]));
      bool ok = ParseFileRepository(repo, r);
      printf("R%d N%zu", (int)ok, repo.files.size());
      for (const AvailableFile &f : repo) {
        string h; char b[3];
        for (size_t k = 0; k < 32; k++) { snprintf(b, 3, "%02x", (unsigned)f.sha256_hash[k]); h += b; }
        printf(" F%s|%s|%s|%s|%u|%u-%u-%u/%d|%s", HxS(f.name).c_str(), HxS(f.description).c_str(), HxS(f.uri).c_str(),
               HxS(string((const char *)f.area)).c_str(), (unsigned)f.type, (unsigned)f.update_date.year,
               (unsigned)f.update_date.month, (unsigned)f.update_date.day, (int)f.update_date.day_of_week, h.c_str());
      }
      for (size_t k = 2; k < t.size(); k++) {
        string q = Txt(t[k]);
        const AvailableFile *f = repo.FindByName(q.c_str());
        if (f == nullptr) printf(" Q!"); else printf(" Q%s|%s", HxS(f->name).c_str(), HxS(f->uri).c_str());
      }
    } else printf("?");
    printf("\n");
  }
}
