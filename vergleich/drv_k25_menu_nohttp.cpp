// Referenz-Treiber (Welle k25, Modul k25_menu_nohttp): wie drv_k25_menu.cpp, aber ohne HAVE_HTTP (Zweig CheckNet).
#include "net/http/Features.hpp"
#undef HAVE_HTTP
#include "drv_k25_menu.cpp"
