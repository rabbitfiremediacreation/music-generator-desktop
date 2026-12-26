#include "audio_thread_guard.h"

#include <atomic>
#include <cstdlib>
#include <os/lock.h>
#include <pthread.h>

// dyld replaces the functions of the system only for the libraries of a program, which is why this
// is one.

namespace {

// Not thread_local: its first use allocates, which would end up here again.
std::atomic<pthread_t> watched{nullptr};
int count = 0;

void note() {
    if (watched == pthread_self())
        ++count;
}

void* guardedMalloc(size_t size) { return note(), malloc(size); }
void* guardedCalloc(size_t number, size_t size) { return note(), calloc(number, size); }
void* guardedRealloc(void* memory, size_t size) { return note(), realloc(memory, size); }
void guardedFree(void* memory) { note(), free(memory); }
int guardedMutexLock(pthread_mutex_t* mutex) { return note(), pthread_mutex_lock(mutex); }
void guardedUnfairLock(os_unfair_lock_t lock) { note(), os_unfair_lock_lock(lock); }

struct Replacement {
    const void* replacement;
    const void* original;
};

#define REPLACE(original, replacement) \
    {reinterpret_cast<const void*>(replacement), reinterpret_cast<const void*>(original)}

__attribute__((used, section("__DATA,__interpose"))) const Replacement replacements[]{
    REPLACE(malloc, guardedMalloc),
    REPLACE(calloc, guardedCalloc),
    REPLACE(realloc, guardedRealloc),
    REPLACE(free, guardedFree),
    REPLACE(pthread_mutex_lock, guardedMutexLock),
    REPLACE(os_unfair_lock_lock, guardedUnfairLock),
};

} // namespace

#define EXPORT __attribute__((visibility("default")))

EXPORT AudioThreadGuard::AudioThreadGuard() {
    count = 0;
    watched = pthread_self();
}

EXPORT AudioThreadGuard::~AudioThreadGuard() { watched = nullptr; }

EXPORT int AudioThreadGuard::violations() const { return count; }
