#pragma once
class UniqueFileDescriptor {
public:
  bool OpenReadOnly(const char *) noexcept { return false; }
  long Read(void *, unsigned long) noexcept { return -1; }
};
