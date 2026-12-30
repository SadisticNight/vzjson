#![deny(unsafe_op_in_unsafe_fn)]

use std::alloc::{alloc, dealloc, Layout};
use std::ffi::c_char;
use std::mem::{align_of, size_of};
use std::ptr::{copy_nonoverlapping, null, null_mut};
use std::slice;

use vzjson::{
    Doc, MutDoc, ReadErrorCode, ReadFlags, Type, Val, ValRef, WriteFlags, SUBTYPE_MASK, TAG_BIT,
};

pub const VZJSON_CABI_VERSION: u32 = vzjson::vzjson_version();

/// Opaque handle to an immutable `vzjson::Doc`.
pub struct VzDoc(Doc);

/// Opaque handle to a mutable `vzjson::MutDoc`.
pub struct VzMutDoc(MutDoc);

const HDR_SIZE: usize = size_of::<usize>();
const HDR_ALIGN: usize = align_of::<usize>();

fn alloc_c_bytes(bytes: &[u8]) -> *mut c_char {
    let total = match HDR_SIZE.checked_add(bytes.len()).and_then(|n| n.checked_add(1)) {
        Some(n) => n,
        None => return null_mut(),
    };
    let layout = match Layout::from_size_align(total, HDR_ALIGN) {
        Ok(l) => l,
        Err(_) => return null_mut(),
    };
    // SAFETY: `layout` has non-zero size (`HDR_SIZE + 1 >= 1`) and valid alignment `HDR_ALIGN`.
    let base = unsafe { alloc(layout) };
    if base.is_null() {
        return null_mut();
    }
    // SAFETY: `base` is valid for `HDR_SIZE` bytes and properly aligned for `usize`.
    unsafe {
        (base as *mut usize).write(bytes.len());
    }
    // SAFETY: `base.add(HDR_SIZE)` is within the `total`-byte allocation and valid for `bytes.len() + 1` bytes.
    unsafe {
        let data_ptr = base.add(HDR_SIZE);
        if !bytes.is_empty() {
            copy_nonoverlapping(bytes.as_ptr(), data_ptr, bytes.len());
        }
        data_ptr.add(bytes.len()).write(0);
        data_ptr as *mut c_char
    }
}

#[inline]
unsafe fn bytes_from_raw<'a>(ptr: *const c_char, len: usize) -> Option<&'a [u8]> {
    if len == 0 {
        Some(&[])
    } else if ptr.is_null() {
        None
    } else {
        // SAFETY: Caller guarantees `ptr` is valid for `len` bytes for lifetime `'a`.
        Some(unsafe { slice::from_raw_parts(ptr as *const u8, len) })
    }
}

#[inline]
fn val_next_idx(vals: &[Val], idx: usize) -> usize {
    match vals.get(idx) {
        Some(v) if matches!(v.get_type(), Type::Arr | Type::Obj) => idx + (v.uni as usize),
        _ => idx + 1,
    }
}

fn find_val_ref_rec<'a>(
    vals: &[Val],
    cur: ValRef<'a>,
    target_idx: usize,
) -> Option<ValRef<'a>> {
    let cur_idx = cur.idx();
    if cur_idx == target_idx {
        return Some(cur);
    }
    if target_idx < cur_idx || target_idx >= val_next_idx(vals, cur_idx) {
        return None;
    }
    match cur.get_type() {
        Type::Arr => {
            let mut it = cur.iter_arr();
            while let Some(child) = it.next() {
                let next = val_next_idx(vals, child.idx());
                if target_idx < next {
                    return find_val_ref_rec(vals, child, target_idx);
                }
            }
            None
        }
        Type::Obj => {
            let mut it = cur.iter_obj();
            while let Some((k, v)) = it.next() {
                if k.idx() == target_idx {
                    return Some(k);
                }
                let next = val_next_idx(vals, v.idx());
                if target_idx < next {
                    return find_val_ref_rec(vals, v, target_idx);
                }
            }
            None
        }
        _ => None,
    }
}

fn find_val_ref(doc: &Doc, target_idx: usize) -> Option<ValRef<'_>> {
    let vals = doc.raw_vals();
    if target_idx >= vals.len() {
        return None;
    }
    let root = doc.root()?;
    find_val_ref_rec(vals, root, target_idx)
}

#[no_mangle]
pub extern "C" fn vzjson_cabi_version() -> u32 {
    VZJSON_CABI_VERSION
}

#[no_mangle]
pub unsafe extern "C" fn vzjson_str_free(ptr: *mut c_char) {
    if ptr.is_null() {
        return;
    }
    // SAFETY: `ptr` was returned by `alloc_c_bytes`, so `HDR_SIZE` bytes precede it with the stored length.
    unsafe {
        let base = (ptr as *mut u8).sub(HDR_SIZE);
        let len = (base as *const usize).read();
        let total = HDR_SIZE + len + 1;
        let layout = Layout::from_size_align_unchecked(total, HDR_ALIGN);
        dealloc(base, layout);
    }
}

#[no_mangle]
pub unsafe extern "C" fn vzjson_doc_free(doc: *mut VzDoc) {
    if doc.is_null() {
        return;
    }
    // SAFETY: `doc` was allocated via `Box::into_raw(Box::new(VzDoc(...)))` and is non-null.
    unsafe {
        drop(Box::from_raw(doc));
    }
}

#[no_mangle]
pub unsafe extern "C" fn vzjson_mut_doc_free(doc: *mut VzMutDoc) {
    if doc.is_null() {
        return;
    }
    // SAFETY: `doc` was allocated via `Box::into_raw(Box::new(VzMutDoc(...)))` and is non-null.
    unsafe {
        drop(Box::from_raw(doc));
    }
}

#[no_mangle]
pub unsafe extern "C" fn vzjson_read(
    data: *const c_char,
    len: usize,
    flags: u32,
    out_err_code: *mut u32,
    out_err_pos: *mut usize,
) -> *mut VzDoc {
    // SAFETY: Caller guarantees `data` is valid for `len` bytes when `len > 0` and non-null.
    let input = match unsafe { bytes_from_raw(data, len) } {
        Some(s) => s,
        None => {
            if !out_err_code.is_null() {
                // SAFETY: `out_err_code` is non-null and caller-provided for writing a `u32`.
                unsafe { out_err_code.write(ReadErrorCode::InvalidParameter as u32) };
            }
            if !out_err_pos.is_null() {
                // SAFETY: `out_err_pos` is non-null and caller-provided for writing a `usize`.
                unsafe { out_err_pos.write(0) };
            }
            return null_mut();
        }
    };

    match Doc::read(input, ReadFlags(flags)) {
        Ok(doc) => {
            if !out_err_code.is_null() {
                // SAFETY: `out_err_code` is non-null and caller-provided for writing a `u32`.
                unsafe { out_err_code.write(ReadErrorCode::Success as u32) };
            }
            if !out_err_pos.is_null() {
                // SAFETY: `out_err_pos` is non-null and caller-provided for writing a `usize`.
                unsafe { out_err_pos.write(0) };
            }
            Box::into_raw(Box::new(VzDoc(doc)))
        }
        Err(err) => {
            if !out_err_code.is_null() {
                // SAFETY: `out_err_code` is non-null and caller-provided for writing a `u32`.
                unsafe { out_err_code.write(err.code as u32) };
            }
            if !out_err_pos.is_null() {
                // SAFETY: `out_err_pos` is non-null and caller-provided for writing a `usize`.
                unsafe { out_err_pos.write(err.pos) };
            }
            null_mut()
        }
    }
}

#[no_mangle]
pub unsafe extern "C" fn vzjson_write(
    doc: *const VzDoc,
    flags: u32,
    out_len: *mut usize,
) -> *mut c_char {
    if doc.is_null() {
        return null_mut();
    }
    // SAFETY: `doc` is non-null and points to a valid `VzDoc`.
    let doc_ref = unsafe { &(*doc).0 };
    match doc_ref.write_bytes(WriteFlags(flags)) {
        Ok(bytes) => {
            if !out_len.is_null() {
                // SAFETY: `out_len` is non-null and caller-provided for writing a `usize`.
                unsafe { out_len.write(bytes.len()) };
            }
            alloc_c_bytes(&bytes)
        }
        Err(_) => null_mut(),
    }
}

#[no_mangle]
pub unsafe extern "C" fn vzjson_write_buf(
    doc: *const VzDoc,
    flags: u32,
    buf: *mut c_char,
    buf_len: usize,
) -> usize {
    if doc.is_null() || buf.is_null() || buf_len == 0 {
        return 0;
    }
    // SAFETY: `doc` is non-null and points to a valid `VzDoc`.
    let doc_ref = unsafe { &(*doc).0 };
    // SAFETY: `buf` is non-null and caller guarantees it is valid for `buf_len` writable bytes.
    let out_slice = unsafe { slice::from_raw_parts_mut(buf as *mut u8, buf_len) };
    doc_ref.write_buf(out_slice, WriteFlags(flags)).unwrap_or(0)
}

#[no_mangle]
pub unsafe extern "C" fn vzjson_doc_val_count(doc: *const VzDoc) -> usize {
    if doc.is_null() {
        return 0;
    }
    // SAFETY: `doc` is non-null and points to a valid `VzDoc`.
    unsafe { (*doc).0.val_count() }
}

#[no_mangle]
pub unsafe extern "C" fn vzjson_doc_ptr_idx(
    doc: *const VzDoc,
    ptr: *const c_char,
    ptr_len: usize,
    out_idx: *mut usize,
) -> bool {
    if doc.is_null() || out_idx.is_null() {
        return false;
    }
    // SAFETY: Caller guarantees `ptr` is valid for `ptr_len` bytes when `ptr_len > 0` and non-null.
    let ptr_bytes = match unsafe { bytes_from_raw(ptr, ptr_len) } {
        Some(s) => s,
        None => return false,
    };
    // SAFETY: `doc` is non-null and points to a valid `VzDoc`.
    let doc_ref = unsafe { &(*doc).0 };
    match doc_ref.ptr_n(ptr_bytes) {
        Ok(val) => {
            // SAFETY: `out_idx` is non-null and caller-provided for writing a `usize`.
            unsafe { out_idx.write(val.idx()) };
            true
        }
        Err(_) => false,
    }
}

#[no_mangle]
pub unsafe extern "C" fn vzjson_doc_ptr_write(
    doc: *const VzDoc,
    ptr: *const c_char,
    ptr_len: usize,
    write_flags: u32,
    out_len: *mut usize,
) -> *mut c_char {
    if doc.is_null() {
        return null_mut();
    }
    // SAFETY: Caller guarantees `ptr` is valid for `ptr_len` bytes when `ptr_len > 0` and non-null.
    let ptr_bytes = match unsafe { bytes_from_raw(ptr, ptr_len) } {
        Some(s) => s,
        None => return null_mut(),
    };
    // SAFETY: `doc` is non-null and points to a valid `VzDoc`.
    let doc_ref = unsafe { &(*doc).0 };
    let val = match doc_ref.ptr_n(ptr_bytes) {
        Ok(v) => v,
        Err(_) => return null_mut(),
    };
    match val.write_bytes(WriteFlags(write_flags)) {
        Ok(bytes) => {
            if !out_len.is_null() {
                // SAFETY: `out_len` is non-null and caller-provided for writing a `usize`.
                unsafe { out_len.write(bytes.len()) };
            }
            alloc_c_bytes(&bytes)
        }
        Err(_) => null_mut(),
    }
}

#[no_mangle]
pub unsafe extern "C" fn vzjson_val_type(doc: *const VzDoc, idx: usize) -> u8 {
    if doc.is_null() {
        return 0;
    }
    // SAFETY: `doc` is non-null and points to a valid `VzDoc`.
    let doc_ref = unsafe { &(*doc).0 };
    doc_ref
        .raw_vals()
        .get(idx)
        .map_or(0, |v| v.get_type() as u8)
}

#[no_mangle]
pub unsafe extern "C" fn vzjson_val_subtype(doc: *const VzDoc, idx: usize) -> u8 {
    if doc.is_null() {
        return 0;
    }
    // SAFETY: `doc` is non-null and points to a valid `VzDoc`.
    let doc_ref = unsafe { &(*doc).0 };
    doc_ref
        .raw_vals()
        .get(idx)
        .map_or(0, |v| (v.tag as u8) & SUBTYPE_MASK)
}

#[no_mangle]
pub unsafe extern "C" fn vzjson_val_get_bool(
    doc: *const VzDoc,
    idx: usize,
    out: *mut bool,
) -> bool {
    if doc.is_null() || out.is_null() {
        return false;
    }
    // SAFETY: `doc` is non-null and points to a valid `VzDoc`.
    let doc_ref = unsafe { &(*doc).0 };
    let Some(v) = doc_ref.raw_vals().get(idx) else {
        return false;
    };
    if v.get_type() != Type::Bool {
        return false;
    }
    let val = ((v.tag as u8) & SUBTYPE_MASK) != 0;
    // SAFETY: `out` is non-null and caller-provided for writing a `bool`.
    unsafe { out.write(val) };
    true
}

#[no_mangle]
pub unsafe extern "C" fn vzjson_val_get_u64(
    doc: *const VzDoc,
    idx: usize,
    out: *mut u64,
) -> bool {
    if doc.is_null() || out.is_null() {
        return false;
    }
    // SAFETY: `doc` is non-null and points to a valid `VzDoc`.
    let doc_ref = unsafe { &(*doc).0 };
    let Some(val) = doc_ref.raw_vals().get(idx).and_then(|v| v.as_u64()) else {
        return false;
    };
    // SAFETY: `out` is non-null and caller-provided for writing a `u64`.
    unsafe { out.write(val) };
    true
}

#[no_mangle]
pub unsafe extern "C" fn vzjson_val_get_i64(
    doc: *const VzDoc,
    idx: usize,
    out: *mut i64,
) -> bool {
    if doc.is_null() || out.is_null() {
        return false;
    }
    // SAFETY: `doc` is non-null and points to a valid `VzDoc`.
    let doc_ref = unsafe { &(*doc).0 };
    let Some(val) = doc_ref.raw_vals().get(idx).and_then(|v| v.as_i64()) else {
        return false;
    };
    // SAFETY: `out` is non-null and caller-provided for writing an `i64`.
    unsafe { out.write(val) };
    true
}

#[no_mangle]
pub unsafe extern "C" fn vzjson_val_get_f64(
    doc: *const VzDoc,
    idx: usize,
    out: *mut f64,
) -> bool {
    if doc.is_null() || out.is_null() {
        return false;
    }
    // SAFETY: `doc` is non-null and points to a valid `VzDoc`.
    let doc_ref = unsafe { &(*doc).0 };
    let Some(val) = doc_ref.raw_vals().get(idx).and_then(|v| v.as_f64()) else {
        return false;
    };
    // SAFETY: `out` is non-null and caller-provided for writing an `f64`.
    unsafe { out.write(val) };
    true
}

#[no_mangle]
pub unsafe extern "C" fn vzjson_val_get_str(
    doc: *const VzDoc,
    idx: usize,
    out_len: *mut usize,
) -> *const c_char {
    if doc.is_null() {
        return null();
    }
    // SAFETY: `doc` is non-null and points to a valid `VzDoc`.
    let doc_ref = unsafe { &(*doc).0 };
    let Some(vref) = find_val_ref(doc_ref, idx) else {
        return null();
    };
    let bytes = match vref.get_type() {
        Type::Str => vref.as_bytes(),
        Type::Raw => vref.as_raw_bytes(),
        _ => None,
    };
    let Some(s) = bytes else {
        return null();
    };
    if !out_len.is_null() {
        // SAFETY: `out_len` is non-null and caller-provided for writing a `usize`.
        unsafe { out_len.write(s.len()) };
    }
    s.as_ptr() as *const c_char
}

#[no_mangle]
pub unsafe extern "C" fn vzjson_val_len(doc: *const VzDoc, idx: usize) -> usize {
    if doc.is_null() {
        return 0;
    }
    // SAFETY: `doc` is non-null and points to a valid `VzDoc`.
    let doc_ref = unsafe { &(*doc).0 };
    doc_ref
        .raw_vals()
        .get(idx)
        .map_or(0, |v| (v.tag >> TAG_BIT) as usize)
}

#[no_mangle]
pub unsafe extern "C" fn vzjson_val_next_sibling(doc: *const VzDoc, idx: usize) -> usize {
    if doc.is_null() {
        return 0;
    }
    // SAFETY: `doc` is non-null and points to a valid `VzDoc`.
    let doc_ref = unsafe { &(*doc).0 };
    let vals = doc_ref.raw_vals();
    if idx >= vals.len() {
        return vals.len();
    }
    val_next_idx(vals, idx)
}

#[no_mangle]
pub unsafe extern "C" fn vzjson_arr_get_idx(
    doc: *const VzDoc,
    arr_idx: usize,
    elem_pos: usize,
    out_idx: *mut usize,
) -> bool {
    if doc.is_null() || out_idx.is_null() {
        return false;
    }
    // SAFETY: `doc` is non-null and points to a valid `VzDoc`.
    let doc_ref = unsafe { &(*doc).0 };
    let Some(arr) = find_val_ref(doc_ref, arr_idx) else {
        return false;
    };
    let Some(elem) = arr.get_idx(elem_pos) else {
        return false;
    };
    // SAFETY: `out_idx` is non-null and caller-provided for writing a `usize`.
    unsafe { out_idx.write(elem.idx()) };
    true
}

#[no_mangle]
pub unsafe extern "C" fn vzjson_obj_get_idx(
    doc: *const VzDoc,
    obj_idx: usize,
    key: *const c_char,
    key_len: usize,
    out_idx: *mut usize,
) -> bool {
    if doc.is_null() || out_idx.is_null() {
        return false;
    }
    // SAFETY: Caller guarantees `key` is valid for `key_len` bytes when `key_len > 0` and non-null.
    let key_bytes = match unsafe { bytes_from_raw(key, key_len) } {
        Some(s) => s,
        None => return false,
    };
    // SAFETY: `doc` is non-null and points to a valid `VzDoc`.
    let doc_ref = unsafe { &(*doc).0 };
    let Some(obj) = find_val_ref(doc_ref, obj_idx) else {
        return false;
    };
    let Some(val) = obj.get_n(key_bytes) else {
        return false;
    };
    // SAFETY: `out_idx` is non-null and caller-provided for writing a `usize`.
    unsafe { out_idx.write(val.idx()) };
    true
}

#[no_mangle]
pub extern "C" fn vzjson_mut_doc_new() -> *mut VzMutDoc {
    Box::into_raw(Box::new(VzMutDoc(MutDoc::new())))
}

#[no_mangle]
pub unsafe extern "C" fn vzjson_doc_to_mut(doc: *const VzDoc) -> *mut VzMutDoc {
    if doc.is_null() {
        return null_mut();
    }
    // SAFETY: `doc` is non-null and points to a valid `VzDoc`.
    let doc_ref = unsafe { &(*doc).0 };
    Box::into_raw(Box::new(VzMutDoc(doc_ref.to_mut())))
}

#[no_mangle]
pub unsafe extern "C" fn vzjson_mut_doc_to_doc(mdoc: *const VzMutDoc) -> *mut VzDoc {
    if mdoc.is_null() {
        return null_mut();
    }
    // SAFETY: `mdoc` is non-null and points to a valid `VzMutDoc`.
    let mdoc_ref = unsafe { &(*mdoc).0 };
    Box::into_raw(Box::new(VzDoc(mdoc_ref.to_doc())))
}

#[no_mangle]
pub unsafe extern "C" fn vzjson_mut_write(
    mdoc: *const VzMutDoc,
    flags: u32,
    out_len: *mut usize,
) -> *mut c_char {
    if mdoc.is_null() {
        return null_mut();
    }
    // SAFETY: `mdoc` is non-null and points to a valid `VzMutDoc`.
    let mdoc_ref = unsafe { &(*mdoc).0 };
    match mdoc_ref.write_bytes(WriteFlags(flags)) {
        Ok(bytes) => {
            if !out_len.is_null() {
                // SAFETY: `out_len` is non-null and caller-provided for writing a `usize`.
                unsafe { out_len.write(bytes.len()) };
            }
            alloc_c_bytes(&bytes)
        }
        Err(_) => null_mut(),
    }
}

#[no_mangle]
pub unsafe extern "C" fn vzjson_mut_patch(
    target: *mut VzMutDoc,
    patch_doc: *const VzDoc,
) -> bool {
    if target.is_null() || patch_doc.is_null() {
        return false;
    }
    // SAFETY: `target` is non-null and points to an exclusively-owned `VzMutDoc`.
    let target_ref = unsafe { &mut (*target).0 };
    // SAFETY: `patch_doc` is non-null and points to a valid `VzDoc`.
    let patch_ref = unsafe { &(*patch_doc).0 };
    target_ref.patch(patch_ref).is_ok()
}

#[no_mangle]
pub unsafe extern "C" fn vzjson_mut_merge_patch(
    target: *mut VzMutDoc,
    patch_doc: *const VzDoc,
) -> bool {
    if target.is_null() || patch_doc.is_null() {
        return false;
    }
    // SAFETY: `target` is non-null and points to an exclusively-owned `VzMutDoc`.
    let target_ref = unsafe { &mut (*target).0 };
    // SAFETY: `patch_doc` is non-null and points to a valid `VzDoc`.
    let patch_ref = unsafe { &(*patch_doc).0 };
    let Some(root) = patch_ref.root() else {
        return false;
    };
    target_ref.merge_patch(&root)
}

#[no_mangle]
pub unsafe extern "C" fn vzjson_mut_ptr_set_json(
    mdoc: *mut VzMutDoc,
    ptr: *const c_char,
    ptr_len: usize,
    val_json: *const c_char,
    val_len: usize,
    read_flags: u32,
) -> bool {
    if mdoc.is_null() {
        return false;
    }
    // SAFETY: Caller guarantees `ptr` is valid for `ptr_len` bytes when `ptr_len > 0` and non-null.
    let ptr_bytes = match unsafe { bytes_from_raw(ptr, ptr_len) } {
        Some(s) => s,
        None => return false,
    };
    // SAFETY: Caller guarantees `val_json` is valid for `val_len` bytes when `val_len > 0` and non-null.
    let val_bytes = match unsafe { bytes_from_raw(val_json, val_len) } {
        Some(s) => s,
        None => return false,
    };
    let parsed = match Doc::read(val_bytes, ReadFlags(read_flags)) {
        Ok(d) => d,
        Err(_) => return false,
    };
    let Some(root) = parsed.root() else {
        return false;
    };
    // SAFETY: `mdoc` is non-null and points to an exclusively-owned `VzMutDoc`.
    let mdoc_ref = unsafe { &mut (*mdoc).0 };
    let val_id = mdoc_ref.copy_from_val(&root);
    mdoc_ref.ptr_set_n(ptr_bytes, val_id).is_ok()
}

#[no_mangle]
pub unsafe extern "C" fn vzjson_mut_ptr_remove(
    mdoc: *mut VzMutDoc,
    ptr: *const c_char,
    ptr_len: usize,
) -> bool {
    if mdoc.is_null() {
        return false;
    }
    // SAFETY: Caller guarantees `ptr` is valid for `ptr_len` bytes when `ptr_len > 0` and non-null.
    let ptr_bytes = match unsafe { bytes_from_raw(ptr, ptr_len) } {
        Some(s) => s,
        None => return false,
    };
    // SAFETY: `mdoc` is non-null and points to an exclusively-owned `VzMutDoc`.
    let mdoc_ref = unsafe { &mut (*mdoc).0 };
    mdoc_ref.ptr_remove_n(ptr_bytes).is_ok()
}
