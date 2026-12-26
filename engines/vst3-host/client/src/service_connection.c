#include <stdbool.h>
#include <stdlib.h>
#include <xpc/xpc.h>

// The app's end of the XPC service in src/service/main.c.

struct service_connection {
    xpc_connection_t connection;
    dispatch_semaphore_t ended;
    int64_t status;
};

/// Start the host process with these files as its descriptors 0, 1, 3, 4 and so on.
struct service_connection *vst3_service_start(const char *name, const int *files, size_t count) {
    struct service_connection *self = calloc(1, sizeof(*self));
    if (!self)
        return NULL;
    self->connection = xpc_connection_create(name, NULL);
    self->ended = dispatch_semaphore_create(0);
    // Errors also arrive as the answer to the request, which is where they are handled.
    xpc_connection_set_event_handler(self->connection, ^(xpc_object_t event) { (void)event; });
    xpc_connection_resume(self->connection);
    xpc_object_t descriptors = xpc_array_create(NULL, 0);
    for (size_t index = 0; index < count; ++index)
        xpc_array_set_fd(descriptors, XPC_ARRAY_APPEND, files[index]);
    xpc_object_t request = xpc_dictionary_create(NULL, NULL, 0);
    xpc_dictionary_set_value(request, "files", descriptors);
    // The answer may still be signalling while another thread already frees the connection.
    dispatch_semaphore_t ended = self->ended;
    dispatch_retain(ended);
    xpc_connection_send_message_with_reply(self->connection, request, NULL, ^(xpc_object_t answer) {
        const bool valid = xpc_get_type(answer) == XPC_TYPE_DICTIONARY;
        self->status = valid ? xpc_dictionary_get_int64(answer, "status") : -1;
        dispatch_semaphore_signal(ended);
        dispatch_release(ended);
    });
    xpc_release(request);
    xpc_release(descriptors);
    return self;
}

/// Wait for the end of the host process. Returns its wait status, or -1 if the service is gone.
int vst3_service_wait(struct service_connection *self) {
    dispatch_semaphore_wait(self->ended, DISPATCH_TIME_FOREVER);
    dispatch_semaphore_signal(self->ended); // for the next one who asks
    return (int)self->status;
}

/// Drop the connection. The service then ends the host process, if it still runs.
void vst3_service_stop(struct service_connection *self) { xpc_connection_cancel(self->connection); }

/// Process id of the service, for tests.
int vst3_service_pid(struct service_connection *self) { return xpc_connection_get_pid(self->connection); }

/// End the host process if it still runs, and free the connection.
void vst3_service_free(struct service_connection *self) {
    vst3_service_stop(self);
    vst3_service_wait(self);
    xpc_release(self->connection);
    dispatch_release(self->ended);
    free(self);
}
