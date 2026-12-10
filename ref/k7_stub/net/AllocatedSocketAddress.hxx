#pragma once
#include "net/SocketAddress.hxx"
class AllocatedSocketAddress : public SocketAddress {
public:
  AllocatedSocketAddress() = default;
  AllocatedSocketAddress &operator=(SocketAddress s) { SocketAddress::operator=(s); return *this; }
};
