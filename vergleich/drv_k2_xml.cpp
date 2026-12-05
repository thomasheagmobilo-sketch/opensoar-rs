// Referenz-Treiber fuer das Crate dateileser, Modul k2_xml: liest "befehl arg ..." je Zeile, gibt Ergebnis als Hex/Dezimal aus.
// Ruft ausschliesslich die Original-Klassen aus src/XML (Parser, Node, Writer, DataNode, DataNodeXML) auf.
// Textargumente sind Hex der Bytes ("-" = leer), Doubles Hex der Bits, Zahlen dezimal.
#include <list>
#include <forward_list>
#include <string>
#include <string_view>
#include <memory>
#include <functional>
#include <chrono>
#include "XML/Node.hpp"
#include "XML/Parser.hpp"
#include "XML/DataNode.hpp"
#include "XML/DataNodeXML.hpp"
#include "io/BufferedOutputStream.hxx"
#include "io/OutputStream.hxx"
#include "Math/Angle.hpp"
#include "time/RoughTime.hpp"
#include "system/Path.hpp"
#include <cstdint>
#include <cstdio>
#include <cstring>
#include <cstdlib>
#include <iostream>
#include <vector>
#include <unistd.h>

using namespace std;

static const char *TmpDir() { const char *t = getenv("OSRS_TMP"); return (t && *t) ? t : "/tmp"; }
static double H(const string &s){ uint64_t u = strtoull(s.c_str(), nullptr, 16); double d; memcpy(&d, &u, 8); return d; }
static void D(double d){ uint64_t u; memcpy(&u, &d, 8); printf("%016llx", (unsigned long long)u); }
static string Txt(const string &s){
  if (s == "-") return string();
  string r; for (size_t i = 0; i + 1 < s.size(); i += 2) r.push_back((char)strtoul(s.substr(i, 2).c_str(), nullptr, 16));
  return r;
}
static void HX(const string &s){ if (s.empty()) { printf("-"); return; } for (unsigned char c : s) printf("%02x", c); }
static vector<string> split(const string &s, char sep){
  vector<string> v; string cur; for (char c : s) { if (c == sep) { v.push_back(cur); cur.clear(); } else cur.push_back(c); }
  v.push_back(cur); return v;
}

class StrStream final : public OutputStream {
public:
  string data;
  void Write(std::span<const std::byte> src) override { data.append((const char *)src.data(), src.size()); }
};

static void Dump(const XMLNode &n) {
  printf("("); HX(n.name); printf(" %d ", (int)n.is_declaration); HX(n.text); printf(" [");
  for (const auto &a : n.attributes) { HX(a.name); printf("="); HX(a.value); printf(","); }
  printf("]");
  for (const auto &c : n.children) Dump(c);
  printf(")");
}

static string Ser(const XMLNode &n, bool format) {
  StrStream ss; { BufferedOutputStream bos(ss); n.Serialise(bos, format); bos.Flush(); } return ss.data;
}

static void Result(const function<XMLNode()> &f, bool rt) {
  try {
    XMLNode n = f();
    printf("OK "); Dump(n);
    string s0 = Ser(n, false), s1 = Ser(n, true);
    printf(" S0="); HX(s0); printf(" S1="); HX(s1);
    if (rt) {
      printf(" R0=");
      try { XMLNode r = XML::ParseString(s0); Dump(r); printf(" "); HX(Ser(r, false)); }
      catch (const exception &e) { printf("ERR "); HX(e.what()); }
      printf(" R1=");
      try { XMLNode r = XML::ParseString(s1); Dump(r); printf(" "); HX(Ser(r, true)); }
      catch (const exception &e) { printf("ERR "); HX(e.what()); }
    }
  } catch (const exception &e) { printf("ERR "); HX(e.what()); }
}

int main() {
  string line;
  while (getline(cin, line)) {
    if (line.empty()) { printf("\n"); continue; }
    vector<string> t = split(line, ' ');
    const string &c = t[0];
    if (c == "parse") {
      string s = Txt(t[1]);
      Result([&]{ return XML::ParseString(std::string_view(s)); }, true);
    } else if (c == "file") {
      string s = Txt(t[1]); char path[256]; snprintf(path, sizeof path, "%s/drv_k2_xml_cpp_%d.xml", TmpDir(), (int)getpid());
      { FILE *fp = fopen(path, "wb"); fwrite(s.data(), 1, s.size(), fp); fclose(fp); }
      Result([&]{ return XML::ParseFile(Path(path)); }, false);
      unlink(path);
    } else if (c == "dnw") {
      XMLNode root = XMLNode::CreateRoot(Txt(t[1]).c_str());
      vector<unique_ptr<WritableDataNode>> st; st.emplace_back(new WritableDataNodeXML(root));
      for (size_t i = 2; i < t.size();) {
        const string &op = t[i];
        if (op == "c") { st.push_back(st.back()->AppendChild(Txt(t[i+1]).c_str())); i += 2; }
        else if (op == "u") { if (st.size() > 1) st.pop_back(); i += 1; }
        else if (op == "a") { st.back()->SetAttribute(Txt(t[i+1]).c_str(), Txt(t[i+2]).c_str()); i += 3; }
        else if (op == "d") { st.back()->SetAttribute(Txt(t[i+1]).c_str(), H(t[i+2])); i += 3; }
        else if (op == "g") { st.back()->SetAttribute(Txt(t[i+1]).c_str(), Angle::Degrees(H(t[i+2]))); i += 3; }
        else if (op == "i") { st.back()->SetAttribute(Txt(t[i+1]).c_str(), (int)atoll(t[i+2].c_str())); i += 3; }
        else if (op == "n") { st.back()->SetAttribute(Txt(t[i+1]).c_str(), (unsigned)atoll(t[i+2].c_str())); i += 3; }
        else if (op == "b") { st.back()->SetAttribute(Txt(t[i+1]).c_str(), t[i+2] != "0"); i += 3; }
        else if (op == "r") { int h = atoi(t[i+2].c_str()), m = atoi(t[i+3].c_str()); st.back()->SetAttribute(Txt(t[i+1]).c_str(), h < 0 ? RoughTime::Invalid() : RoughTime(h, m)); i += 4; }
        else if (op == "t") { st.back()->SetAttribute(Txt(t[i+1]).c_str(), std::chrono::duration<unsigned>{(unsigned)atoll(t[i+2].c_str())}); i += 3; }
        else if (op == "f") { st.back()->SetAttribute(Txt(t[i+1]).c_str(), FloatDuration{H(t[i+2])}); i += 3; }
        else break;
      }
      st.clear();
      printf("OK "); Dump(root); printf(" S0="); HX(Ser(root, false)); printf(" S1="); HX(Ser(root, true));
    } else if (c == "dnr") {
      string s = Txt(t[1]);
      try {
        XMLNode root = XML::ParseString(std::string_view(s));
        ConstDataNodeXML rx(root); const ConstDataNode &r = rx;
        printf("OK "); HX(r.GetName());
        for (size_t i = 2; i < t.size(); ++i) {
          string a = Txt(t[i]); const char *an = a.c_str();
          printf(" |"); const char *v = r.GetAttribute(an); if (v) HX(v); else printf("null");
          double dv = 7.5; bool bd = r.GetAttribute(an, dv); printf(" %d:", bd); D(dv);
          Angle av = Angle::Degrees(1.25); bool ba = r.GetAttribute(an, av); printf(" %d:", ba); D(av.Native());
          FloatDuration fd{2.5}; bool bf = r.GetAttribute(an, fd); printf(" %d:", bf); D(fd.count());
          std::chrono::duration<unsigned> du{9}; bool bu = r.GetAttribute(an, du); printf(" %d:%u", bu, du.count());
          int iv = -7; bool bi = r.GetAttribute(an, iv); printf(" %d:%d", bi, iv);
          unsigned uv = 77; bool bun = r.GetAttribute(an, uv); printf(" %d:%u", bun, uv);
          bool bv = true; bool bb = r.GetAttribute(an, bv); printf(" %d:%d", bb, (int)bv);
          RoughTime rt = r.GetAttributeRoughTime(an); printf(" rt%d:%u", (int)rt.IsValid(), rt.IsValid() ? rt.GetMinuteOfDay() : 0u);
          RoughTimeSpan sp = r.GetAttributeRoughTimeSpan(an, "b"); printf(" sp%d%d", (int)sp.GetStart().IsValid(), (int)sp.GetEnd().IsValid());
          auto ch = r.GetChildNamed(an); printf(" ch"); if (ch) { HX(ch->GetName()); }
          auto lc = r.ListChildrenNamed(an); printf(" n%zu", lc.size());
        }
        auto all = r.ListChildren(); printf(" L"); for (auto &x : all) { HX(x->GetName()); printf(","); }
      } catch (const exception &e) { printf("ERR "); HX(e.what()); }
    } else {
      printf("UNBEKANNT");
    }
    printf("\n");
  }
  return 0;
}
