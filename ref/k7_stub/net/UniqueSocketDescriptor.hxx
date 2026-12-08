#pragma once
#include "net/SocketAddress.hxx"
class UniqueSocketDescriptor {
public:
  bool Create(int, int, int) noexcept { return true; }
  bool Bind(SocketAddress) noexcept { return true; }
  int Release() noexcept { return 3; }
  int Get() const noexcept { return 3; }
  int GetSocket() const noexcept { return 3; }
};
