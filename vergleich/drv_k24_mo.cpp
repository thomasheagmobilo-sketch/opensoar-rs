// Referenz-Treiber (Welle k24, Modul k24_mo): Language/MOFile.cpp und Language/Table.cpp der Originale.
// Zeilen:  mo <Hex der .mo-Datei | -> {<Hex der Suchtexte | ->}*      -> E<Fehler> N<Zahl> {P<i>:<o_off>,<o_len>,<t_off>,<t_len>}* {Q<off>:<len> | Q!}*
//          big <n> <flip 0|1>     (n Eintraege mit leerem Text, Tabellen unmittelbar hinter dem Kopf; fuer die n-Grenze 0x100000)
//          table                  (Sprachtabelle; Linux-Fassung USE_LIBINTL mit Locale)
// Die Suchtexte werden als C-String uebergeben (erstes NUL beendet), Hex "-" = leer.
#include <cstdint>
#include <cstdio>
#include <cstring>
#include <cstdlib>
#include <cstddef>
#include <span>
#include <string>
#include <vector>
#include <iostream>
#define USE_LIBINTL
#include "Language/Table.cpp"
#include "Language/MOFile.cpp"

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

static void Run(const vector<byte> &raw, const vector<string> &queries){
  MOFile m(std::span<const std::byte>(raw.data(), raw.size()));
  printf("E%d N%u", (int)m.error(), m.count);
  const char *base = (const char *)raw.data();
  if (m.count > 0 && m.count <= 64)
    for (unsigned i = 0; i < m.count; i++)
      printf(" P%u:%ld,%zu,%ld,%zu", i, (long)(m.strings[i].original - base), strlen(m.strings[i].original),
             (long)(m.strings[i].translation - base), strlen(m.strings[i].translation));
  for (const string &q : queries) {
    string t = Txt(q);
    const char *r = m.lookup(t.c_str());
    if (r == NULL) printf(" Q!"); else printf(" Q%ld:%zu", (long)(r - base), strlen(r));
  }
}

static void Put32(vector<byte> &v, size_t at, uint32_t x, bool flip){
  if (flip) x = (x >> 24) | ((x >> 8) & 0xff00) | ((x << 8) & 0xff0000) | (x << 24);
  memcpy(&v[at], &x, 4);
}

int main() {
  string line;
  while (getline(cin, line)) {
    if (line.empty()) { printf("\n"); continue; }
    vector<string> t = split(line, ' ');
    if (t[0] == "mo") {
      string f = Txt(t[1]);
      vector<byte> raw(f.size());
      memcpy(raw.data(), f.data(), f.size());
      Run(raw, vector<string>(t.begin() + 2, t.end()));
    } else if (t[0] == "big") {
      unsigned n = strtoul(t[1].c_str(), nullptr, 10); bool flip = t[2] == "1";
      size_t size = 28 + 16 * (size_t)n + 1;
      vector<byte> raw(size, byte{0});
      Put32(raw, 0, 0x950412de, false);
      if (flip) Put32(raw, 0, 0xde120495, false);
      Put32(raw, 8, n, flip); Put32(raw, 12, 28, flip); Put32(raw, 16, 28 + 8 * (uint32_t)n, flip);
      for (unsigned i = 0; i < 2 * n; i++) { Put32(raw, 28 + 8 * (size_t)i, 0, flip); Put32(raw, 32 + 8 * (size_t)i, (uint32_t)(size - 1), flip); }
      Run(raw, {"-", "61"});
    } else if (t[0] == "table") {
      unsigned n = 0; while (language_table[n].resource != nullptr) n++;
      printf("T%u", n);
      for (unsigned i = 0; i < n; i++) printf(" %s;%s;%s", language_table[i].locale, language_table[i].resource, language_table[i].name);
    } else printf("?");
    printf("\n");
  }
}
