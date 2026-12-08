#pragma once
#include "Engine/Task/Unordered/AlternateList.hpp"
extern AlternateList k27_alts;
class TaskManager {
public:
  const AlternateList &GetAlternates() const noexcept { return k27_alts; }
};
