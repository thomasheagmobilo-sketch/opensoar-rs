#pragma once
#include "lib/curl/Easy.hxx"
#include "co/Task.hxx"
#include <string>
namespace Curl {
struct CoResponse { std::string body; };
// im Treiber definiert: liefert die vorgegebene Antwort zur URL oder wirft (wie SetFailOnError)
Co::Task<CoResponse> CoRequest(CurlGlobal &curl, CurlEasy &&easy);
}
