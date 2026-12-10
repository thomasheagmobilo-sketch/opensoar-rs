#pragma once
#include <string>
class CurlGlobal;
class CurlEasy {
public:
  std::string url;
  explicit CurlEasy(const char *u) : url(u) {}
  void SetFailOnError() {}
};
