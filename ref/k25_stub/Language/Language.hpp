// k25-Pruefhilfe: keine Uebersetzung (wie Android ohne Katalog)
#pragma once
#define _(x) x
#define N_(x) x
inline const char *gettext(const char *s) noexcept { return s; }
