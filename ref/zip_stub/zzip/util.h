/* SPDX-License-Identifier: GPL-2.0-or-later
 * Pruefstuetze (nicht aus OpenSoar): ersetzt NUR die Datenquelle von zzip durch Speicherdateien
 * (siehe vergleich/drv_topo.cpp). Die Rechnung in Topography/shapelib bleibt original. */
#ifndef ZZIP_STUB_UTIL_H
#define ZZIP_STUB_UTIL_H
#include <stddef.h>
#ifdef __cplusplus
extern "C" {
#endif
typedef size_t zzip_size_t;
typedef long long zzip_off_t;
struct zzip_file;
struct zzip_dir { int refcount; };
typedef struct zzip_file ZZIP_FILE;
typedef struct zzip_dir ZZIP_DIR;
struct zzip_file *zzip_open_rb(struct zzip_dir *dir, const char *name);
zzip_size_t zzip_fread(void *buf, zzip_size_t size, zzip_size_t nmemb, struct zzip_file *fp);
zzip_size_t zzip_pread(struct zzip_file *fp, void *buf, zzip_size_t len, zzip_off_t offset);
zzip_off_t zzip_seek(struct zzip_file *fp, zzip_off_t offset, int whence);
int zzip_close(struct zzip_file *fp);
void zzip_dir_free(struct zzip_dir *dir);
#ifdef __cplusplus
}
#endif
#endif
