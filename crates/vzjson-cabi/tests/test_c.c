#include "vzjson.h"

#include <assert.h>
#include <math.h>
#include <stdio.h>
#include <string.h>

int main(void) {
    assert(vzjson_cabi_version() == 0x010201u);

    /* 1. Read standard JSON and inspect values */
    const char *json = "{\"name\":\"vzjson\",\"nums\":[10,-20,3.5],\"ok\":true,\"nil\":null}";
    uint32_t err_code = 999;
    size_t err_pos = 999;
    vzjson_doc *doc = vzjson_read(json, strlen(json), VZJSON_READ_NOFLAG, &err_code, &err_pos);
    assert(doc != NULL);
    assert(err_code == 0);
    assert(err_pos == 0);
    assert(vzjson_doc_val_count(doc) > 0);
    assert(vzjson_val_type(doc, 0) == VZJSON_TYPE_OBJ);
    assert(vzjson_val_len(doc, 0) == 4);

    size_t name_idx = 0;
    assert(vzjson_obj_get_idx(doc, 0, "name", 4, &name_idx));
    assert(vzjson_val_type(doc, name_idx) == VZJSON_TYPE_STR);
    size_t s_len = 0;
    const char *s = vzjson_val_get_str(doc, name_idx, &s_len);
    assert(s != NULL && s_len == 6 && memcmp(s, "vzjson", 6) == 0);

    size_t nums_idx = 0;
    assert(vzjson_obj_get_idx(doc, 0, "nums", 4, &nums_idx));
    assert(vzjson_val_type(doc, nums_idx) == VZJSON_TYPE_ARR);
    assert(vzjson_val_len(doc, nums_idx) == 3);

    size_t elem0 = 0, elem1 = 0, elem2 = 0;
    assert(vzjson_arr_get_idx(doc, nums_idx, 0, &elem0));
    assert(vzjson_arr_get_idx(doc, nums_idx, 1, &elem1));
    assert(vzjson_arr_get_idx(doc, nums_idx, 2, &elem2));
    assert(vzjson_val_next_sibling(doc, elem0) == elem1);
    assert(vzjson_val_next_sibling(doc, elem1) == elem2);

    uint64_t u64v = 0;
    int64_t i64v = 0;
    double f64v = 0.0;
    assert(vzjson_val_get_u64(doc, elem0, &u64v) && u64v == 10);
    assert(vzjson_val_get_i64(doc, elem1, &i64v) && i64v == -20);
    assert(vzjson_val_get_f64(doc, elem2, &f64v) && fabs(f64v - 3.5) < 1e-12);

    size_t ok_idx = 0;
    assert(vzjson_obj_get_idx(doc, 0, "ok", 2, &ok_idx));
    bool bval = false;
    assert(vzjson_val_get_bool(doc, ok_idx, &bval) && bval == true);
    assert(vzjson_val_subtype(doc, ok_idx) == VZJSON_SUBTYPE_TRUE);

    /* 2. Pointer lookup and write */
    size_t ptr_elem1 = 0;
    assert(vzjson_doc_ptr_idx(doc, "/nums/1", 7, &ptr_elem1));
    assert(ptr_elem1 == elem1);

    size_t out_len = 0;
    char *sub = vzjson_doc_ptr_write(doc, "/nums", 5, VZJSON_WRITE_NOFLAG, &out_len);
    assert(sub != NULL && out_len == 12 && memcmp(sub, "[10,-20,3.5]", 12) == 0);
    vzjson_str_free(sub);

    /* 3. write and write_buf */
    char *written = vzjson_write(doc, VZJSON_WRITE_NOFLAG, &out_len);
    assert(written != NULL && out_len == strlen(json));
    char buf[256];
    size_t n = vzjson_write_buf(doc, VZJSON_WRITE_NOFLAG, buf, sizeof(buf));
    assert(n == out_len && memcmp(buf, written, n) == 0);
    assert(vzjson_write_buf(doc, VZJSON_WRITE_NOFLAG, buf, 4) == 0);
    vzjson_str_free(written);

    /* 4. JSON5 read */
    const char *json5 = "{/*comment*/ unquoted: 'hello', arr: [1, 2,],}";
    vzjson_doc *doc5 = vzjson_read(json5, strlen(json5), VZJSON_READ_JSON5, &err_code, &err_pos);
    assert(doc5 != NULL && err_code == 0);
    size_t unq_idx = 0;
    assert(vzjson_obj_get_idx(doc5, 0, "unquoted", 8, &unq_idx));
    s = vzjson_val_get_str(doc5, unq_idx, &s_len);
    assert(s != NULL && s_len == 5 && memcmp(s, "hello", 5) == 0);
    vzjson_doc_free(doc5);

    /* 5. MutDoc: ptr_set_json, ptr_remove, patch, merge_patch */
    vzjson_mut_doc *mdoc = vzjson_doc_to_mut(doc);
    assert(mdoc != NULL);
    assert(vzjson_mut_ptr_set_json(mdoc, "/name", 5, "\"updated\"", 9, VZJSON_READ_NOFLAG));
    assert(vzjson_mut_ptr_remove(mdoc, "/nil", 4));

    const char *patch_json = "[{\"op\":\"add\",\"path\":\"/extra\",\"value\":42}]";
    vzjson_doc *pdoc = vzjson_read(patch_json, strlen(patch_json), VZJSON_READ_NOFLAG, NULL, NULL);
    assert(pdoc != NULL);
    assert(vzjson_mut_patch(mdoc, pdoc));
    vzjson_doc_free(pdoc);

    const char *merge_json = "{\"ok\":false,\"extra\":null}";
    vzjson_doc *mpdoc = vzjson_read(merge_json, strlen(merge_json), VZJSON_READ_NOFLAG, NULL, NULL);
    assert(mpdoc != NULL);
    assert(vzjson_mut_merge_patch(mdoc, mpdoc));
    vzjson_doc_free(mpdoc);

    char *mstr = vzjson_mut_write(mdoc, VZJSON_WRITE_NOFLAG, &out_len);
    assert(mstr != NULL && out_len > 0);
    vzjson_str_free(mstr);

    vzjson_doc *doc2 = vzjson_mut_doc_to_doc(mdoc);
    assert(doc2 != NULL);
    size_t ok2 = 0;
    assert(vzjson_obj_get_idx(doc2, 0, "ok", 2, &ok2));
    assert(vzjson_val_get_bool(doc2, ok2, &bval) && bval == false);
    assert(!vzjson_obj_get_idx(doc2, 0, "extra", 5, &ok2));

    vzjson_mut_doc *empty_m = vzjson_mut_doc_new();
    assert(empty_m != NULL);
    vzjson_mut_doc_free(empty_m);

    vzjson_doc_free(doc2);
    vzjson_mut_doc_free(mdoc);
    vzjson_doc_free(doc);

    /* 6. Error reporting */
    vzjson_doc *bad = vzjson_read("{bad", 4, VZJSON_READ_NOFLAG, &err_code, &err_pos);
    assert(bad == NULL && err_code != 0);

    printf("test_c: all assertions passed\n");
    return 0;
}
