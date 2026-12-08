// Ersatz fuer lib/curl/CoRequest.hxx: Antwort sofort aus k7_body, ohne Netz.
#pragma once
#include "lib/curl/Easy.hxx"
#include <coroutine>
#include <deque>
#include <vector>
inline std::string k7_body;
inline std::deque<std::string> k7_bodies;   // k7_glue: Antworten in Anfragereihenfolge (leer: k7_body)
inline std::vector<std::string> k7_urllog;  // k7_glue: jede Anfrage-URL
namespace Curl {
struct CoResponse { unsigned status = 200; std::string body; };
class CoRequest {
public:
  CoRequest(CurlGlobal &, CurlEasy) {}
  auto operator co_await() noexcept {
    struct A {
      bool await_ready() const noexcept { return true; }
      void await_suspend(std::coroutine_handle<>) const noexcept {}
      CoResponse await_resume() const { CoResponse r; k7_urllog.push_back(k7_url); if (!k7_bodies.empty()) { r.body = k7_bodies.front(); k7_bodies.pop_front(); } else r.body = k7_body; return r; }
    };
    return A{};
  }
};
}
