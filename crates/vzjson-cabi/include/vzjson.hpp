#ifndef VZJSON_HPP
#define VZJSON_HPP

#include "vzjson.h"

#include <cstddef>
#include <cstdint>
#include <memory>
#include <stdexcept>
#include <string>
#include <string_view>

namespace vzjson {

class Error : public std::runtime_error {
public:
    Error(const std::string &msg, uint32_t code = 0, size_t pos = 0)
        : std::runtime_error(msg), code_(code), pos_(pos) {}

    uint32_t code() const noexcept { return code_; }
    size_t pos() const noexcept { return pos_; }

private:
    uint32_t code_;
    size_t pos_;
};

class CStr {
public:
    CStr() noexcept = default;
    CStr(char *ptr, size_t len) noexcept : ptr_(ptr), len_(len) {}

    char *get() noexcept { return ptr_.get(); }
    const char *get() const noexcept { return ptr_.get(); }
    size_t size() const noexcept { return len_; }
    bool empty() const noexcept { return len_ == 0; }
    explicit operator bool() const noexcept { return static_cast<bool>(ptr_); }

    std::string_view view() const noexcept {
        return ptr_ ? std::string_view(ptr_.get(), len_) : std::string_view();
    }

    std::string str() const {
        return ptr_ ? std::string(ptr_.get(), len_) : std::string();
    }

private:
    struct Deleter {
        void operator()(char *p) const noexcept { vzjson_str_free(p); }
    };
    std::unique_ptr<char, Deleter> ptr_;
    size_t len_ = 0;
};

class MutDoc;

class Doc {
public:
    Doc() noexcept = default;
    explicit Doc(vzjson_doc *raw) noexcept : ptr_(raw) {}

    static Doc read(std::string_view json, uint32_t flags = VZJSON_READ_NOFLAG) {
        uint32_t err_code = 0;
        size_t err_pos = 0;
        vzjson_doc *d = vzjson_read(json.data(), json.size(), flags, &err_code, &err_pos);
        if (!d) {
            throw Error("vzjson_read failed", err_code, err_pos);
        }
        return Doc(d);
    }

    CStr write(uint32_t flags = VZJSON_WRITE_NOFLAG) const {
        size_t len = 0;
        char *s = vzjson_write(ptr_.get(), flags, &len);
        if (!s) {
            throw Error("vzjson_write failed");
        }
        return CStr(s, len);
    }

    size_t write_buf(char *buf, size_t buf_len, uint32_t flags = VZJSON_WRITE_NOFLAG) const noexcept {
        return vzjson_write_buf(ptr_.get(), flags, buf, buf_len);
    }

    size_t val_count() const noexcept {
        return vzjson_doc_val_count(ptr_.get());
    }

    size_t ptr_idx(std::string_view ptr) const {
        size_t idx = 0;
        if (!vzjson_doc_ptr_idx(ptr_.get(), ptr.data(), ptr.size(), &idx)) {
            throw Error("vzjson_doc_ptr_idx failed");
        }
        return idx;
    }

    CStr ptr_write(std::string_view ptr, uint32_t flags = VZJSON_WRITE_NOFLAG) const {
        size_t len = 0;
        char *s = vzjson_doc_ptr_write(ptr_.get(), ptr.data(), ptr.size(), flags, &len);
        if (!s) {
            throw Error("vzjson_doc_ptr_write failed");
        }
        return CStr(s, len);
    }

    uint8_t val_type(size_t idx) const noexcept { return vzjson_val_type(ptr_.get(), idx); }
    uint8_t val_subtype(size_t idx) const noexcept { return vzjson_val_subtype(ptr_.get(), idx); }
    size_t val_len(size_t idx) const noexcept { return vzjson_val_len(ptr_.get(), idx); }
    size_t val_next_sibling(size_t idx) const noexcept { return vzjson_val_next_sibling(ptr_.get(), idx); }

    bool get_bool(size_t idx) const {
        bool out = false;
        if (!vzjson_val_get_bool(ptr_.get(), idx, &out)) {
            throw Error("vzjson_val_get_bool failed");
        }
        return out;
    }

    uint64_t get_u64(size_t idx) const {
        uint64_t out = 0;
        if (!vzjson_val_get_u64(ptr_.get(), idx, &out)) {
            throw Error("vzjson_val_get_u64 failed");
        }
        return out;
    }

    int64_t get_i64(size_t idx) const {
        int64_t out = 0;
        if (!vzjson_val_get_i64(ptr_.get(), idx, &out)) {
            throw Error("vzjson_val_get_i64 failed");
        }
        return out;
    }

    double get_f64(size_t idx) const {
        double out = 0.0;
        if (!vzjson_val_get_f64(ptr_.get(), idx, &out)) {
            throw Error("vzjson_val_get_f64 failed");
        }
        return out;
    }

    std::string_view get_str(size_t idx) const {
        size_t len = 0;
        const char *s = vzjson_val_get_str(ptr_.get(), idx, &len);
        if (!s) {
            throw Error("vzjson_val_get_str failed");
        }
        return std::string_view(s, len);
    }

    size_t arr_get_idx(size_t arr_idx, size_t elem_pos) const {
        size_t out = 0;
        if (!vzjson_arr_get_idx(ptr_.get(), arr_idx, elem_pos, &out)) {
            throw Error("vzjson_arr_get_idx failed");
        }
        return out;
    }

    size_t obj_get_idx(size_t obj_idx, std::string_view key) const {
        size_t out = 0;
        if (!vzjson_obj_get_idx(ptr_.get(), obj_idx, key.data(), key.size(), &out)) {
            throw Error("vzjson_obj_get_idx failed");
        }
        return out;
    }

    inline MutDoc to_mut() const;

    vzjson_doc *raw() noexcept { return ptr_.get(); }
    const vzjson_doc *raw() const noexcept { return ptr_.get(); }
    explicit operator bool() const noexcept { return static_cast<bool>(ptr_); }

private:
    struct Deleter {
        void operator()(vzjson_doc *d) const noexcept { vzjson_doc_free(d); }
    };
    std::unique_ptr<vzjson_doc, Deleter> ptr_;
};

class MutDoc {
public:
    MutDoc() : ptr_(vzjson_mut_doc_new()) {
        if (!ptr_) {
            throw Error("vzjson_mut_doc_new failed");
        }
    }
    explicit MutDoc(vzjson_mut_doc *raw) noexcept : ptr_(raw) {}

    Doc to_doc() const {
        vzjson_doc *d = vzjson_mut_doc_to_doc(ptr_.get());
        if (!d) {
            throw Error("vzjson_mut_doc_to_doc failed");
        }
        return Doc(d);
    }

    CStr write(uint32_t flags = VZJSON_WRITE_NOFLAG) const {
        size_t len = 0;
        char *s = vzjson_mut_write(ptr_.get(), flags, &len);
        if (!s) {
            throw Error("vzjson_mut_write failed");
        }
        return CStr(s, len);
    }

    void patch(const Doc &patch_doc) {
        if (!vzjson_mut_patch(ptr_.get(), patch_doc.raw())) {
            throw Error("vzjson_mut_patch failed");
        }
    }

    void merge_patch(const Doc &patch_doc) {
        if (!vzjson_mut_merge_patch(ptr_.get(), patch_doc.raw())) {
            throw Error("vzjson_mut_merge_patch failed");
        }
    }

    void ptr_set_json(
        std::string_view ptr,
        std::string_view val_json,
        uint32_t read_flags = VZJSON_READ_NOFLAG) {
        if (!vzjson_mut_ptr_set_json(
                ptr_.get(), ptr.data(), ptr.size(), val_json.data(), val_json.size(), read_flags)) {
            throw Error("vzjson_mut_ptr_set_json failed");
        }
    }

    void ptr_remove(std::string_view ptr) {
        if (!vzjson_mut_ptr_remove(ptr_.get(), ptr.data(), ptr.size())) {
            throw Error("vzjson_mut_ptr_remove failed");
        }
    }

    vzjson_mut_doc *raw() noexcept { return ptr_.get(); }
    const vzjson_mut_doc *raw() const noexcept { return ptr_.get(); }
    explicit operator bool() const noexcept { return static_cast<bool>(ptr_); }

private:
    struct Deleter {
        void operator()(vzjson_mut_doc *d) const noexcept { vzjson_mut_doc_free(d); }
    };
    std::unique_ptr<vzjson_mut_doc, Deleter> ptr_;
};

inline MutDoc Doc::to_mut() const {
    vzjson_mut_doc *m = vzjson_doc_to_mut(ptr_.get());
    if (!m) {
        throw Error("vzjson_doc_to_mut failed");
    }
    return MutDoc(m);
}

} // namespace vzjson

#endif /* VZJSON_HPP */
