/* A logging stand-in for libopenal.so, for the video sound observation (tests/oracle/audio/video_audio_probe.py).
 *
 * The video library of the client loads libopenal.so at run time and looks up the 25 functions below by name. This library has the same names, writes one
 * line per call (milliseconds since the library was loaded, the name, the first integer arguments, the result) to the file named by PZR_OAL_LOG, and calls the
 * real OpenAL (PZR_OAL_REAL, default /usr/lib/libopenal.so.1) with the same arguments. Arguments are passed on as six integer registers, which is
 * right for these functions (integers and pointers only). It plays nothing by itself; the output device is whatever the real library is told to use.
 * Build: cc -shared -fPIC -O1 -o libopenal.so openal_trace.c -ldl */
#define _GNU_SOURCE
#include <dlfcn.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
#include <time.h>

typedef long (*generic_fn)(long, long, long, long, long, long);
static void *real_lib;
static FILE *log_file;
static struct timespec start_time;

static long elapsed_ms(void) {
    struct timespec now;
    clock_gettime(CLOCK_MONOTONIC, &now);
    return (now.tv_sec - start_time.tv_sec) * 1000 + (now.tv_nsec - start_time.tv_nsec) / 1000000;
}

__attribute__((constructor)) static void start(void) {
    clock_gettime(CLOCK_MONOTONIC, &start_time);
    const char *path = getenv("PZR_OAL_LOG");
    log_file = path ? fopen(path, "a") : NULL;
    const char *real = getenv("PZR_OAL_REAL");
    real_lib = dlopen(real ? real : "/usr/lib/libopenal.so.1", RTLD_NOW | RTLD_LOCAL);
}

static long forward(const char *name, long a, long b, long c, long d, long e, long f) {
    generic_fn fn = real_lib ? (generic_fn)dlsym(real_lib, name) : NULL;
    long result = fn ? fn(a, b, c, d, e, f) : 0;
    if (log_file) {
        fprintf(log_file, "%ld %s %ld %ld %ld %ld %ld -> %ld\n", elapsed_ms(), name, a, b, c, d, e, result);
        fflush(log_file);
    }
    return result;
}

/* alBufferData(buffer, format, data, size, frequency): the line also carries the largest absolute 16-bit sample of the data, so a silent stream shows as 0 */
long alBufferData(long a, long b, long c, long d, long e, long f_) {
    long peak = 0;
    const short *samples = (const short *)c;
    for (long i = 0; samples && i < d / 2; i++) {
        long v = samples[i] < 0 ? -(long)samples[i] : samples[i];
        if (v > peak) peak = v;
    }
    long result = forward("alBufferData", a, b, c, d, e, f_);
    if (log_file) { fprintf(log_file, "%ld alBufferData.peak16 %ld\n", elapsed_ms(), peak); fflush(log_file); }
    return result;
}
long alcCloseDevice(long a, long b, long c, long d, long e, long f_) { return forward("alcCloseDevice", a, b, c, d, e, f_); }
long alcCreateContext(long a, long b, long c, long d, long e, long f_) { return forward("alcCreateContext", a, b, c, d, e, f_); }
long alcDestroyContext(long a, long b, long c, long d, long e, long f_) { return forward("alcDestroyContext", a, b, c, d, e, f_); }
long alcGetContextsDevice(long a, long b, long c, long d, long e, long f_) { return forward("alcGetContextsDevice", a, b, c, d, e, f_); }
long alcGetCurrentContext(long a, long b, long c, long d, long e, long f_) { return forward("alcGetCurrentContext", a, b, c, d, e, f_); }
long alcGetError(long a, long b, long c, long d, long e, long f_) { return forward("alcGetError", a, b, c, d, e, f_); }
long alcGetThreadContext(long a, long b, long c, long d, long e, long f_) { return forward("alcGetThreadContext", a, b, c, d, e, f_); }
long alcMakeContextCurrent(long a, long b, long c, long d, long e, long f_) { return forward("alcMakeContextCurrent", a, b, c, d, e, f_); }
long alcOpenDevice(long a, long b, long c, long d, long e, long f_) { return forward("alcOpenDevice", a, b, c, d, e, f_); }
long alcSetThreadContext(long a, long b, long c, long d, long e, long f_) { return forward("alcSetThreadContext", a, b, c, d, e, f_); }
long alDeleteBuffers(long a, long b, long c, long d, long e, long f_) { return forward("alDeleteBuffers", a, b, c, d, e, f_); }
long alDeleteSources(long a, long b, long c, long d, long e, long f_) { return forward("alDeleteSources", a, b, c, d, e, f_); }
long alGenBuffers(long a, long b, long c, long d, long e, long f_) { return forward("alGenBuffers", a, b, c, d, e, f_); }
long alGenSources(long a, long b, long c, long d, long e, long f_) { return forward("alGenSources", a, b, c, d, e, f_); }
long alGetEnumValue(long a, long b, long c, long d, long e, long f_) { return forward("alGetEnumValue", a, b, c, d, e, f_); }
long alGetError(long a, long b, long c, long d, long e, long f_) { return forward("alGetError", a, b, c, d, e, f_); }
long alGetProcAddress(long a, long b, long c, long d, long e, long f_) { return forward("alGetProcAddress", a, b, c, d, e, f_); }
long alGetSourcei(long a, long b, long c, long d, long e, long f_) { return forward("alGetSourcei", a, b, c, d, e, f_); }
long alSourcei(long a, long b, long c, long d, long e, long f_) { return forward("alSourcei", a, b, c, d, e, f_); }
long alSourcePause(long a, long b, long c, long d, long e, long f_) { return forward("alSourcePause", a, b, c, d, e, f_); }
long alSourcePlay(long a, long b, long c, long d, long e, long f_) { return forward("alSourcePlay", a, b, c, d, e, f_); }
long alSourceQueueBuffers(long a, long b, long c, long d, long e, long f_) { return forward("alSourceQueueBuffers", a, b, c, d, e, f_); }
long alSourceStop(long a, long b, long c, long d, long e, long f_) { return forward("alSourceStop", a, b, c, d, e, f_); }
long alSourceUnqueueBuffers(long a, long b, long c, long d, long e, long f_) { return forward("alSourceUnqueueBuffers", a, b, c, d, e, f_); }
