#pragma once
#include "lib/curl/Easy.hxx"
class ProgressListener {};
namespace Net { struct ProgressAdapter { ProgressAdapter(CurlEasy &, ProgressListener &) {} }; }
