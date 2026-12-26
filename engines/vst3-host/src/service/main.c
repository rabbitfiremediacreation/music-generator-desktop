#include <errno.h>
#include <fcntl.h>
#include <mach-o/dyld.h>
#include <signal.h>
#include <spawn.h>
#include <stdbool.h>
#include <stdlib.h>
#include <string.h>
#include <sys/wait.h>
#include <unistd.h>
#include <xpc/xpc.h>

// The only task of this service is to start vst3-host outside the sandbox of the app, which could
// not do that itself. It never loads a plug-in, so it survives all of them. One connection stands
// for one process: the app ends the process by dropping the connection.
//
// Request: { files: [stdin, stdout, further descriptors from 3 on] }
// Reply, once the process has ended: { status: as returned by waitpid, -1 if it did not start }

extern char **environ;

enum { most_files = 8, first_free_descriptor = 64 };

/// Path of vst3-host, which lies next to this program.
static char *host_path(void) {
    uint32_t size = 0;
    _NSGetExecutablePath(NULL, &size);
    const char *name = "vst3-host";
    char *path = calloc(1, size + strlen(name));
    if (path && _NSGetExecutablePath(path, &size) == 0)
        strcpy(strrchr(path, '/') + 1, name);
    return path;
}

/// The descriptor a file gets in the new process. Its standard error output stays ours.
static int descriptor_of(size_t index) {
    return index < 2 ? (int)index : (int)index + 1;
}

/// Start the process with the files of the request. Returns 0 on failure.
static pid_t start_host(xpc_object_t files) {
    if (!files || xpc_get_type(files) != XPC_TYPE_ARRAY || xpc_array_get_count(files) > most_files)
        return 0;
    const size_t count = xpc_array_get_count(files);
    int opened[most_files];
    posix_spawn_file_actions_t actions;
    posix_spawn_file_actions_init(&actions);
    for (size_t index = 0; index < count; ++index) {
        const int received = xpc_array_dup_fd(files, index);
        // Out of the way of the target numbers, or one file could replace another.
        opened[index] = fcntl(received, F_DUPFD_CLOEXEC, first_free_descriptor);
        close(received);
        posix_spawn_file_actions_adddup2(&actions, opened[index], descriptor_of(index));
    }
    posix_spawnattr_t attributes;
    posix_spawnattr_init(&attributes);
    posix_spawnattr_setflags(&attributes, POSIX_SPAWN_CLOEXEC_DEFAULT);
    posix_spawn_file_actions_addinherit_np(&actions, STDERR_FILENO);
    pid_t child = 0;
    char *path = host_path();
    char *arguments[] = {path, NULL};
    if (!path || posix_spawn(&child, path, &actions, &attributes, arguments, environ) != 0)
        child = 0;
    free(path);
    posix_spawnattr_destroy(&attributes);
    posix_spawn_file_actions_destroy(&actions);
    for (size_t index = 0; index < count; ++index)
        close(opened[index]);
    return child;
}

static void reply(xpc_connection_t connection, xpc_object_t request, int status) {
    xpc_object_t answer = xpc_dictionary_create_reply(request);
    if (!answer)
        return;
    xpc_dictionary_set_int64(answer, "status", status);
    xpc_connection_send_message(connection, answer);
    xpc_release(answer);
}

/// Serve one connection: start one process, answer when it ends, and end it if the app leaves.
static void accept_connection(xpc_connection_t connection) {
    // All handlers of a connection share a serial queue, so they never see a reused process id.
    dispatch_queue_t queue = dispatch_queue_create(NULL, DISPATCH_QUEUE_SERIAL);
    __block pid_t child = 0;
    __block bool used = false;
    xpc_connection_set_target_queue(connection, queue);
    xpc_connection_set_event_handler(connection, ^(xpc_object_t request) {
        if (xpc_get_type(request) == XPC_TYPE_ERROR) {
            if (child > 0)
                kill(child, SIGKILL);
            return;
        }
        if (used || xpc_get_type(request) != XPC_TYPE_DICTIONARY)
            return;
        used = true;
        child = start_host(xpc_dictionary_get_value(request, "files"));
        if (child <= 0) {
            reply(connection, request, -1);
            return;
        }
        // Until the answer, the open request keeps this service alive.
        dispatch_source_t end = dispatch_source_create(DISPATCH_SOURCE_TYPE_PROC, (uintptr_t)child,
                                                       DISPATCH_PROC_EXIT, queue);
        xpc_retain(connection);
        xpc_retain(request);
        dispatch_source_set_event_handler(end, ^{
            int status = -1;
            while (waitpid(child, &status, 0) < 0 && errno == EINTR) {
            }
            child = 0;
            reply(connection, request, status);
            xpc_release(request);
            xpc_release(connection);
            dispatch_source_cancel(end);
            dispatch_release(end);
        });
        dispatch_resume(end);
    });
    dispatch_release(queue);
    xpc_connection_resume(connection);
}

int main(void) { xpc_main(accept_connection); }
