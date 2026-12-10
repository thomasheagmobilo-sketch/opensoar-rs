#pragma once
#include "net/SocketAddress.hxx"
class StaticSocketAddress : public SocketAddress {
public:
  sockaddr_storage storage{};
  operator sockaddr *() noexcept { return reinterpret_cast<sockaddr *>(&storage); }
  void SetSize(size_t) noexcept {}
  bool operator==(const SocketAddress &) const noexcept { return true; }
};
