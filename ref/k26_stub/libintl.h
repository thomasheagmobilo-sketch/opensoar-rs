// Ersatz fuer <libintl.h>: das NDK hat keinen, der Linux-Zweig von Language/Language.hpp verlangt ihn.
// Ohne Uebersetzungen liefert gettext den Text unveraendert.
#pragma once
static inline char *gettext(const char *s) { return const_cast<char *>(s); }
