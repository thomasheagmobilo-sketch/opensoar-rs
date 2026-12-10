#pragma once
#include "lib/curl/Easy.hxx"
class ProgressListener {};
namespace Net {
class ProgressAdapter {
public:
  ProgressAdapter(CurlEasy &, ProgressListener &) {}
};
}
