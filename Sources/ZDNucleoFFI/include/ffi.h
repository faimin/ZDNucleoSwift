#pragma once

#include <stdbool.h>
#include <stddef.h>
#include <stdint.h>
#if defined(_MSC_VER)
#include <intrin.h>
#elif !defined(__cplusplus)
#include <stdatomic.h>
#endif

#ifdef __cplusplus
extern "C" {
#endif

typedef struct {
    int32_t code;
} FfiStatus;

#ifdef __cplusplus
static inline FfiStatus boltffi_status_from_code(int32_t code) {
    FfiStatus status = { code };
    return status;
}
#define FFI_STATUS_OK boltffi_status_from_code(0)
#define FFI_STATUS_NULL_POINTER boltffi_status_from_code(1)
#define FFI_STATUS_BUFFER_TOO_SMALL boltffi_status_from_code(2)
#define FFI_STATUS_INVALID_ARG boltffi_status_from_code(3)
#define FFI_STATUS_CANCELLED boltffi_status_from_code(4)
#define FFI_STATUS_INTERNAL_ERROR boltffi_status_from_code(100)
#else
#define FFI_STATUS_OK ((FfiStatus){0})
#define FFI_STATUS_NULL_POINTER ((FfiStatus){1})
#define FFI_STATUS_BUFFER_TOO_SMALL ((FfiStatus){2})
#define FFI_STATUS_INVALID_ARG ((FfiStatus){3})
#define FFI_STATUS_CANCELLED ((FfiStatus){4})
#define FFI_STATUS_INTERNAL_ERROR ((FfiStatus){100})
#endif

typedef struct {
    uint8_t *ptr;
    uintptr_t len;
    uintptr_t cap;
    uintptr_t align;
} FfiBuf_u8;

typedef struct {
    uint8_t *ptr;
    uintptr_t len;
    uintptr_t cap;
} FfiString;

typedef struct {
    FfiString message;
} FfiError;

typedef struct {
    const uint8_t *ptr;
    uintptr_t len;
} FfiSpan;

typedef const void *RustFutureHandle;
typedef int8_t StreamPollResult;
typedef int32_t WaitResult;
typedef void (*RustFutureContinuationCallback)(uint64_t callback_data, int8_t poll_result);
typedef void (*StreamContinuationCallback)(uint64_t callback_data, StreamPollResult result);

#if defined(_MSC_VER)
static inline bool boltffi_atomic_u8_cas(uint8_t *state, uint8_t expected, uint8_t desired) {
    return _InterlockedCompareExchange8((volatile char *)state, (char)desired, (char)expected) == (char)expected;
}

static inline uint64_t boltffi_atomic_u64_exchange(uint64_t *slot, uint64_t value) {
    return (uint64_t)_InterlockedExchange64((volatile __int64 *)slot, (__int64)value);
}

static inline bool boltffi_atomic_u64_cas(uint64_t *slot, uint64_t expected, uint64_t desired) {
    return (uint64_t)_InterlockedCompareExchange64((volatile __int64 *)slot, (__int64)desired, (__int64)expected) == expected;
}

static inline uint64_t boltffi_atomic_u64_load(uint64_t *slot) {
    return (uint64_t)_InterlockedCompareExchange64((volatile __int64 *)slot, 0, 0);
}
#elif defined(__cplusplus) && (defined(__clang__) || defined(__GNUC__))
static inline bool boltffi_atomic_u8_cas(uint8_t *state, uint8_t expected, uint8_t desired) {
    return __atomic_compare_exchange_n(state, &expected, desired, false, __ATOMIC_ACQ_REL, __ATOMIC_ACQUIRE);
}

static inline uint64_t boltffi_atomic_u64_exchange(uint64_t *slot, uint64_t value) {
    return __atomic_exchange_n(slot, value, __ATOMIC_ACQ_REL);
}

static inline bool boltffi_atomic_u64_cas(uint64_t *slot, uint64_t expected, uint64_t desired) {
    return __atomic_compare_exchange_n(slot, &expected, desired, false, __ATOMIC_ACQ_REL, __ATOMIC_ACQUIRE);
}

static inline uint64_t boltffi_atomic_u64_load(uint64_t *slot) {
    return __atomic_load_n(slot, __ATOMIC_ACQUIRE);
}
#elif defined(__cplusplus)
#error "BoltFFI C++ atomics require GCC, Clang, or MSVC"
#else
static inline bool boltffi_atomic_u8_cas(uint8_t *state, uint8_t expected, uint8_t desired) {
    return atomic_compare_exchange_strong_explicit((_Atomic uint8_t *)state, &expected, desired, memory_order_acq_rel, memory_order_acquire);
}

static inline uint64_t boltffi_atomic_u64_exchange(uint64_t *slot, uint64_t value) {
    return atomic_exchange_explicit((_Atomic uint64_t *)slot, value, memory_order_acq_rel);
}

static inline bool boltffi_atomic_u64_cas(uint64_t *slot, uint64_t expected, uint64_t desired) {
    return atomic_compare_exchange_strong_explicit((_Atomic uint64_t *)slot, &expected, desired, memory_order_acq_rel, memory_order_acquire);
}

static inline uint64_t boltffi_atomic_u64_load(uint64_t *slot) {
    return atomic_load_explicit((_Atomic uint64_t *)slot, memory_order_acquire);
}
#endif

typedef struct {
    uint64_t handle;
    const void *vtable;
} BoltFFICallbackHandle;

void boltffi_free_string(FfiString string);
void boltffi_free_buf(FfiBuf_u8 buf);
FfiString boltffi_buf_into_string(FfiBuf_u8 buf);
FfiBuf_u8 boltffi_buf_from_bytes(const uint8_t *ptr, uintptr_t len);
FfiBuf_u8 boltffi_buf_with_len(uintptr_t len);
FfiBuf_u8 boltffi_callback_error(const uint8_t *message, uintptr_t length);
FfiStatus boltffi_last_error_message(FfiString *out);
void boltffi_clear_last_error(void);
typedef struct {
    uint32_t location;
    uint32_t length;
} ___Utf16Range;
typedef int32_t ___CaseMatching;
#define CASE_MATCHING_SMART ((___CaseMatching)0)
#define CASE_MATCHING_IGNORE ((___CaseMatching)1)
#define CASE_MATCHING_RESPECT ((___CaseMatching)2)
typedef int32_t ___MatchMode;
#define MATCH_MODE_FUZZY ((___MatchMode)0)
#define MATCH_MODE_SUBSTRING ((___MatchMode)1)
#define MATCH_MODE_PREFIX ((___MatchMode)2)
#define MATCH_MODE_POSTFIX ((___MatchMode)3)
#define MATCH_MODE_EXACT ((___MatchMode)4)
#define MATCH_MODE_QUERY ((___MatchMode)5)
typedef int32_t ___Normalization;
#define NORMALIZATION_SMART ((___Normalization)0)
#define NORMALIZATION_NEVER ((___Normalization)1)
void boltffi_release_class_9zd_nucleo13NucleoMatcher(uint64_t handle);
uint64_t boltffi_init_class_9zd_nucleo13NucleoMatcher3new(const uint8_t *options_ptr, uintptr_t options_len);
FfiBuf_u8 boltffi_method_class_9zd_nucleo13NucleoMatcher5score(uint64_t receiver, const uint8_t *text_ptr, uintptr_t text_len, const uint8_t *query_ptr, uintptr_t query_len, ___MatchMode mode);
FfiBuf_u8 boltffi_method_class_9zd_nucleo13NucleoMatcher4find(uint64_t receiver, const uint8_t *text_ptr, uintptr_t text_len, const uint8_t *query_ptr, uintptr_t query_len, ___MatchMode mode);
FfiBuf_u8 boltffi_method_class_9zd_nucleo13NucleoMatcher10match_list(uint64_t receiver, const uint8_t *items_ptr, uintptr_t items_len, const uint8_t *query_ptr, uintptr_t query_len, ___MatchMode mode, const uint8_t *limit_ptr, uintptr_t limit_len);
void boltffi_release_class_9zd_nucleo12NucleoSearch(uint64_t handle);
uint64_t boltffi_init_class_9zd_nucleo12NucleoSearch3new(const uint8_t *options_ptr, uintptr_t options_len);
FfiBuf_u8 boltffi_method_class_9zd_nucleo12NucleoSearch6append(uint64_t receiver, const uint8_t *items_ptr, uintptr_t items_len);
FfiStatus boltffi_method_class_9zd_nucleo12NucleoSearch9set_query(uint64_t receiver, const uint8_t *query_ptr, uintptr_t query_len);
FfiBuf_u8 boltffi_method_class_9zd_nucleo12NucleoSearch4tick(uint64_t receiver, uint32_t timeout_ms, const uint8_t *limit_ptr, uintptr_t limit_len);
FfiBuf_u8 boltffi_method_class_9zd_nucleo12NucleoSearch8snapshot(uint64_t receiver, const uint8_t *limit_ptr, uintptr_t limit_len);
FfiStatus boltffi_method_class_9zd_nucleo12NucleoSearch5reset(uint64_t receiver);

#ifdef __cplusplus
}
#endif