// karte3: Ersatz fuer ResourceId.hpp. Eine Ressource ist hier nur ihre Nummer aus MakeResource.hpp
// (plattformunabhaengig; das Original haelt auf Android einen Namen, sonst einen Zeiger auf eingebettete Daten).
#pragma once
class ResourceId {
  unsigned id = 0;
public:
  ResourceId() = default;
  constexpr explicit ResourceId(unsigned _id) noexcept : id(_id) {}
  static constexpr ResourceId Null() noexcept { return ResourceId(0u); }
  constexpr bool IsDefined() const noexcept { return id != 0; }
  constexpr unsigned GetId() const noexcept { return id; }
};
