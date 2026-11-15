/* The allocator's own counts of a client, read from outside: an LD_PRELOAD library for the memory probe (tools/perf/mem_probe.py, `--malloc-watch`).
 *
 * A thread in the process named by PZR_MEMPROBE_MATCH (default "pz-client") writes, ten times a second, one line to the file PZR_MEMPROBE_MALLOC:
 *   elapsed_ms,arena_kb,mmapped_kb,in_use_kb,free_kb,releasable_kb
 * from the C library's allocator (all arenas): `in_use` is what the program holds, `free` what the allocator keeps but the program gave back,
 * `mmapped` the blocks served by separate maps, `releasable` what trimming the top of the heap would return. In use plus free plus mmapped is what
 * the allocator has taken from the system; compared with the resident set it shows whether a peak is live data, free memory the allocator did not
 * return, or memory that does not come from the allocator (the Lua VM's own maps, the GPU driver, loaded libraries).
 * Not part of the engine: the engine is built and run without it. Nothing is written without the variable. Build: gcc -shared -fPIC -O2 -o X.so mallocwatch.c -lpthread */
#define _GNU_SOURCE
#include <malloc.h>
#include <pthread.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
#include <time.h>
#include <unistd.h>

#define PERIOD_NS 100000000L

static double now_ms(void) {
	struct timespec t;
	clock_gettime(CLOCK_MONOTONIC, &t);
	return t.tv_sec * 1000.0 + t.tv_nsec / 1e6;
}

static int is_the_watched_process(void) {
	char comm[64] = {0};
	FILE *f = fopen("/proc/self/comm", "r");
	if (!f) return 0;
	if (!fgets(comm, sizeof comm, f)) { fclose(f); return 0; }
	fclose(f);
	comm[strcspn(comm, "\n")] = 0;
	const char *want = getenv("PZR_MEMPROBE_MATCH");
	return strncmp(comm, want ? want : "pz-client", 15) == 0;
}

static void *watch(void *path) {
	FILE *out = fopen((const char *)path, "w");
	if (!out) return NULL;
	double start = now_ms();
	for (;;) {
		struct mallinfo2 m = mallinfo2();
		fprintf(out, "%.0f,%zu,%zu,%zu,%zu,%zu\n", now_ms() - start, m.arena / 1024, m.hblkhd / 1024, m.uordblks / 1024, m.fordblks / 1024, m.keepcost / 1024);
		fflush(out);
		struct timespec wait = {0, PERIOD_NS};
		nanosleep(&wait, NULL);
	}
	return NULL;
}

__attribute__((constructor)) static void start_watch(void) {
	const char *path = getenv("PZR_MEMPROBE_MALLOC");
	if (!path || !*path || !is_the_watched_process()) return;
	static char kept[4096];
	strncpy(kept, path, sizeof kept - 1);
	pthread_t thread;
	if (pthread_create(&thread, NULL, watch, kept) == 0) pthread_detach(thread);
}
