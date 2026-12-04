// Pruefhilfe: assert() abgeschaltet, OHNE NDEBUG zu setzen (NDEBUG aendert das Speicherlayout von Waypoint/GlideResult/Filter).
#ifndef W4B2_NOASSERT_H
#define W4B2_NOASSERT_H
#undef assert
#define assert(x) ((void)0)
#endif
