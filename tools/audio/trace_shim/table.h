/* The function table the generated table.c fills: one entry per FMOD function the client imports. */
#ifndef PZR_TABLE_H
#include <stddef.h>
#define PZR_TABLE_H

enum { PZR_LIB_CORE = 0, PZR_LIB_STUDIO = 1 };

struct pzr_entry {
    const char *symbol;  /* the exported name that is intercepted (C name or C++ mangled name) */
    const char *cname;   /* the public C name: the name used in the trace */
    const char *spec;    /* typed argument list (api.tsv) or NULL: logged raw */
    int lib;             /* which FMOD library holds the real function */
    void *real;          /* the real function once found */
};

extern struct pzr_entry pzr_table[];
extern const int pzr_table_size;

#endif
