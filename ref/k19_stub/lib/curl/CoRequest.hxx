// Pruefstuetze (nicht aus OpenSoar): CoRequest liefert den vom Treiber vorgegebenen Antworttext oder wirft
#pragma once
#include "co/Task.hxx"
#include "lib/curl/Easy.hxx"
#include <stdexcept>
#include <string>
#include <utility>

namespace Curl {
struct CoResponse { std::string body; };
}

inline std::string k19_body;
inline bool k19_net_fail = false;
inline std::vector<std::string> k19_rec;   // Aufzeichnung: "GET url|user|pass", "DL url|path|user|pass"

namespace Curl {
inline Co::Task<CoResponse>
CoRequest(CurlGlobal &, CurlEasy easy)
{
  k19_rec.push_back("GET " + easy.url + "|" + easy.user + "|" + easy.pass);
  if (k19_net_fail) throw std::runtime_error("net");
  co_return CoResponse{k19_body};
}
}
