// Stub fuer k7: SocketEvent ohne Ereignisschleife. WriteNoWait fuehrt Buch ueber die
// gesendeten Datagramme (k7_sent), damit der Treiber die Bytes vergleichen kann.
#pragma once
#include "net/SocketAddress.hxx"
#include "net/AllocatedSocketAddress.hxx"
#include "net/UniqueSocketDescriptor.hxx"
#include "util/BindMethod.hxx"
#include <cstddef>
#include <span>
#include <vector>
#include <cstdint>
inline std::vector<std::vector<unsigned char>> k7_sent;
inline std::vector<int> k7_sent_ids;   // k7_glue: Nummer des sendenden Clients (Reihenfolge der Anlage)
inline int k7_next_id = 0;
class EventLoop {};
class SocketDescriptor {
public:
  int id = 0;
  int Get() const noexcept { return 3; }
  void SetNonBlocking() noexcept {}
  ssize_t WriteNoWait(std::span<const std::byte> b, SocketAddress) noexcept {
    k7_sent_ids.push_back(id);
    k7_sent.emplace_back((const unsigned char *)b.data(), (const unsigned char *)b.data() + b.size());
    return b.size();
  }
  ssize_t WriteNoWait(std::span<const std::byte> b) noexcept { return WriteNoWait(b, SocketAddress()); }
  ssize_t ReadNoWait(std::span<std::byte>, SocketAddress &) noexcept { return 0; }
};
class SocketEvent {
  EventLoop *loop;
  bool open = false;
  int id = 0;
public:
  SocketEvent(EventLoop &l, BoundMethod<void(unsigned) noexcept>) noexcept : loop(&l), id(k7_next_id++) {}
  SocketEvent(EventLoop &l, BoundMethod<void(unsigned) noexcept>, int) noexcept : loop(&l), open(true) {}
  EventLoop &GetEventLoop() const noexcept { return *loop; }
  bool IsDefined() const noexcept { return open; }
  void Open(int) noexcept { open = true; }
  void Close() noexcept { open = false; }
  void ScheduleRead() noexcept {}
  SocketDescriptor GetSocket() noexcept { SocketDescriptor d; d.id = id; return d; }
};
