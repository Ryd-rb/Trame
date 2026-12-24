#ifndef TRAME_RECOVERY_APPROVAL_BRIDGE_V1_H
#define TRAME_RECOVERY_APPROVAL_BRIDGE_V1_H
#include <stdint.h>
#if defined(_WIN32)
#define TRAME_APPROVAL_CALL __cdecl
#if defined(TRAME_APPROVAL_BRIDGE_BUILD)
#define TRAME_APPROVAL_API __declspec(dllexport)
#else
#define TRAME_APPROVAL_API __declspec(dllimport)
#endif
#else
#define TRAME_APPROVAL_CALL
#define TRAME_APPROVAL_API
#endif
#ifdef __cplusplus
extern "C" {
#endif
#pragma pack(push,8)
typedef struct TrameApprovalBytesV1 {const uint8_t* data;uint64_t size;} TrameApprovalBytesV1;
typedef struct TrameApprovalPathV1 {const uint16_t* data;uint64_t units;} TrameApprovalPathV1;
typedef struct TrameApprovalStateV1 {
    uint32_t size;                 /* exactly72 on x64 */
    uint32_t domain;               /* 0 development,1 operational */
    TrameApprovalBytesV1 authorities;   /* compact Artifact name authorities */
    TrameApprovalBytesV1 configuration; /* exact pinned roster bytes */
    TrameApprovalBytesV1 head;          /* canonical full nested Head */
    TrameApprovalBytesV1 subject;       /* canonical expected Subject */
} TrameApprovalStateV1;
typedef int32_t (TRAME_APPROVAL_CALL *TrameApprovalCurrentV1)(void* context,TrameApprovalStateV1* state);
typedef int32_t (TRAME_APPROVAL_CALL *TrameApprovalVerifyV1)(void* context,const uint8_t* public32,const uint8_t* message,uint64_t message_size,const uint8_t* signature64);
typedef struct TrameApprovalCallbacksV1 {
    uint32_t size;                 /* exactly32 on x64 */
    uint32_t version;              /* exactly1 */
    void* context;
    TrameApprovalCurrentV1 current;
    TrameApprovalVerifyV1 verify_ed25519;
} TrameApprovalCallbacksV1;
typedef struct TrameApprovalRequestV1 {
    uint32_t size;                 /* exactly80 on x64 */
    uint32_t domain;               /* independently required deployment domain */
    TrameApprovalPathV1 directory; /* absolute UTF-16, explicit unit count */
    TrameApprovalPathV1 pins;      /* absolute, outside candidate directory */
    TrameApprovalBytesV1 approvals;
    TrameApprovalBytesV1 trial;
    uint32_t has_trial;            /* exactly0 or1; absent view must be null/0 */
    uint32_t reserved;             /* exactly0 */
} TrameApprovalRequestV1;
#pragma pack(pop)
/* Callbacks return0 success,4 invalid,5 unavailable/withdrawn,6 I/O.
   Every nonzero value blocks confirmation. current's views remain immutable
   and pinned for the whole call; verify's input pointers last only until return.
   No callback may throw across the ABI. A caller holds its authenticated lease
   and immutable package/PINS snapshot throughout and independently pins this
   DLL. The interface contains no signer, service selector or release operation.
   All byte records have a4MiB limit; paths have1..32767 UTF-16 units, no NUL.
   Optional diagnostic is canonical compact without LF, no terminating NUL.
   null/0 diagnostic is allowed. written, when nonnull, receives required bytes.
   A nonzero insufficient buffer returns6 without a partial diagnostic.
   Return0 records verification only; the protected host owns all authority. */
TRAME_APPROVAL_API uint32_t TRAME_APPROVAL_CALL trame_approval_abi_v1(void);
TRAME_APPROVAL_API int32_t TRAME_APPROVAL_CALL trame_approval_check_v1(const TrameApprovalRequestV1* request,const TrameApprovalCallbacksV1* callbacks,uint8_t* diagnostic,uint64_t capacity,uint64_t* written);
#ifdef __cplusplus
}
#endif
#endif
