// Pruefstuetze (nicht aus OpenSoar): CoDownloadToFile zeichnet URL, Pfad und Zugangsdaten auf
#pragma once
#include "lib/curl/CoRequest.hxx"
#include "net/http/Progress.hpp"
#include "system/Path.hpp"
#include <string>
#include <string_view>

namespace Net {
enum DownloadType { FILE, JSON, BUFFER };
struct CurlData {
  std::string name, username, password;
  DownloadType type = FILE;
};

inline bool k19_dl_fail = false;

inline Co::Task<Curl::CoResponse>
CoDownloadToFile(CurlGlobal &, const std::string_view url, const Path path, const CurlData *data, ProgressListener &)
{
  k19_rec.push_back("DL " + std::string(url) + "|" + std::string(path.c_str()) + "|" + data->username + "|" + data->password);
  if (k19_dl_fail) throw std::runtime_error("dl");
  co_return Curl::CoResponse{};
}
}
