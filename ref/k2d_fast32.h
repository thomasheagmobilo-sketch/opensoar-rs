// k2d: Android arm64 (LP64, bionic) definiert int_fast32_t als int64_t, Apple arm64 als int32_t.
// Vorab eingebunden (-include), damit die Mac-Referenz wie die App rechnet.
#include <cstdint>
#define int_fast32_t int64_t
