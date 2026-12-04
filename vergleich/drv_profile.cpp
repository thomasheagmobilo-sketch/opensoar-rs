// Referenz-Treiber fuer das Crate profile_core: liest "befehl arg ..." je Zeile, gibt Ergebnis als Hex/Dezimal aus.
// Ruft ausschliesslich die Original-C++-Klassen aus src/Profile, src/io (KeyValueFile*, FileLineReader),
// src/util (UTF8, TruncateString, StringAPI, NumberParser) und src/LocalPath.cpp auf.
// Textargumente sind Hex der Bytes ("-" = leer), Doubles Hex der Bits, Zahlen dezimal.
// Dateien liegen nur im Scratch-Ordner (PROFILE_DRV_DIR, sonst /data/local/tmp/osrs/profile_drv_<pid> falls es
// /data/local/tmp/osrs gibt, sonst /tmp/profile_drv_<pid>) und werden am Ende geloescht.
#include "Profile/Map.hpp"
#include "Profile/File.hpp"
#include "Profile/Current.hpp"
#include "Profile/ProfileMap.hpp"
#include "io/KeyValueFileReader.hpp"
#include "io/KeyValueFileWriter.hpp"
#include "io/FileLineReader.hpp"
#include "io/FileReader.hxx"
#include "io/BufferedReader.hxx"
#include "io/FileOutputStream.hxx"
#include "io/BufferedOutputStream.hxx"
#include "LocalPath.hpp"
#include "system/Path.hpp"
#include "util/UTF8.hpp"
#include "util/TruncateString.hpp"
#include "util/StringAPI.hxx"
#include "util/StringCompare.hxx"
#include "util/NumberParser.hpp"
#include "Geo/GeoPoint.hpp"
#include "Math/Angle.hpp"
#include <cstdint>
#include <cstdio>
#include <cstring>
#include <cstdlib>
#include <cmath>
#include <string>
#include <vector>
#include <unistd.h>
#include <sys/stat.h>
#include <dirent.h>

using namespace std;

static double H(const string &s){ uint64_t u = strtoull(s.c_str(), nullptr, 16); double d; memcpy(&d, &u, 8); return d; }
static void D(double d){ if (std::isnan(d)) { printf("nan"); return; } uint64_t u; memcpy(&u, &d, 8); printf("%016llx", (unsigned long long)u); }
static string Txt(const string &s){
  if (s == "-") return string();
  string r; for (size_t i = 0; i + 1 < s.size(); i += 2) r.push_back((char)strtoul(s.substr(i, 2).c_str(), nullptr, 16));
  return r;
}
static void HX(const string &s){ if (s.empty()) { printf("-"); return; } for (unsigned char c : s) printf("%02x", c); }
// Werte ueber 300 Bytes: Laenge + FNV-1a-64
static void HV(const string &s){
  if (s.size() <= 300) { HX(s); return; }
  uint64_t h = 1469598103934665603ULL; for (unsigned char c : s) { h ^= c; h *= 1099511628211ULL; }
  printf("L%zu:%016llx", s.size(), (unsigned long long)h);
}
static void SP(){ printf(" "); }
static vector<string> split(const string &s, char sep){
  vector<string> v; string cur; for (char c : s) { if (c == sep) { v.push_back(cur); cur.clear(); } else cur.push_back(c); }
  v.push_back(cur); return v;
}

static string scratch;
static string FilePath(const char *n){ return scratch + "/" + n; }
static void WriteBytes(const string &path, const string &b){ FILE *f = fopen(path.c_str(), "wb"); if (b.size()) fwrite(b.data(), 1, b.size(), f); fclose(f); }
static string ReadBytes(const string &path){
  string r; FILE *f = fopen(path.c_str(), "rb"); if (!f) return r; char buf[65536]; size_t n;
  while ((n = fread(buf, 1, sizeof buf, f)) > 0) r.append(buf, n); fclose(f); return r;
}
static void CleanScratch(){
  DIR *d = opendir(scratch.c_str());
  if (d) { while (auto *e = readdir(d)) { if (e->d_name[0] == '.') continue; unlink((scratch + "/" + e->d_name).c_str()); } closedir(d); }
  rmdir(scratch.c_str());
}

static void DumpMap(const ProfileMap &m){
  size_t n = 0; for (auto &i : m) { (void)i; ++n; }
  printf("%zu", n);
  for (auto &i : m) { SP(); HV(i.first); SP(); HV(i.second); }
}

static void PrintPath(const AllocatedPath &p){ if (p == nullptr) printf("N"); else HV(string(p.c_str())); }
static void PrintPathP(Path p){ if (p == nullptr) printf("N"); else HV(string(p.c_str())); }

int main(){
  string dir = getenv("PROFILE_DRV_DIR") ? getenv("PROFILE_DRV_DIR") : "";
  if (dir.empty()) { struct stat st; dir = (stat("/data/local/tmp/osrs", &st) == 0 ? "/data/local/tmp/osrs" : "/tmp") + string("/profile_drv_") + to_string((long)getpid()); }
  scratch = dir; mkdir(scratch.c_str(), 0755);
  SetSingleDataPath(Path("/pd"));
  string cmdline;
  int ch;
  while (true) {
    cmdline.clear();
    while ((ch = getchar()) != EOF && ch != '\n') cmdline.push_back((char)ch);
    if (ch == EOF && cmdline.empty()) break;
    vector<string> f = split(cmdline, ' ');
    if (f.empty() || f[0].empty()) continue;
    const string &c = f[0];
    printf("%s ", c.c_str());
    if (c == "load") {
      string fp = FilePath("a.dat"); WriteBytes(fp, Txt(f[1]));
      ProfileMap m;
      try { Profile::LoadFile(m, Path(fp.c_str())); printf("ok "); DumpMap(m); printf(" %d", (int)m.IsModified()); }
      catch (const exception &) { printf("err"); }
    } else if (c == "loadx") {
      string fp = FilePath("lx.dat"); rmdir(fp.c_str()); unlink(fp.c_str());
      if (f[1] == "1") mkdir(fp.c_str(), 0755);
      ProfileMap m;
      try { Profile::LoadFile(m, Path(fp.c_str())); printf("ok "); DumpMap(m); } catch (const exception &) { printf("err"); }
      rmdir(fp.c_str());
    } else if (c == "getall") {
      // getall F key bufsize pathval
      string fp = FilePath("a.dat"); WriteBytes(fp, Txt(f[1]));
      ProfileMap m; try { Profile::LoadFile(m, Path(fp.c_str())); } catch (const exception &) { printf("err"); printf("\n"); continue; }
      string key = Txt(f[2]); size_t bs = strtoul(f[3].c_str(), nullptr, 10);
      { int v = 0; bool r = m.Get(key, v); printf("i%d:%d ", (int)r, v); }
      { short v = 0; bool r = m.Get(key, v); printf("s%d:%d ", (int)r, (int)v); }
      { bool v = false; bool r = m.Get(key, v); printf("b%d:%d ", (int)r, (int)v); }
      { unsigned v = 0; bool r = m.Get(key, v); printf("u%d:%u ", (int)r, v); }
      { uint16_t v = 0; bool r = m.Get(key, v); printf("w%d:%u ", (int)r, (unsigned)v); }
      { uint8_t v = 0; bool r = m.Get(key, v); printf("y%d:%u ", (int)r, (unsigned)v); }
      { double v = 0; bool r = m.Get(key, v); printf("d%d:", (int)r); D(v); SP(); }
      { vector<char> buf(bs, 'X'); bool r = m.Get(key, std::span<char>(buf.data(), bs)); printf("t%d:", (int)r); HV(string(buf.data(), bs)); SP(); }
      { int v = 0; bool r = m.GetEnum(key, v); printf("e%d:%d ", (int)r, v); }
      { GeoPoint g(Angle::Degrees(7), Angle::Degrees(8)); bool r = m.GetGeoPoint(key, g); printf("g%d:", (int)r); D(g.longitude.Native()); printf(":"); D(g.latitude.Native()); SP(); }
      { printf("p:"); PrintPath(m.GetPath(key)); SP(); }
      { auto b = m.GetPathBase(key); printf("q:"); if (b == nullptr) printf("N"); else HV(string(b.c_str())); SP(); }
      { string pv = f[4] == "N" ? string() : Txt(f[4]); printf("r:%d", (int)m.GetPathIsEqual(key, f[4] == "N" ? Path(nullptr) : Path(pv.c_str()))); }
    } else if (c == "set") {
      // set F tok...: s:key:val i:key:n l:key:n u:key:n b:key:n d:key:bits e:key:n g:key:lat:lon p:key:path r:key m:0|1
      string fp = FilePath("a.dat"); WriteBytes(fp, Txt(f[1]));
      ProfileMap m; if (f[1] != "-") { try { Profile::LoadFile(m, Path(fp.c_str())); } catch (const exception &) { printf("err\n"); continue; } }
      for (size_t k = 2; k < f.size(); ++k) {
        vector<string> t = split(f[k], ':'); char ty = t[0][0]; string key = t.size() > 1 ? Txt(t[1]) : string();
        string a = t.size() > 2 ? t[2] : string();
        switch (ty) {
          case 's': { string v = Txt(a); m.Set(key, v.c_str()); break; }
          case 'i': m.Set(key, (int)strtol(a.c_str(), nullptr, 10)); break;
          case 'l': m.Set(key, (long)strtoll(a.c_str(), nullptr, 10)); break;
          case 'u': m.Set(key, (unsigned)strtoul(a.c_str(), nullptr, 10)); break;
          case 'b': m.Set(key, a != "0"); break;
          case 'd': { double dv = H(a); m.Set(key, dv); if (std::isnan(dv) && std::signbit(dv)) m.Set(key, "-nan"); break; }
          case 'e': m.SetEnum(key, (int)strtol(a.c_str(), nullptr, 10)); break;
          case 'g': { GeoPoint g(Angle::Degrees(H(t[3])), Angle::Degrees(H(a))); m.SetGeoPoint(key, g); break; }
          case 'p': { if (a == "N") m.SetPath(key, Path(nullptr)); else { string v = Txt(a); m.SetPath(key, Path(v.c_str())); } break; }
          case 'r': m.Remove(key); break;
          case 'm': m.SetModified(key != "0" && key != ""); break;
        }
        printf("%d", (int)m.IsModified());
      }
      printf(" ");
      string op = FilePath("b.dat");
      try { Profile::SaveFile(m, Path(op.c_str())); printf("ok %d ", (int)m.IsModified()); HV(ReadBytes(op)); }
      catch (const exception &) { printf("err"); }
    } else if (c == "round") {
      string fp = FilePath("a.dat"), op = FilePath("b.dat"); WriteBytes(fp, Txt(f[1]));
      ProfileMap m; try { Profile::LoadFile(m, Path(fp.c_str())); Profile::SaveFile(m, Path(op.c_str())); } catch (const exception &) { printf("err\n"); continue; }
      HV(ReadBytes(op)); SP();
      ProfileMap m2; try { Profile::LoadFile(m2, Path(op.c_str())); } catch (const exception &) { printf("err2\n"); continue; }
      DumpMap(m2);
    } else if (c == "lines") {
      string fp = FilePath("a.dat"); WriteBytes(fp, Txt(f[1]));
      try {
        FileLineReaderA r{Path(fp.c_str())}; vector<string> v;
        while (char *l = r.ReadLine()) v.push_back(string(l));
        printf("%zu", v.size());
        for (auto &x : v) { SP(); HV(x); }
      } catch (const exception &) { printf("err"); }
    } else if (c == "kvread") {
      string fp = FilePath("a.dat"); WriteBytes(fp, Txt(f[1])); char sc = (char)strtoul(f[2].c_str(), nullptr, 10);
      try {
        FileLineReaderA r{Path(fp.c_str())}; KeyValueFileReader kv(r); KeyValuePair p; vector<pair<string,string>> v;
        while (kv.Read(p, sc)) v.push_back({string(p.key), string(p.value)});
        printf("%zu", v.size());
        for (auto &x : v) { SP(); HV(x.first); SP(); HV(x.second); }
      } catch (const exception &) { printf("err"); }
    } else if (c == "kvw") {
      string op = FilePath("b.dat"); string k = Txt(f[1]), v = Txt(f[2]);
      try { FileOutputStream fo{Path(op.c_str())}; BufferedOutputStream bo(fo); KeyValueFileWriter w(bo); w.Write(k.c_str(), v.c_str()); bo.Flush(); fo.Commit(); HV(ReadBytes(op)); }
      catch (const exception &) { printf("err"); }
    } else if (c == "glob") {
      // glob tok...: s:key:val m:0|1 (map) d:0|1 (device_ports) S:0|1 (Profile::SetModified) g:key x:key
      for (size_t k = 1; k < f.size(); ++k) {
        vector<string> t = split(f[k], ':'); char ty = t[0][0]; string key = t.size() > 1 ? Txt(t[1]) : string();
        switch (ty) {
          case 's': { string v = Txt(t[2]); Profile::Set(key, v.c_str()); break; }
          case 'i': Profile::Set(key, (int)strtol(t[2].c_str(), nullptr, 10)); break;
          case 'b': Profile::Set(key, t[2] != "0"); break;
          case 'd': { double dv = H(t[2]); Profile::Set(key, dv); if (std::isnan(dv) && std::signbit(dv)) Profile::Set(key, "-nan"); break; }
          case 'm': Profile::map.SetModified(t[1] != "0"); break;
          case 'v': Profile::device_ports.SetModified(t[1] != "0"); break;
          case 'S': Profile::SetModified(t[1] != "0"); break;
          case 'l': Profile::Set(key, (long)strtoll(t[2].c_str(), nullptr, 10)); break;
          case 'u': Profile::Set(key, (unsigned)strtoul(t[2].c_str(), nullptr, 10)); break;
          case 'e': Profile::SetEnum(key, (int)strtol(t[2].c_str(), nullptr, 10)); break;
          case 'A': {
            size_t bs = strtoul(t[2].c_str(), nullptr, 10);
            printf("[");
            { int v = 0; bool r = Profile::Get(key, v); printf("i%d:%d ", (int)r, v); }
            { short v = 0; bool r = Profile::Get(key, v); printf("s%d:%d ", (int)r, (int)v); }
            { bool v = false; bool r = Profile::Get(key, v); printf("b%d:%d ", (int)r, (int)v); }
            { unsigned v = 0; bool r = Profile::Get(key, v); printf("u%d:%u ", (int)r, v); }
            { uint16_t v = 0; bool r = Profile::Get(key, v); printf("w%d:%u ", (int)r, (unsigned)v); }
            { uint8_t v = 0; bool r = Profile::Get(key, v); printf("y%d:%u ", (int)r, (unsigned)v); }
            { double v = 0; bool r = Profile::Get(key, v); printf("d%d:", (int)r); D(v); SP(); }
            { vector<char> buf(bs, 'X'); bool r = Profile::Get(key, std::span<char>(buf.data(), bs)); printf("t%d:", (int)r); HV(string(buf.data(), bs)); SP(); }
            { int v = 0; bool r = Profile::GetEnum(key, v); printf("e%d:%d", (int)r, v); }
            printf("]");
            break; }
          case 'x': printf("[x%d]", (int)Profile::Exists(key)); break;
          case 'C': Profile::Clear(); break;
          case 'g': { const char *r = Profile::Get(key, "dflt"); printf("["); HV(string(r)); printf("]"); break; }
        }
        printf("%d%d%d", (int)Profile::IsModified(), (int)Profile::map.IsModified(), (int)Profile::device_ports.IsModified());
      }
    } else if (c == "glob2") {
      for (size_t k = 1; k < f.size(); ++k) {
        vector<string> t = split(f[k], ':'); string ty = t[0]; string key = Txt(t[1]);
        if (ty == "gi") { int v = -77; bool r = Profile::Get(key, v); printf("[i%d,%d]", (int)r, v); }
        else if (ty == "gs") { short v = -77; bool r = Profile::Get(key, v); printf("[s%d,%d]", (int)r, (int)v); }
        else if (ty == "gb") { bool v = false; bool r = Profile::Get(key, v); printf("[b%d,%d]", (int)r, (int)v); }
        else if (ty == "gu") { unsigned v = 77; bool r = Profile::Get(key, v); printf("[u%d,%u]", (int)r, v); }
        else if (ty == "g16") { uint16_t v = 77; bool r = Profile::Get(key, v); printf("[w%d,%u]", (int)r, (unsigned)v); }
        else if (ty == "g8") { uint8_t v = 77; bool r = Profile::Get(key, v); printf("[y%d,%u]", (int)r, (unsigned)v); }
        else if (ty == "gd") { double v = -77.5; bool r = Profile::Get(key, v); printf("[d%d,", (int)r); { uint64_t bits; memcpy(&bits, &v, 8); printf("%016llx", (unsigned long long)bits); } printf("]"); }
        else if (ty == "gk") { unsigned cap = stoul(t[2]); vector<char> buf(cap + 1, 'Z'); bool r = Profile::Get(key, std::span<char>(buf.data(), cap)); printf("[k%d,", (int)r); HV(string(buf.data(), strnlen(buf.data(), cap + 1))); printf("]"); }
        else if (ty == "ge") { int v = -77; bool r = Profile::Get(key, v); printf("[e%d,%d]", (int)r, v); }
        else if (ty == "sl") { Profile::Set(key, (long)strtol(t[2].c_str(), nullptr, 10)); }
        else if (ty == "su") { Profile::Set(key, (unsigned)strtoul(t[2].c_str(), nullptr, 10)); }
        else if (ty == "se") { Profile::SetEnum(key, (int)strtol(t[2].c_str(), nullptr, 10)); }
        else if (ty == "si") { Profile::Set(key, (int)strtol(t[2].c_str(), nullptr, 10)); }
        else if (ty == "sd") { Profile::Set(key, H(t[2])); }
        else if (ty == "ss") { string v = Txt(t[2]); Profile::Set(key, v.c_str()); }
      }
    } else if (c == "lpath") {
      // lpath op arg: setp/sets/expand/contract/local/relative/cache/primary
      string a = f.size() > 2 ? Txt(f[2]) : string();
      if (f[1] == "setp") { if (!a.empty()) SetPrimaryDataPath(Path(a.c_str())); PrintPathP(GetPrimaryDataPath()); SP(); PrintPath(GetCachePath()); }
      else if (f[1] == "sets") { if (!a.empty()) SetSingleDataPath(Path(a.c_str())); PrintPathP(GetPrimaryDataPath()); SP(); PrintPath(GetCachePath()); }
      else if (f[1] == "deinit0") { DeinitialiseDataPath(); PrintPath(GetCachePath()); }  // covb-Fassung (ohne Neusetzen von /pd)
      else if (f[1] == "expand") PrintPath(ExpandLocalPath(Path(a.c_str())));
      else if (f[1] == "contract") PrintPath(ContractLocalPath(Path(a.c_str())));
      else if (f[1] == "local") PrintPath(LocalPath(Path(a.c_str())));
      else if (f[1] == "relative") PrintPathP(RelativePath(Path(a.c_str())));
      else if (f[1] == "deinit") { DeinitialiseDataPath(); SetSingleDataPath(Path("/pd")); PrintPathP(GetPrimaryDataPath()); SP(); PrintPath(GetCachePath()); }
      else if (f[1] == "base") { Path p(a.c_str()); PrintPathP(p.GetBase()); }
      else if (f[1] == "plus") { string b = Txt(f[3]); PrintPath(Path(a.c_str()) + b.c_str()); }
    } else if (c == "brd") {
      // brd F: BufferedReader direkt (Zeilennummer nach jeder Zeile)
      string fp = FilePath("a.dat"); WriteBytes(fp, Txt(f[1]));
      try {
        FileReader fr{Path(fp.c_str())}; BufferedReader br(fr);
        unsigned n = 0;
        while (char *l = br.ReadLine()) { printf("%u:", br.GetLineNumber()); HV(string(l)); SP(); ++n; }
        printf("end %u %u", n, br.GetLineNumber());
      } catch (const exception &) { printf("err"); }
    } else if (c == "lempty") {
      string fp = FilePath("a.dat"); WriteBytes(fp, Txt(f[1]));
      ProfileMap m; try { Profile::LoadFile(m, Path(fp.c_str())); printf("%d", (int)m.empty()); } catch (const exception &) { printf("err"); }
    } else if (c == "savex") {
      // savex mode key val: mode 1 = Verzeichnis b.dat.tmp, 2 = Verzeichnis b.dat, 3 = beide
      int mode = atoi(f[1].c_str()); string op = FilePath("b.dat"), tp = op + ".tmp";
      rmdir(tp.c_str()); rmdir(op.c_str()); unlink(op.c_str()); unlink(tp.c_str());
      if (mode & 1) mkdir(tp.c_str(), 0755);
      if (mode & 2) mkdir(op.c_str(), 0755);
      ProfileMap m; m.Set(Txt(f[2]), Txt(f[3]).c_str());
      try { Profile::SaveFile(m, Path(op.c_str())); printf("ok %d ", (int)m.IsModified()); HV(ReadBytes(op)); }
      catch (const exception &) { printf("err %d ", (int)m.IsModified()); HV(ReadBytes(op)); }
      rmdir(tp.c_str()); rmdir(op.c_str()); unlink(op.c_str()); unlink(tp.c_str());
    } else if (c == "u8truncv") {
      string s = Txt(f[1]); size_t mc = strtoull(f[2].c_str(), nullptr, 10);
      printf("%zu", TruncateStringUTF8(std::string_view(s), mc));
    } else if (c == "u8valid") {
      string s = Txt(f[1]); printf("%d %d", (int)ValidateUTF8(s.c_str()), (int)ValidateUTF8(std::string_view(s)));
    } else if (c == "u8seq") {
      string s = Txt(f[1]); printf("%zu %zu", SequenceLengthUTF8(s.empty() ? (char)0 : s[0]), SequenceLengthUTF8(s.c_str()));
    } else if (c == "u8len") {
      string s = Txt(f[1]); printf("%zu", LengthUTF8(s.c_str()));
    } else if (c == "u8crop") {
      string s = Txt(f[1]); vector<char> b(s.begin(), s.end()); b.push_back(0); char *e = CropIncompleteUTF8(b.data());
      printf("%zu ", (size_t)(e - b.data())); HV(string(b.data(), b.size() - 1));
    } else if (c == "u8trunc") {
      string s = Txt(f[1]); size_t mc = strtoull(f[2].c_str(), nullptr, 10), mb = strtoull(f[3].c_str(), nullptr, 10);
      printf("%zu %zu", TruncateStringUTF8(std::string_view(s), mc), TruncateStringUTF8(s.c_str(), mc, mb));
    } else if (c == "u8copy") {
      string s = Txt(f[1]); size_t bs = strtoul(f[2].c_str(), nullptr, 10), tr = strtoull(f[3].c_str(), nullptr, 10);
      vector<char> b(bs, 'X'); char *e = CopyTruncateStringUTF8(std::span<char>(b.data(), bs), s.c_str(), tr);
      printf("%zu ", (size_t)(e - b.data())); HV(string(b.data(), bs));
    } else if (c == "u8next") {
      string s = Txt(f[1]); auto r = NextUTF8(s.c_str());
      if (r.second == nullptr) printf("N"); else printf("%u %zu", r.first, (size_t)(r.second - s.c_str()));
    } else if (c == "l1u8") {
      string s = Txt(f[1]); size_t bs = strtoul(f[2].c_str(), nullptr, 10);
      { vector<char> b(bs, 'X'); const char *r = Latin1ToUTF8(s.c_str(), std::span<char>(b.data(), bs));
        if (r == nullptr) printf("N "); else if (r == s.c_str()) printf("S "); else { printf("B%zu:", strlen(r)); HV(string(r)); printf(" "); } }
      { vector<char> b(bs, 'X'); auto r = Latin1ToUTF8(std::string_view(s), std::span<char>(b.data(), bs));
        if (r.data() == nullptr) printf("N"); else if (r.data() == s.data()) printf("S"); else { printf("B%zu:", r.size()); HV(string(r)); } }
    } else if (c == "l1c") {
      unsigned char x = (unsigned char)strtoul(f[1].c_str(), nullptr, 10); char b[8] = {0}; char *e = Latin1ToUTF8(x, b); HV(string(b, e - b));
    } else if (c == "uni") {
      unsigned x = (unsigned)strtoull(f[1].c_str(), nullptr, 10); char b[8] = {0}; char *e = UnicodeToUTF8(x, b); HV(string(b, e - b));
    } else if (c == "ctrunc") {
      string s = Txt(f[1]); size_t bs = strtoul(f[2].c_str(), nullptr, 10);
      vector<char> b(bs, 'X'); char *e = CopyTruncateString(b.data(), bs, s.c_str());
      printf("%zu ", (size_t)(e - b.data())); HV(string(b.data(), bs));
    } else if (c == "ctruncn") {
      string s = Txt(f[1]); size_t bs = strtoul(f[2].c_str(), nullptr, 10), tr = strtoull(f[3].c_str(), nullptr, 10);
      vector<char> b(bs, 'X'); char *e = CopyTruncateString(b.data(), bs, s.c_str(), tr);
      printf("%zu ", (size_t)(e - b.data())); HV(string(b.data(), bs));
    } else if (c == "num") {
      // num kind base hex: d i u L(int64) U(uint64)
      string s = Txt(f[3]); int base = atoi(f[2].c_str()); char *e = nullptr; char k = f[1][0];
      if (k == 'd') { double v = ParseDouble(s.c_str(), &e); D(v); }
      else if (k == 'i') printf("%d", ParseInt(s.c_str(), &e, base));
      else if (k == 'u') printf("%u", ParseUnsigned(s.c_str(), &e, base));
      else if (k == 'L') printf("%lld", (long long)ParseInt64(s.c_str(), &e, base));
      else printf("%llu", (unsigned long long)ParseUint64(s.c_str(), &e, base));
      printf(" %zu", (size_t)(e - s.c_str()));
    } else if (c == "sapi") {
      // sapi op a b n
      string a = Txt(f[2]), b = f.size() > 3 ? Txt(f[3]) : string(); size_t n = f.size() > 4 ? strtoul(f[4].c_str(), nullptr, 10) : 0;
      auto sg = [](int v){ return v < 0 ? -1 : v > 0 ? 1 : 0; };
      auto off = [&](const char *r){ if (r == nullptr) printf("N"); else printf("%zu", (size_t)(r - a.c_str())); };
      const string &o = f[1];
      if (o == "len") printf("%zu", StringLength(a.c_str()));
      else if (o == "empty") printf("%d", (int)StringIsEmpty(a.c_str()));
      else if (o == "find") off(StringFind(a.c_str(), b.c_str()));
      else if (o == "findc") off(StringFind(a.c_str(), b.empty() ? (char)0 : b[0]));
      else if (o == "findcn") off(StringFind(a.c_str(), b.empty() ? (char)0 : b[0], std::min(n, a.size() + 1)));
      else if (o == "findl") off(StringFindLast(a.c_str(), b.empty() ? (char)0 : b[0]));
      else if (o == "findln") off(StringFindLast(a.c_str(), b.empty() ? (char)0 : b[0], std::min(n, a.size() + 1)));
      else if (o == "findany") off(StringFindAny(a.c_str(), b.c_str()));
      else if (o == "cmp") printf("%d", sg(StringCompare(a.c_str(), b.c_str())));
      else if (o == "cmpn") printf("%d", sg(StringCompare(a.c_str(), b.c_str(), n)));
      else if (o == "eq") printf("%d", (int)StringIsEqual(a.c_str(), b.c_str()));
      else if (o == "eqn") printf("%d", (int)StringIsEqual(a.c_str(), b.c_str(), n));
      else if (o == "eqi") printf("%d", (int)StringIsEqualIgnoreCase(a.c_str(), b.c_str()));
      else if (o == "eqin") printf("%d", (int)StringIsEqualIgnoreCase(a.c_str(), b.c_str(), n));
      else if (o == "eqiv") printf("%d", (int)StringIsEqualIgnoreCase(std::string_view(a), std::string_view(b)));
      else if (o == "collate") printf("%d", sg(StringCollate(a.c_str(), b.c_str())));
      else if (o == "starts") printf("%d", (int)StringStartsWith(a.c_str(), std::string_view(b)));
      else if (o == "after") off(StringAfterPrefix(a.c_str(), std::string_view(b)));
      else if (o == "startsi") printf("%d", (int)StringStartsWithIgnoreCase(a.c_str(), std::string_view(b)));
      else if (o == "dup") { char *d = DuplicateString(a.c_str()); HV(string(d)); free(d); }
      else if (o == "cpy") { vector<char> d(a.size() + 8, 'X'); UnsafeCopyString(d.data(), a.c_str()); HV(string(d.data(), d.size())); }
      else if (o == "cpyp") { vector<char> d(a.size() + 8, 'X'); char *e = UnsafeCopyStringP(d.data(), a.c_str()); printf("%zu ", (size_t)(e - d.data())); HV(string(d.data(), d.size())); }
    } else printf("UNBEKANNT");
    printf("\n");
  }
  CleanScratch();
  return 0;
}
