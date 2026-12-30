#include "vzjson.hpp"

#include <cassert>
#include <cmath>
#include <cstring>
#include <iostream>
#include <string>

int main() {
    assert(vzjson_cabi_version() == 0x010200u);

    auto doc = vzjson::Doc::read(R"({"a":1,"b":[-2,3.25],"s":"hi","t":true})");
    assert(doc.val_count() > 0);
    assert(doc.val_type(0) == VZJSON_TYPE_OBJ);

    auto a_idx = doc.obj_get_idx(0, "a");
    assert(doc.get_u64(a_idx) == 1);

    auto b1_idx = doc.ptr_idx("/b/1");
    assert(std::fabs(doc.get_f64(b1_idx) - 3.25) < 1e-12);
    assert(doc.get_i64(doc.arr_get_idx(doc.obj_get_idx(0, "b"), 0)) == -2);

    assert(doc.get_str(doc.obj_get_idx(0, "s")) == "hi");
    assert(doc.get_bool(doc.obj_get_idx(0, "t")) == true);

    auto written = doc.write();
    char buf[256];
    auto n = doc.write_buf(buf, sizeof(buf));
    assert(n == written.size());
    assert(std::string_view(buf, n) == written.view());

    auto sub = doc.ptr_write("/b");
    assert(sub.view() == "[-2,3.25]");

    // JSON5
    auto doc5 = vzjson::Doc::read("{/*c*/ k: 'v',}", VZJSON_READ_JSON5);
    assert(doc5.get_str(doc5.obj_get_idx(0, "k")) == "v");

    // MutDoc operations
    auto mdoc = doc.to_mut();
    mdoc.ptr_set_json("/s", R"("bye")");
    mdoc.ptr_remove("/t");

    auto patch_doc = vzjson::Doc::read(R"([{"op":"replace","path":"/a","value":99}])");
    mdoc.patch(patch_doc);

    auto merge_doc = vzjson::Doc::read(R"({"added":true})");
    mdoc.merge_patch(merge_doc);

    auto m_out = mdoc.write();
    assert(!m_out.empty());

    auto doc2 = mdoc.to_doc();
    assert(doc2.get_u64(doc2.obj_get_idx(0, "a")) == 99);
    assert(doc2.get_str(doc2.obj_get_idx(0, "s")) == "bye");
    assert(doc2.get_bool(doc2.obj_get_idx(0, "added")) == true);

    // Exception on invalid JSON
    bool threw = false;
    try {
        (void)vzjson::Doc::read("{");
    } catch (const vzjson::Error &e) {
        threw = (e.code() != 0);
    }
    assert(threw);

    std::cout << "test_cpp: all assertions passed\n";
    return 0;
}
