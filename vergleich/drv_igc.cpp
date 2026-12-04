// Referenz-Treiber fuer das Crate igc: liest "befehl arg ..." je Zeile, gibt Ergebnis als Hex/Dezimal aus.
// Ruft ausschliesslich die Original-C++-Klassen aus src/IGC und src/Logger/{GRecord,LoggerEPE}.cpp auf.
// Textargumente sind Hex der Bytes ("-" = leer), Doubles Hex der Bits, Zahlen dezimal.
#include "IGC/IGCParser.hpp"
#include "IGC/IGCHeader.hpp"
#include "IGC/IGCFix.hpp"
#include "IGC/IGCExtensions.hpp"
#include "IGC/IGCDeclaration.hpp"
#include "IGC/IGCWriter.hpp"
#include "IGC/IGCString.hpp"
#include "IGC/Generator.hpp"
#include "Logger/GRecord.hpp"
#include "util/MD5.hpp"
#include "NMEA/Info.hpp"
#include "Math/Angle.hpp"
#include "Geo/GeoPoint.hpp"
#include "time/BrokenDateTime.hpp"
#include "system/Path.hpp"
#include "Version.hpp"
#include <cstdint>
#include <cstdio>
#include <cstring>
#include <cstdlib>
// Temp-Ordner fuer Dateibefehle: OSRS_TMP (Android hat kein /tmp), sonst /tmp
static const char *TmpDir() { const char *t = getenv("OSRS_TMP"); return (t && *t) ? t : "/tmp"; }
#include <iostream>
#include <fstream>
#include <sstream>
#include <string>
#include <vector>
#include <unistd.h>
#include <signal.h>

using namespace std;

static double H(const string &s){ uint64_t u = strtoull(s.c_str(), nullptr, 16); double d; memcpy(&d, &u, 8); return d; }
static void D(double d){ uint64_t u; memcpy(&u, &d, 8); printf("%016llx", (unsigned long long)u); }
static string Txt(const string &s){
  if (s == "-") return string();
  string r; for (size_t i = 0; i + 1 < s.size(); i += 2) r.push_back((char)strtoul(s.substr(i, 2).c_str(), nullptr, 16));
  return r;
}
static void HX(const string &s){ if (s.empty()) { printf("-"); return; } for (unsigned char c : s) printf("%02x", c); }
static void HXN(const char *p, size_t n){ HX(string(p, n)); }
static void SP(){ printf(" "); }
static void LL(long long v){ printf("%lld", v); }
static void BDout(const BrokenDate &d){ LL(d.year); SP(); LL(d.month); SP(); LL(d.day); }
static void BTout(const BrokenTime &x){ LL(x.hour); SP(); LL(x.minute); SP(); LL(x.second); }
static void GPout(const GeoPoint &g){ D(g.latitude.Native()); SP(); D(g.longitude.Native()); }
static const string &cs(const string &s){ return s; }  // Textargument als C-String: c_str() schneidet bei NUL ab

static void FixOut(const IGCFix &f){
  BTout(f.time); SP(); GPout(f.location); SP(); LL(f.gps_valid); SP(); LL(f.gps_altitude); SP(); LL(f.pressure_altitude);
  SP(); LL(f.enl); SP(); LL(f.rpm); SP(); LL(f.hdm); SP(); LL(f.hdt); SP(); LL(f.trm); SP(); LL(f.trt);
  SP(); LL(f.gsp); SP(); LL(f.ias); SP(); LL(f.tas); SP(); LL(f.siu);
}

static vector<string> split(const string &s, char sep){
  vector<string> v; string cur; for (char c : s) { if (c == sep) { v.push_back(cur); cur.clear(); } else cur.push_back(c); }
  v.push_back(cur); return v;
}

static void SetV(Validity &v, const string &on){ if (on != "0") v.Update(TimeStamp{FloatDuration{1}}); else v.Clear(); }

static NMEAInfo MakeNmea(const vector<string> &f, size_t o){
  NMEAInfo b;
  b.gps.fix_quality = (FixQuality)stoi(f[o++]);
  b.gps.satellites_used = stoi(f[o++]);
  SetV(b.gps.satellites_used_available, f[o++]);
  b.gps.hdop = H(f[o++]);
  SetV(b.location_available, f[o++]);
  double lat = H(f[o++]), lon = H(f[o++]);
  b.location = GeoPoint(Angle::Degrees(lon), Angle::Degrees(lat));
  SetV(b.track_available, f[o++]); b.track = Angle::Degrees(H(f[o++]));
  SetV(b.ground_speed_available, f[o++]); b.ground_speed = H(f[o++]);
  SetV(b.airspeed_available, f[o++]); b.true_airspeed = H(f[o++]); b.indicated_airspeed = H(f[o++]);
  SetV(b.gps_altitude_available, f[o++]); b.gps_altitude = H(f[o++]);
  SetV(b.baro_altitude_available, f[o++]); b.baro_altitude = H(f[o++]);
  SetV(b.pressure_altitude_available, f[o++]); b.pressure_altitude = H(f[o++]);
  SetV(b.time_available, f[o++]);
  unsigned y = stoul(f[o++]), mo = stoul(f[o++]), d = stoul(f[o++]), h = stoul(f[o++]), mi = stoul(f[o++]), s = stoul(f[o++]);
  b.date_time_utc = BrokenDateTime(y, mo, d, h, mi, s);
  SetV(b.engine_noise_level_available, f[o++]); b.engine_noise_level = stoul(f[o++]);
  vector<string> ids = split(f[o++], ',');
  for (unsigned i = 0; i < GPSState::MAXSATELLITES; ++i) b.gps.satellite_ids[i] = i < ids.size() ? stoi(ids[i]) : 0;
  return b;
}

static IGCFix MakeFix(const vector<string> &f, size_t o){
  IGCFix x; memset(&x, 0, sizeof x); x.Clear();
  x.time = BrokenTime(stoul(f[o]), stoul(f[o+1]), stoul(f[o+2]));
  double lat = H(f[o+3]), lon = H(f[o+4]);
  x.location = GeoPoint(Angle::Degrees(lon), Angle::Degrees(lat));
  x.gps_valid = f[o+5] != "0";
  x.pressure_altitude = stoi(f[o+6]); x.gps_altitude = stoi(f[o+7]);
  return x;
}

static string ReadFile(const string &p){ ifstream in(p, ios::binary); stringstream ss; ss << in.rdbuf(); return ss.str(); }

static void PadOp(IGCWriter &w, unsigned n){
  // fuellt den Ausgabepuffer um genau n Byte (Notizzeilen: n_text + 5 Byte)
  if (n < 5) return;
  while (n > 260) { w.LoggerNote(string(240, 'A').c_str()); n -= 245; }
  w.LoggerNote(string(n - 5, 'A').c_str());
}

static void ApplyOp(IGCWriter &w, const string &tok, bool &signed_){
  vector<string> f = split(tok, ':');
          const string &op = f[0];
          if (op == "hdr") {
            BrokenDateTime dt(stoul(f[1]), stoul(f[2]), stoul(f[3]), stoul(f[4]), stoul(f[5]), stoul(f[6]));
            string p = Txt(f[7]), cp = Txt(f[8]), m = Txt(f[9]), r = Txt(f[10]), co = Txt(f[11]), lg = Txt(f[12]), dr = Txt(f[13]);
            w.WriteHeader(dt, p.c_str(), cp.c_str(), m.c_str(), r.c_str(), co.c_str(), lg.c_str(), dr.c_str(), f[14] != "0");
          } else if (op == "sdecl") {
            BrokenDateTime dt(stoul(f[1]), stoul(f[2]), stoul(f[3]), stoul(f[4]), stoul(f[5]), stoul(f[6]));
            w.StartDeclaration(dt, stoi(f[7]));
          } else if (op == "adecl") {
            GeoPoint g(Angle::Degrees(H(f[2])), Angle::Degrees(H(f[1]))); string n = Txt(f[3]);
            w.AddDeclaration(g, n.c_str());
          } else if (op == "edecl") { w.EndDeclaration();
          } else if (op == "note") { string s = Txt(f[1]); w.LoggerNote(s.c_str());
          } else if (op == "ptfix") {
            IGCFix x = MakeFix(f, 1); w.LogPoint(x, stoi(f[9]), stoi(f[10]));
          } else if (op == "evfix") {
            IGCFix x = MakeFix(f, 1); string ev = Txt(f[11]); w.LogEvent(x, stoi(f[9]), stoi(f[10]), ev.c_str());
          } else if (op == "pt") {
            NMEAInfo b = MakeNmea(f, 1); w.LogPoint(b);
          } else if (op == "ev") {
            NMEAInfo b = MakeNmea(f, 1); string ev = Txt(f[f.size() - 1]); w.LogEvent(b, ev.c_str());
          } else if (op == "empf") {
            w.LogEmptyFRecord(BrokenTime(stoul(f[1]), stoul(f[2]), stoul(f[3])));
          } else if (op == "fr") {
            int ids[GPSState::MAXSATELLITES]; vector<string> v = split(f[4], ',');
            for (unsigned i = 0; i < GPSState::MAXSATELLITES; ++i) ids[i] = i < v.size() ? stoi(v[i]) : 0;
            w.LogFRecord(BrokenTime(stoul(f[1]), stoul(f[2]), stoul(f[3])), ids);
          } else if (op == "sign") { w.Sign(); signed_ = true;
          } else if (op == "pad") { PadOp(w, stoul(f[1]));
          }
}

static string BrokenPath(int &wfd){
  // Pipe mit geschlossenem Leseende: jeder Schreibversuch scheitert mit EPIPE
  int p[2]; if (pipe(p) != 0) abort();
  close(p[0]); wfd = p[1]; signal(SIGPIPE, SIG_IGN);
  return string("/dev/fd/") + to_string(p[1]);
}

static string GFileOps(const string &path, bool do_append){
  string r;
  auto cls = [](const exception &e){ string m = e.what(); return m == "G record too large" ? string("gross") : m == "Invalid G record" ? string("ungueltig") : string("io"); };
  try { GRecord g; g.Initialize(); g.LoadFileToBuffer(Path(path.c_str())); g.FinalizeBuffer(); char dg[GRecord::DIGEST_LENGTH + 1]; g.GetDigest(dg); dg[GRecord::DIGEST_LENGTH] = 0; r += string("L:") + dg + " "; }
  catch (const exception &) { r += "L:err "; }
  try { char out[GRecord::DIGEST_LENGTH + 1]; GRecord::ReadGRecordFromFile(Path(path.c_str()), out, sizeof out); r += "R:"; { string o(out), hxs; if (o.empty()) hxs = "-"; char b[3]; for (unsigned char ch : o) { snprintf(b, 3, "%02x", ch); hxs += b; } r += "ok:" + hxs + " "; } }
  catch (const exception &e) { r += "R:" + cls(e) + " "; }
  try { GRecord g; g.Initialize(); g.VerifyGRecordInFile(Path(path.c_str())); r += "V:ok "; }
  catch (const exception &e) { r += "V:" + cls(e) + " "; }
  if (do_append) {
    try { GRecord g; g.Initialize(); g.AppendGRecordToFile(Path(path.c_str())); r += "A:ok "; }
    catch (const exception &) { r += "A:err "; }
    try { GRecord g; g.Initialize(); g.VerifyGRecordInFile(Path(path.c_str())); r += "V2:ok "; }
    catch (const exception &e) { r += "V2:" + cls(e) + " "; }
  }
  return r;
}

int main(){
  string line;
  while (getline(cin, line)) {
    istringstream is(line); vector<string> t; string a;
    while (is >> a) t.push_back(a);
    if (t.empty()) continue;
    const string &c = t[0];
    printf("%s ", c.c_str());

    if (c == "header") {
      IGCHeader h; memset(&h, 0, sizeof h);
      string s = Txt(t[1]);
      bool r = IGCParseHeader(s.c_str(), h);
      printf("%d ", r); HXN(h.manufacturer, 4); SP(); HXN(h.id, 4); SP(); printf("%u", h.flight);
    } else if (c == "date") {
      BrokenDate d = BrokenDate::Invalid(); string s = Txt(t[1]);
      bool r = IGCParseDateRecord(s.c_str(), d);
      printf("%d ", r); BDout(d);
    } else if (c == "ext") {
      IGCExtensions e; e.clear();
      if (t[1] != "0") { IGCExtension x; x.start = 9; x.finish = 10; memcpy(x.code, "ABC\0", 4); e.append(x); }
      string s = Txt(t[2]);
      bool r = IGCParseExtensions(s.c_str(), e);
      printf("%d %u %d", r, (unsigned)e.size(), (int)e.empty());
      for (const auto &x : e) { printf(" %u %u ", x.start, x.finish); HXN(x.code, 4); }
    } else if (c == "loc") {
      GeoPoint g(Angle::Degrees(2), Angle::Degrees(1)); string s = Txt(t[1]);
      bool r = IGCParseLocation(s.c_str(), g);
      printf("%d ", r); GPout(g);
    } else if (c == "time") {
      BrokenTime x(1, 2, 3); string s = Txt(t[1]);
      bool r = IGCParseTime(s.c_str(), x);
      printf("%d ", r); BTout(x);
    } else if (c == "fix") {
      // fix <I-Zeile> <B-Zeile>: erst Erweiterungen lesen, dann den Fix
      IGCExtensions e; e.clear();
      string si = Txt(t[1]), sb = Txt(t[2]);
      bool ri = IGCParseExtensions(si.c_str(), e);
      IGCFix f; memset(&f, 0, sizeof f); f.Clear();
      vector<char> pb(sb.size() + 64, 0); memcpy(pb.data(), sb.data(), sb.size()); bool r = IGCParseFix(pb.data(), e, f);
      printf("%d %d %u ", ri, r, (unsigned)e.size()); FixOut(f);
    } else if (c == "dechdr") {
      IGCDeclarationHeader h; h.datetime = BrokenDateTime::Invalid(); h.flight_date = BrokenDate::Invalid();
      memset(h.task_id, 'x', 4); h.num_turnpoints = t.size() > 2 ? stoul(t[2]) : 7777; h.task_name.clear();
      string s = Txt(t[1]);
      bool r = IGCParseDeclarationHeader(s.c_str(), h);
      printf("%d ", r); BDout(h.datetime); SP(); BTout(h.datetime); SP(); BDout(h.flight_date); SP();
      HXN(h.task_id, 4); SP(); printf("%u ", h.num_turnpoints); HX(string(h.task_name.c_str()));
    } else if (c == "dectp") {
      IGCDeclarationTurnpoint tp; tp.location = GeoPoint(Angle::Degrees(2), Angle::Degrees(1)); tp.name.clear();
      string s = Txt(t[1]);
      bool r = IGCParseDeclarationTurnpoint(s.c_str(), tp);
      printf("%d ", r); GPout(tp.location); SP(); HX(string(tp.name.c_str()));
    } else if (c == "gts") {
      BrokenDateTime dt(stoul(t[1]), stoul(t[2]), stoul(t[3]), stoul(t[4]), stoul(t[5]), stoul(t[6]));
      char buf[64]; FormatIGCTaskTimestamp(buf, dt, stoul(t[7])); HX(string(buf));
    } else if (c == "gloc") {
      GeoPoint g(Angle::Degrees(H(t[2])), Angle::Degrees(H(t[1])));
      char buf[64]; FormatIGCLocation(buf, g); HX(string(buf));
    } else if (c == "gtp") {
      GeoPoint g(Angle::Degrees(H(t[2])), Angle::Degrees(H(t[1]))); string n = Txt(t[3]);
      char buf[64]; FormatIGCTaskTurnPoint(std::span<char>(buf, 64), g, n.c_str()); HX(string(buf));
    } else if (c == "igcstr") {
      string s = Txt(t[1]); unsigned cap = stoul(t[2]);
      vector<char> buf(cap + 1, 0);
      char *e = CopyIGCString(buf.data(), buf.data() + cap, s.c_str());
      HXN(buf.data(), e - buf.data());
    } else if (c == "grec") {
      GRecord g; g.Initialize();
      vector<string> ls = split(t[1], ',');
      for (auto &x : ls) { string s = Txt(x); printf("%d", g.AppendRecordToBuffer(string_view(s))); }
      g.FinalizeBuffer(); char dg[GRecord::DIGEST_LENGTH + 1]; g.GetDigest(dg); dg[GRecord::DIGEST_LENGTH] = 0;
      SP(); printf("%s", dg);
    } else if (c == "writer") {
      char path[256]; snprintf(path, sizeof path, "%s/drv_igc_cpp_%d.igc", TmpDir(), (int)getpid());
      bool signed_ = false;
      {
        IGCWriter w{Path(path)};
        for (size_t k = 1; k < t.size(); ++k) ApplyOp(w, t[k], signed_);
        w.Flush();
      }
      if (!signed_) {
        try { GRecord g; g.Initialize(); g.LoadFileToBuffer(Path(path)); g.FinalizeBuffer(); g.AppendGRecordToFile(Path(path)); }
        catch (const exception &e) { printf("append-fehler:%s ", e.what()); }
      }
      string verdict = "ok";
      try { GRecord g; g.Initialize(); g.VerifyGRecordInFile(Path(path)); } catch (const exception &e) { verdict = string("fehler:") + e.what(); }
      printf("%s ", verdict.c_str());
      HX(ReadFile(path));
      unlink(path);
    } else if (c == "wbroken") {
      int wfd; string path = BrokenPath(wfd); string res; bool signed_ = false;
      {
        IGCWriter w{Path(path.c_str())};
        for (size_t k = 1; k < t.size(); ++k) {
          try { ApplyOp(w, t[k], signed_); res += '0'; } catch (const exception &) { res += '1'; }
        }
        try { w.Flush(); res += '0'; } catch (const exception &) { res += '1'; }
      }
      close(wfd); printf("%s", res.c_str());
    } else if (c == "wopen") {
      try { IGCWriter w{Path("/nonexistent_covd_dir/x.igc")}; printf("0"); } catch (const exception &) { printf("1"); }
    } else if (c == "md5") {
      // md5 <Text-Hex> <Blockgroesse>: Standard-Schluessel, Append(span) in Bloecken
      string s = Txt(t[1]); size_t bl = stoul(t[2]);
      MD5 m; m.Initialise();
      for (size_t i = 0; i < s.size(); i += bl) m.Append(std::span<const std::byte>(reinterpret_cast<const std::byte*>(s.data()) + i, std::min(bl, s.size() - i)));
      m.Finalize(); char dg[MD5::DIGEST_LENGTH + 1]; m.GetDigest(dg); dg[MD5::DIGEST_LENGTH] = 0; printf("%s", dg);
    } else if (c == "gfile") {
      // gfile <Inhalt-Hex> <anhaengen 0/1>: Datei schreiben, dann Laden/Lesen/Pruefen (/Anhaengen)
      char path[256]; snprintf(path, sizeof path, "%s/drv_igc_cpp_g_%d.dat", TmpDir(), (int)getpid());
      { string s = Txt(t[1]); ofstream o(path, ios::binary); o.write(s.data(), s.size()); }
      printf("%s", GFileOps(path, t[2] != "0").c_str());
      unlink(path);
    } else if (c == "gbig") {
      // gbig <n> <lf 0/1> <vorher 0/1>: lange Zeile (Grenze des BufferedReader) mit/ohne LF, danach G-Zeile
      char path[256]; snprintf(path, sizeof path, "%s/drv_igc_cpp_b_%d.dat", TmpDir(), (int)getpid());
      { ofstream o(path, ios::binary);
        if (t[3] != "0") o << "LXCSabc\nGBBBBBBBBBBBBBBBB\n";
        o << string(stoul(t[1]), 'A'); if (t[2] != "0") o << "\nGCCCCCCCCCCCCCCCC\n"; }
      printf("%s", GFileOps(path, false).c_str());
      unlink(path);
    } else if (c == "gmiss") {
      printf("%s", GFileOps("/nonexistent_covd_dir/x.igc", true).c_str());
    } else if (c == "gdir") {
      printf("%s", GFileOps(TmpDir(), true).c_str());
    } else if (c == "gpipe") {
      int wfd; string path = BrokenPath(wfd);
      try { GRecord g; g.Initialize(); g.AppendGRecordToFile(Path(path.c_str())); printf("A:ok"); } catch (const exception &) { printf("A:err"); }
      close(wfd);
    } else if (c == "gfilev") {
      string content = Txt(t[1]); char path[256]; snprintf(path, sizeof path, "%s/drv_igc_cpp_g%d.igc", TmpDir(), (int)getpid());
      { FILE *fp = fopen(path, "wb"); fwrite(content.data(), 1, content.size(), fp); fclose(fp); }
      string v1 = "ok"; try { GRecord g; g.Initialize(); g.VerifyGRecordInFile(Path(path)); } catch (const exception &e) { v1 = string("fehler:") + e.what(); }
      printf("%s ", v1.c_str());
      try { GRecord g; g.Initialize(); g.LoadFileToBuffer(Path(path)); g.FinalizeBuffer(); g.AppendGRecordToFile(Path(path)); } catch (const exception &e) { printf("append-fehler:%s ", e.what()); }
      string v2 = "ok"; try { GRecord g; g.Initialize(); g.VerifyGRecordInFile(Path(path)); } catch (const exception &e) { v2 = string("fehler:") + e.what(); }
      printf("%s ", v2.c_str());
      HX(ReadFile(path)); unlink(path);
    } else if (c == "version") {
      HX(string(OpenSoar_VersionStringOld));
    } else {
      printf("UNBEKANNT");
    }
    printf("\n");
  }
  return 0;
}
