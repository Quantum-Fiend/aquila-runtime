#ifndef AQUILA_H
#define AQUILA_H

#include <stdint.h>
#include <stddef.h>
#include <stdbool.h>

#if defined(__cplusplus)
extern "C" {
#endif

// -- Opaque Handles --
typedef struct AquilaRuntime AquilaRuntime;
typedef struct AquilaTask AquilaTask;
typedef struct AquilaBuffer AquilaBuffer;

// -- Runtime Lifecycle --
AquilaRuntime* aquila_runtime_create(void);
void aquila_runtime_destroy(AquilaRuntime* runtime);

// -- Task Submission --
// Context is passed back to the function.
// Note: In this MVP, the callback is executed on the Rust thread.
typedef void (*aquila_task_fn)(void* context);

AquilaTask* aquila_task_submit(
    AquilaRuntime* runtime,
    aquila_task_fn fn,
    void* context
);

void aquila_task_wait(AquilaTask* task);
void aquila_task_destroy(AquilaTask* task);


typedef void (*aquila_completion_fn)(void* ctx);

void aquila_task_on_complete(
    AquilaTask* task,
    aquila_completion_fn callback,
    void* context
);

const char* aquila_get_last_error(void);
void aquila_free_error(char* ptr);

AquilaBuffer* aquila_file_read(
    AquilaRuntime* runtime,
    const char* path
);

// -- Network I/O --
AquilaBuffer* aquila_net_request(
    AquilaRuntime* runtime,
    const char* host,
    uint16_t port,
    const uint8_t* request,
    size_t request_len
);

// -- Buffer Access --
const uint8_t* aquila_buffer_data(AquilaBuffer* buffer);
size_t aquila_buffer_len(AquilaBuffer* buffer);
void aquila_buffer_destroy(AquilaBuffer* buffer);

#if defined(__cplusplus)
}
#endif

#endif
