// Pruefstuetze (nicht aus OpenSoar): Curl-Anfrage als Aufzeichnung
#pragma once
#include <string>
#include <vector>

class CurlGlobal {};

enum { CURLOPT_USERNAME = 1, CURLOPT_PASSWORD = 2 };

class CurlEasy {
public:
  std::string url, user, pass;
  explicit CurlEasy(const char *_url) : url(_url) {}
  void SetFailOnError() {}
  void SetOption(int opt, const char *v) {
    if (opt == CURLOPT_USERNAME) user = v;
    else if (opt == CURLOPT_PASSWORD) pass = v;
  }
};
