#ifndef VZJSON_H
#define VZJSON_H

#include <stdbool.h>
#include <stddef.h>
#include <stdint.h>

#ifdef __cplusplus
extern "C" {
#endif

/* Value types (matches vzjson::Type) */
#define VZJSON_TYPE_NONE 0u
#define VZJSON_TYPE_RAW  1u
#define VZJSON_TYPE_NULL 2u
#define VZJSON_TYPE_BOOL 3u
#define VZJSON_TYPE_NUM  4u
#define VZJSON_TYPE_STR  5u
#define VZJSON_TYPE_ARR  6u
#define VZJSON_TYPE_OBJ  7u

/* Value subtypes (matches vzjson::Subtype) */
#define VZJSON_SUBTYPE_NONE  0u
#define VZJSON_SUBTYPE_FALSE 0u
#define VZJSON_SUBTYPE_UINT  0u
#define VZJSON_SUBTYPE_TRUE  (1u << 3)
#define VZJSON_SUBTYPE_SINT  (1u << 3)
#define VZJSON_SUBTYPE_NOESC (1u << 3)
#define VZJSON_SUBTYPE_REAL  (2u << 3)

/* Read flags (matches vzjson::ReadFlags) */
#define VZJSON_READ_NOFLAG                 0u
#define VZJSON_READ_INSITU                 (1u << 0)
#define VZJSON_READ_STOP_WHEN_DONE         (1u << 1)
#define VZJSON_READ_ALLOW_TRAILING_COMMAS  (1u << 2)
#define VZJSON_READ_ALLOW_COMMENTS         (1u << 3)
#define VZJSON_READ_ALLOW_INF_AND_NAN      (1u << 4)
#define VZJSON_READ_NUMBER_AS_RAW          (1u << 5)
#define VZJSON_READ_ALLOW_INVALID_UNICODE  (1u << 6)
#define VZJSON_READ_BIGNUM_AS_RAW          (1u << 7)
#define VZJSON_READ_ALLOW_BOM              (1u << 8)
#define VZJSON_READ_ALLOW_EXT_NUMBER       (1u << 9)
#define VZJSON_READ_ALLOW_EXT_ESCAPE       (1u << 10)
#define VZJSON_READ_ALLOW_EXT_WHITESPACE   (1u << 11)
#define VZJSON_READ_ALLOW_SINGLE_QUOTED_STR (1u << 12)
#define VZJSON_READ_ALLOW_UNQUOTED_KEY     (1u << 13)
#define VZJSON_READ_ALLOW_UNESCAPED_CTRL   (1u << 14)
#define VZJSON_READ_JSON5                  ( \
    VZJSON_READ_ALLOW_TRAILING_COMMAS |      \
    VZJSON_READ_ALLOW_COMMENTS |             \
    VZJSON_READ_ALLOW_INF_AND_NAN |          \
    VZJSON_READ_ALLOW_EXT_NUMBER |           \
    VZJSON_READ_ALLOW_EXT_ESCAPE |           \
    VZJSON_READ_ALLOW_EXT_WHITESPACE |       \
    VZJSON_READ_ALLOW_SINGLE_QUOTED_STR |    \
    VZJSON_READ_ALLOW_UNQUOTED_KEY |         \
    VZJSON_READ_ALLOW_UNESCAPED_CTRL)

/* Write flags (matches vzjson::WriteFlags) */
#define VZJSON_WRITE_NOFLAG                0u
#define VZJSON_WRITE_PRETTY                (1u << 0)
#define VZJSON_WRITE_ESCAPE_UNICODE        (1u << 1)
#define VZJSON_WRITE_ESCAPE_SLASHES        (1u << 2)
#define VZJSON_WRITE_ALLOW_INF_AND_NAN     (1u << 3)
#define VZJSON_WRITE_INF_AND_NAN_AS_NULL   (1u << 4)
#define VZJSON_WRITE_ALLOW_INVALID_UNICODE (1u << 5)
#define VZJSON_WRITE_PRETTY_TWO_SPACES     (1u << 6)
#define VZJSON_WRITE_NEWLINE_AT_END        (1u << 7)
#define VZJSON_WRITE_LOWERCASE_HEX         (1u << 8)
#define VZJSON_WRITE_PRETTY_TABS           (1u << 9)
#define VZJSON_WRITE_TRAILING_COMMAS       (1u << 10)
#define VZJSON_WRITE_FP_TO_FLOAT           (1u << 27)

typedef struct vzjson_doc vzjson_doc;
typedef struct vzjson_mut_doc vzjson_mut_doc;

uint32_t vzjson_cabi_version(void);
void vzjson_str_free(char *ptr);
void vzjson_doc_free(vzjson_doc *doc);
void vzjson_mut_doc_free(vzjson_mut_doc *doc);

vzjson_doc *vzjson_read(
    const char *data,
    size_t len,
    uint32_t flags,
    uint32_t *out_err_code,
    size_t *out_err_pos);

char *vzjson_write(const vzjson_doc *doc, uint32_t flags, size_t *out_len);
size_t vzjson_write_buf(const vzjson_doc *doc, uint32_t flags, char *buf, size_t buf_len);

size_t vzjson_doc_val_count(const vzjson_doc *doc);
bool vzjson_doc_ptr_idx(
    const vzjson_doc *doc,
    const char *ptr,
    size_t ptr_len,
    size_t *out_idx);
char *vzjson_doc_ptr_write(
    const vzjson_doc *doc,
    const char *ptr,
    size_t ptr_len,
    uint32_t write_flags,
    size_t *out_len);

uint8_t vzjson_val_type(const vzjson_doc *doc, size_t idx);
uint8_t vzjson_val_subtype(const vzjson_doc *doc, size_t idx);
bool vzjson_val_get_bool(const vzjson_doc *doc, size_t idx, bool *out);
bool vzjson_val_get_u64(const vzjson_doc *doc, size_t idx, uint64_t *out);
bool vzjson_val_get_i64(const vzjson_doc *doc, size_t idx, int64_t *out);
bool vzjson_val_get_f64(const vzjson_doc *doc, size_t idx, double *out);
const char *vzjson_val_get_str(const vzjson_doc *doc, size_t idx, size_t *out_len);
size_t vzjson_val_len(const vzjson_doc *doc, size_t idx);
size_t vzjson_val_next_sibling(const vzjson_doc *doc, size_t idx);

bool vzjson_arr_get_idx(
    const vzjson_doc *doc,
    size_t arr_idx,
    size_t elem_pos,
    size_t *out_idx);
bool vzjson_obj_get_idx(
    const vzjson_doc *doc,
    size_t obj_idx,
    const char *key,
    size_t key_len,
    size_t *out_idx);

vzjson_mut_doc *vzjson_mut_doc_new(void);
vzjson_mut_doc *vzjson_doc_to_mut(const vzjson_doc *doc);
vzjson_doc *vzjson_mut_doc_to_doc(const vzjson_mut_doc *mdoc);
char *vzjson_mut_write(const vzjson_mut_doc *mdoc, uint32_t flags, size_t *out_len);

bool vzjson_mut_patch(vzjson_mut_doc *target, const vzjson_doc *patch_doc);
bool vzjson_mut_merge_patch(vzjson_mut_doc *target, const vzjson_doc *patch_doc);
bool vzjson_mut_ptr_set_json(
    vzjson_mut_doc *mdoc,
    const char *ptr,
    size_t ptr_len,
    const char *val_json,
    size_t val_len,
    uint32_t read_flags);
bool vzjson_mut_ptr_remove(vzjson_mut_doc *mdoc, const char *ptr, size_t ptr_len);

#ifdef __cplusplus
}
#endif

#endif /* VZJSON_H */
