// Stub fuer k7: Netz-Adressen ohne Betriebssystem
#pragma once
#include <sys/socket.h>
#include <cstddef>
#include <cstring>
class SocketAddress {
public:
  bool defined = true;
  SocketAddress() = default;
  bool IsDefined() const noexcept { return defined; }
  int GetFamily() const noexcept { return AF_INET; }
};
