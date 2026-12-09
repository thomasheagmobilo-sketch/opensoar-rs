// Ersatz fuer lib/curl/Easy.hxx (k7-Pruefaufbau): kein libcurl, URL wird nur erfasst.
// Escape() = Verhalten von curl_easy_escape (ALPHA/DIGIT/-._~ bleiben, sonst %XX gross).
#pragma once
#include <cstdio>
#include <string>
#include <cstring>
inline std::string k7_url;
struct CurlString {
  std::string s;
  const char *c_str() const noexcept { return s.c_str(); }
};
class EventLoop;
class CurlGlobal {
public:
  EventLoop &GetEventLoop() const noexcept;
};
class CurlEasy {
public:
  CurlEasy() = default;
  explicit CurlEasy(const char *url) { SetURL(url); }
  void SetURL(const char *u) { k7_url = u; }
  void SetFailOnError(bool = true) {}
  CurlString Escape(const char *p, int = 0) const noexcept {
    CurlString r;
    for (; *p; ++p) {
      unsigned char c = *p;
      if ((c >= 'A' && c <= 'Z') || (c >= 'a' && c <= 'z') || (c >= '0' && c <= '9') ||
          c == '-' || c == '.' || c == '_' || c == '~')
        r.s += (char)c;
      else {
        char b[4];
        snprintf(b, sizeof b, "%%%02X", c);
        r.s += b;
      }
    }
    return r;
  }
};
