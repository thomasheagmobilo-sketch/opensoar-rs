#pragma once
#include "net/AllocatedSocketAddress.hxx"
#include <forward_list>
#include <exception>
namespace Cares {
class Channel {};
class SimpleHandler {
public:
  virtual void OnResolverSuccess(std::forward_list<AllocatedSocketAddress> addresses) noexcept = 0;
  virtual void OnResolverError(std::exception_ptr error) noexcept = 0;
};
class SimpleResolver {
public:
  SimpleResolver(SimpleHandler &, unsigned) {}
  void Start(Channel &, const char *) {}
};
}
