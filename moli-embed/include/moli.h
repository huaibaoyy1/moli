#ifndef MOLI_EMBED_H
#define MOLI_EMBED_H
#include <stddef.h>
#include <stdint.h>
#ifdef __cplusplus
extern "C" {
#endif
typedef struct MoliBuffer { uint8_t *data; size_t len; } MoliBuffer;
/* Completion transfers result ownership once; engine is the created/current handle.
   status 0 means JSON success, otherwise UTF-8 error. May run on any native thread,
   even before submission returns; do not throw, block, or access JavaScript here. */
typedef void (*MoliDone)(void *context, uint64_t engine, int32_t status, MoliBuffer result);
/* Returns ABI version 2; verify before invoking other functions. */
uint32_t moli_abi_version(void);
/* Start an owner asynchronously. Return 0 for acceptance and exactly one done call;
   otherwise populate error and never invoke done. Keep context alive until done. */
int32_t moli_engine_new(MoliDone done, void *context, MoliBuffer *error);
/* Copy JSON and submit without waiting. Acceptance/rejection follows engine_new.
   Normal commands serialize per engine; closeEngine completes after owner exit.
   shutdownEngine interrupts pending asynchronous work for environment teardown.
   Inputs need only remain valid during this call; done owns its result buffer. */
int32_t moli_engine_submit(uint64_t engine, const uint8_t *request, size_t len, MoliDone done, void *context, MoliBuffer *error);
/* Accepts only the unmodified, still-owned buffer returned above; never free it twice. */
void moli_buffer_free(MoliBuffer buffer);
#ifdef __cplusplus
}
#endif
#endif
