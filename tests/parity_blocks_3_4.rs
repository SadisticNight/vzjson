use vzjson::{
    json_mut_merge_patch, json_mut_patch, read_number_str, write_number_buf, Doc, MutDoc,
    PtrErrorCode, ReadFlags, Val, WriteErrorCode, WriteFlags,
};

fn parse_mut(json: &str) -> MutDoc {
    Doc::read_str(json, ReadFlags::NOFLAG).unwrap().to_mut()
}

fn temp_json_path(name: &str) -> std::path::PathBuf {
    std::env::temp_dir().join(format!(
        "vzjson_parity_3_4_{}_{}.json",
        std::process::id(),
        name
    ))
}

// ============================================================================
// 1. PtrCtx and O(1) Context Mutations
// ============================================================================

#[test]
fn test_ptr_ctx_get_and_append() {
    let mut doc = parse_mut(r#"{"arr":[1,2],"obj":{"a":10},"scalar":42}"#);
    let root = doc.root().unwrap();

    // Root context via ptr_get_doc_ctx and ptr_get_ctx
    let root_ctx = doc.ptr_get_doc_ctx("").unwrap();
    let root_ctx2 = doc.ptr_get_ctx(root, "").unwrap();
    let k_extra = doc.str("extra");
    let v_extra = doc.uint(7);
    assert!(doc.ptr_ctx_append(&root_ctx, Some(k_extra), v_extra));
    let mut tmp_doc = parse_mut(r#"{"a":1}"#);
    let tmp_root_ctx = tmp_doc.ptr_get_doc_ctx("").unwrap();
    let k_tmp = tmp_doc.str("b");
    let v_tmp = tmp_doc.uint(2);
    assert!(tmp_doc.ptr_ctx_append(&tmp_root_ctx, Some(k_tmp), v_tmp));
    assert_eq!(tmp_doc.write(WriteFlags::NOFLAG).unwrap(), r#"{"a":1,"b":2}"#);
    let _ = root_ctx2;

    // Append to array with key: None
    let arr_ctx = doc.ptr_get_doc_ctx("/arr").unwrap();
    let v3 = doc.uint(3);
    assert!(doc.ptr_ctx_append(&arr_ctx, None, v3));
    // Mismatch: append to array with key: Some(_)
    let bad_k = doc.str("k");
    let v4 = doc.uint(4);
    assert!(!doc.ptr_ctx_append(&arr_ctx, Some(bad_k), v4));

    // Append to object with key: Some(k)
    let obj_ctx = doc.ptr_get_ctx(root, "/obj").unwrap();
    let kb = doc.str("b");
    let vb = doc.uint(20);
    assert!(doc.ptr_ctx_append(&obj_ctx, Some(kb), vb));
    // Mismatch: append to object with key: None
    let v99 = doc.uint(99);
    assert!(!doc.ptr_ctx_append(&obj_ctx, None, v99));
    // Mismatch: append to object with non-string key
    let int_k = doc.uint(1);
    let v100 = doc.uint(100);
    assert!(!doc.ptr_ctx_append(&obj_ctx, Some(int_k), v100));

    // Mismatch: append to scalar
    let scalar_ctx = doc.ptr_get_doc_ctx("/scalar").unwrap();
    let v5 = doc.uint(5);
    assert!(!doc.ptr_ctx_append(&scalar_ctx, None, v5));

    assert_eq!(
        doc.write(WriteFlags::NOFLAG).unwrap(),
        r#"{"arr":[1,2,3],"obj":{"a":10,"b":20},"scalar":42,"extra":7}"#
    );

    // Error cases
    let err = doc.ptr_get_doc_ctx("/missing").unwrap_err();
    assert_eq!(err.code, PtrErrorCode::Resolve);
    let err_syntax = doc.ptr_get_doc_ctx("no_leading_slash").unwrap_err();
    assert_eq!(err_syntax.code, PtrErrorCode::Syntax);

    let empty_doc = MutDoc::new();
    let err_empty = empty_doc.ptr_get_doc_ctx("").unwrap_err();
    assert_eq!(err_empty.code, PtrErrorCode::Null);
}

#[test]
fn test_ptr_ctx_replace_root_single_first_middle_last() {
    // Replace root
    {
        let mut doc = parse_mut(r#"{"a":1}"#);
        let mut ctx = doc.ptr_get_doc_ctx("").unwrap();
        let new_root = doc.uint(999);
        let old_root = doc.ptr_ctx_replace(&mut ctx, new_root).unwrap();
        assert_eq!(doc.len(old_root), 1);
        assert_eq!(doc.write(WriteFlags::NOFLAG).unwrap(), "999");

        // ctx was updated to new_root, so replacing again works
        let newer_root = doc.str("done");
        let prev = doc.ptr_ctx_replace(&mut ctx, newer_root).unwrap();
        assert_eq!(prev, new_root);
        assert_eq!(doc.write(WriteFlags::NOFLAG).unwrap(), r#""done""#);
    }

    // Replace single-element array and single-element object
    {
        let mut doc = parse_mut(r#"{"a":[10],"o":{"k":1}}"#);
        let mut a_ctx = doc.ptr_get_doc_ctx("/a/0").unwrap();
        let new_a = doc.uint(11);
        let old_a = doc.ptr_ctx_replace(&mut a_ctx, new_a).unwrap();
        assert_eq!(doc.as_u64(old_a), Some(10));

        let mut o_ctx = doc.ptr_get_doc_ctx("/o/k").unwrap();
        let new_o = doc.uint(2);
        let old_o = doc.ptr_ctx_replace(&mut o_ctx, new_o).unwrap();
        assert_eq!(doc.as_u64(old_o), Some(1));

        assert_eq!(
            doc.write(WriteFlags::NOFLAG).unwrap(),
            r#"{"a":[11],"o":{"k":2}}"#
        );
    }

    // Replace first, middle, last in array and object
    {
        let mut doc = parse_mut(r#"{"arr":[1,2,3],"obj":{"x":1,"y":2,"z":3}}"#);

        let mut a0 = doc.ptr_get_doc_ctx("/arr/0").unwrap();
        let mut a1 = doc.ptr_get_doc_ctx("/arr/1").unwrap();
        let mut a2 = doc.ptr_get_doc_ctx("/arr/2").unwrap();
        let v10 = doc.uint(10);
        let v20 = doc.uint(20);
        let v30 = doc.uint(30);
        let old_a0 = doc.ptr_ctx_replace(&mut a0, v10).unwrap();
        assert_eq!(doc.as_u64(old_a0), Some(1));
        let old_a1 = doc.ptr_ctx_replace(&mut a1, v20).unwrap();
        assert_eq!(doc.as_u64(old_a1), Some(2));
        let old_a2 = doc.ptr_ctx_replace(&mut a2, v30).unwrap();
        assert_eq!(doc.as_u64(old_a2), Some(3));

        let mut ox = doc.ptr_get_doc_ctx("/obj/x").unwrap();
        let mut oy = doc.ptr_get_doc_ctx("/obj/y").unwrap();
        let mut oz = doc.ptr_get_doc_ctx("/obj/z").unwrap();
        let vx = doc.str("X");
        let vy = doc.str("Y");
        let vz = doc.str("Z");
        let old_ox = doc.ptr_ctx_replace(&mut ox, vx).unwrap();
        assert_eq!(doc.as_u64(old_ox), Some(1));
        let old_oy = doc.ptr_ctx_replace(&mut oy, vy).unwrap();
        assert_eq!(doc.as_u64(old_oy), Some(2));
        let old_oz = doc.ptr_ctx_replace(&mut oz, vz).unwrap();
        assert_eq!(doc.as_u64(old_oz), Some(3));

        assert_eq!(
            doc.write(WriteFlags::NOFLAG).unwrap(),
            r#"{"arr":[10,20,30],"obj":{"x":"X","y":"Y","z":"Z"}}"#
        );
    }
}

#[test]
fn test_ptr_ctx_remove_root_single_first_middle_last() {
    // Remove root
    {
        let mut doc = parse_mut(r#"[1,2,3]"#);
        let ctx = doc.ptr_get_doc_ctx("").unwrap();
        let old = doc.ptr_ctx_remove(&ctx).unwrap();
        assert_eq!(doc.len(old), 3);
        assert_eq!(doc.root(), None);
    }

    // Remove single-element array and object
    {
        let mut doc = parse_mut(r#"{"a":[1],"o":{"k":2}}"#);
        let a_ctx = doc.ptr_get_doc_ctx("/a/0").unwrap();
        let o_ctx = doc.ptr_get_doc_ctx("/o/k").unwrap();
        let rem_a = doc.ptr_ctx_remove(&a_ctx).unwrap();
        assert_eq!(doc.as_u64(rem_a), Some(1));
        let rem_o = doc.ptr_ctx_remove(&o_ctx).unwrap();
        assert_eq!(doc.as_u64(rem_o), Some(2));
        assert_eq!(
            doc.write(WriteFlags::NOFLAG).unwrap(),
            r#"{"a":[],"o":{}}"#
        );
    }

    // Remove middle, last, first from array and object
    {
        let mut doc = parse_mut(r#"{"arr":[1,2,3],"obj":{"a":1,"b":2,"c":3}}"#);

        // Remove middle (index 1)
        let a_mid = doc.ptr_get_doc_ctx("/arr/1").unwrap();
        let rem_a_mid = doc.ptr_ctx_remove(&a_mid).unwrap();
        assert_eq!(doc.as_u64(rem_a_mid), Some(2));
        assert_eq!(
            doc.write(WriteFlags::NOFLAG).unwrap(),
            r#"{"arr":[1,3],"obj":{"a":1,"b":2,"c":3}}"#
        );

        // Remove last (index 1 now)
        let a_last = doc.ptr_get_doc_ctx("/arr/1").unwrap();
        let rem_a_last = doc.ptr_ctx_remove(&a_last).unwrap();
        assert_eq!(doc.as_u64(rem_a_last), Some(3));
        assert_eq!(
            doc.write(WriteFlags::NOFLAG).unwrap(),
            r#"{"arr":[1],"obj":{"a":1,"b":2,"c":3}}"#
        );

        // Remove first (index 0)
        let a_first = doc.ptr_get_doc_ctx("/arr/0").unwrap();
        let rem_a_first = doc.ptr_ctx_remove(&a_first).unwrap();
        assert_eq!(doc.as_u64(rem_a_first), Some(1));

        // Object: remove middle, last, first
        let o_mid = doc.ptr_get_doc_ctx("/obj/b").unwrap();
        let rem_o_mid = doc.ptr_ctx_remove(&o_mid).unwrap();
        assert_eq!(doc.as_u64(rem_o_mid), Some(2));
        let o_last = doc.ptr_get_doc_ctx("/obj/c").unwrap();
        let rem_o_last = doc.ptr_ctx_remove(&o_last).unwrap();
        assert_eq!(doc.as_u64(rem_o_last), Some(3));
        let o_first = doc.ptr_get_doc_ctx("/obj/a").unwrap();
        let rem_o_first = doc.ptr_ctx_remove(&o_first).unwrap();
        assert_eq!(doc.as_u64(rem_o_first), Some(1));

        assert_eq!(
            doc.write(WriteFlags::NOFLAG).unwrap(),
            r#"{"arr":[],"obj":{}}"#
        );
    }
}

// ============================================================================
// 2. Relative MutValId JSON Pointer Operations (*_from)
// ============================================================================

#[test]
fn test_ptr_from_sub_object_and_sub_array() {
    let mut doc = parse_mut(r#"{"sub":{"x":1,"y":2},"arr":[10,20,30]}"#);
    let root = doc.root().unwrap();
    let sub = doc.ptr_get_from(root, "/sub").unwrap();
    let arr = doc.ptr_get_from(root, "/arr").unwrap();

    // ptr_get_from relative to sub-object and sub-array
    assert_eq!(doc.as_u64(doc.ptr_get_from(sub, "/x").unwrap()), Some(1));
    assert_eq!(doc.as_u64(doc.ptr_get_from(sub, "").unwrap()), None);
    assert_eq!(doc.ptr_get_from(sub, "").unwrap(), sub);
    assert_eq!(doc.as_u64(doc.ptr_get_from(arr, "/1").unwrap()), Some(20));

    // ptr_set_from on sub-object (new key & existing key)
    let v3 = doc.uint(3);
    assert_eq!(doc.ptr_set_from(sub, "/z", v3).unwrap(), None);
    let v100 = doc.uint(100);
    let old_x = doc.ptr_set_from(sub, "/x", v100).unwrap().unwrap();
    assert_eq!(doc.as_u64(old_x), Some(1));

    // ptr_set_from with /- on sub-array
    let v40 = doc.uint(40);
    assert_eq!(doc.ptr_set_from(arr, "/-", v40).unwrap(), None);

    // ptr_add_from on sub-array (insert at index 1 and append with /-)
    let v15 = doc.uint(15);
    doc.ptr_add_from(arr, "/1", v15).unwrap();
    let v50 = doc.uint(50);
    doc.ptr_add_from(arr, "/-", v50).unwrap();

    // ptr_replace_from on sub-object and sub-array
    let v200 = doc.uint(200);
    let old_y = doc.ptr_replace_from(sub, "/y", v200).unwrap();
    assert_eq!(doc.as_u64(old_y), Some(2));

    let v11 = doc.uint(11);
    let old_a0 = doc.ptr_replace_from(arr, "/0", v11).unwrap();
    assert_eq!(doc.as_u64(old_a0), Some(10));

    // ptr_remove_from on sub-object and sub-array
    let rem_z = doc.ptr_remove_from(sub, "/z").unwrap();
    assert_eq!(doc.as_u64(rem_z), Some(3));
    let rem_a1 = doc.ptr_remove_from(arr, "/1").unwrap();
    assert_eq!(doc.as_u64(rem_a1), Some(15));

    assert_eq!(
        doc.write(WriteFlags::NOFLAG).unwrap(),
        r#"{"sub":{"x":100,"y":200},"arr":[11,20,30,40,50]}"#
    );
}

#[test]
fn test_ptr_from_empty_pointer_root_vs_non_root() {
    let mut doc = parse_mut(r#"{"sub":{"x":1}}"#);
    let root = doc.root().unwrap();
    let sub = doc.ptr_get_from(root, "/sub").unwrap();

    // Empty pointer "" on non-root must fail for mutating operations
    let v1 = doc.uint(1);
    assert!(doc.ptr_set_from(sub, "", v1).is_err());
    let v2 = doc.uint(2);
    assert!(doc.ptr_add_from(sub, "", v2).is_err());
    let v3 = doc.uint(3);
    assert!(doc.ptr_replace_from(sub, "", v3).is_err());
    assert!(doc.ptr_remove_from(sub, "").is_err());

    // Empty pointer "" on root succeeds for set/replace/remove
    let new_root = doc.arr();
    let old_root = doc.ptr_replace_from(root, "", new_root).unwrap();
    assert_eq!(old_root, root);
    assert_eq!(doc.write(WriteFlags::NOFLAG).unwrap(), "[]");

    let new_root2 = doc.uint(7);
    let old_root2 = doc.ptr_set_from(new_root, "", new_root2).unwrap().unwrap();
    assert_eq!(old_root2, new_root);
    assert_eq!(doc.write(WriteFlags::NOFLAG).unwrap(), "7");

    // Empty pointer "" on root cannot remove root document (matches ptr_remove)
    assert_eq!(
        doc.ptr_remove_from(new_root2, "").unwrap_err().code,
        PtrErrorCode::Resolve
    );
}

// ============================================================================
// 3. MutDoc-to-MutDoc Patch (RFC 6902) & Merge-Patch (RFC 7386)
// ============================================================================

#[test]
fn test_mut_patch_all_ops_and_subroot() {
    let mut target = parse_mut(r#"{"a":"foo","b":[1,2,3],"c":{"x":1}}"#);
    let patch_doc = parse_mut(
        r#"{
            "ops": [
                {"op":"test","path":"/a","value":"foo"},
                {"op":"replace","path":"/a","value":"bar"},
                {"op":"add","path":"/b/1","value":99},
                {"op":"remove","path":"/b/2"},
                {"op":"copy","from":"/c/x","path":"/copied"},
                {"op":"move","from":"/c","path":"/moved"}
            ]
        }"#,
    );
    let ops_root = patch_doc.ptr_get("/ops").unwrap();

    target.mut_patch(&patch_doc, ops_root).unwrap();
    assert_eq!(
        target.write(WriteFlags::NOFLAG).unwrap(),
        r#"{"a":"bar","b":[1,99,3],"copied":1,"moved":{"x":1}}"#
    );

    // Also test free function json_mut_patch with full patch doc root
    let mut target2 = parse_mut(r#"{"k":1}"#);
    let patch2 = parse_mut(r#"[{"op":"add","path":"/m","value":2}]"#);
    let patch2_root = patch2.root().unwrap();
    json_mut_patch(&mut target2, &patch2, patch2_root).unwrap();
    assert_eq!(target2.write(WriteFlags::NOFLAG).unwrap(), r#"{"k":1,"m":2}"#);
}

#[test]
fn test_mut_patch_atomic_rollback_on_test_failure() {
    let mut target = parse_mut(r#"{"a":1,"b":[10,20]}"#);
    let patch_doc = parse_mut(
        r#"[
            {"op":"replace","path":"/a","value":999},
            {"op":"add","path":"/b/-","value":30},
            {"op":"test","path":"/a","value":1}
        ]"#,
    );
    let patch_root = patch_doc.root().unwrap();

    let res = target.mut_patch(&patch_doc, patch_root);
    assert!(res.is_err());

    // Target must remain completely unchanged
    assert_eq!(
        target.write(WriteFlags::NOFLAG).unwrap(),
        r#"{"a":1,"b":[10,20]}"#
    );
}

#[test]
fn test_mut_merge_patch_rfc7386() {
    // Nested objects, null key deletion, replacing scalar/array
    let mut target = parse_mut(
        r#"{"title":"Goodbye!","author":{"givenName":"John","familyName":"Doe"},"tags":["example","sample"],"content":"This will be unchanged"}"#,
    );
    let patch_doc = parse_mut(
        r#"{"title":"Hello!","phoneNumber":"+01-123-456-7890","author":{"familyName":null},"tags":["example"]}"#,
    );
    let patch_root = patch_doc.root().unwrap();
    assert!(target.mut_merge_patch(&patch_doc, patch_root));

    let out = target.write(WriteFlags::NOFLAG).unwrap();
    let parsed = Doc::read_str(&out, ReadFlags::NOFLAG).unwrap();
    let r = parsed.root().unwrap();
    assert_eq!(r.get("title").unwrap().as_str(), Some("Hello!"));
    assert_eq!(
        r.get("phoneNumber").unwrap().as_str(),
        Some("+01-123-456-7890")
    );
    assert_eq!(
        r.get("content").unwrap().as_str(),
        Some("This will be unchanged")
    );
    let author = r.get("author").unwrap();
    assert_eq!(author.get("givenName").unwrap().as_str(), Some("John"));
    assert!(author.get("familyName").is_none());
    let tags = r.get("tags").unwrap();
    assert_eq!(tags.len(), 1);
    assert_eq!(tags.get_idx(0).unwrap().as_str(), Some("example"));

    // Non-object patch replaces root via free function json_mut_merge_patch
    let mut target2 = parse_mut(r#"{"a":1,"b":2}"#);
    let patch2 = parse_mut(r#"{"sub":[1,2,3]}"#);
    let patch2_sub = patch2.ptr_get("/sub").unwrap();
    assert!(json_mut_merge_patch(&mut target2, &patch2, patch2_sub));
    assert_eq!(target2.write(WriteFlags::NOFLAG).unwrap(), "[1,2,3]");
}

// ============================================================================
// 4. Zero-allocation write_buf
// ============================================================================

#[test]
fn test_write_buf_doc_valref_mutdoc_and_mutval() {
    let json = r#"{"a":1,"b":[true,"hi"]}"#;
    let doc = Doc::read_str(json, ReadFlags::NOFLAG).unwrap();
    let mdoc = doc.to_mut();

    // Doc::write_buf exact size and 1-byte-too-small
    let expected = doc.write(WriteFlags::NOFLAG).unwrap();
    let mut exact = vec![0u8; expected.len()];
    let n = doc.write_buf(&mut exact, WriteFlags::NOFLAG).unwrap();
    assert_eq!(n, expected.len());
    assert_eq!(std::str::from_utf8(&exact[..n]).unwrap(), expected);

    let mut short = vec![0u8; expected.len() - 1];
    let err = doc.write_buf(&mut short, WriteFlags::NOFLAG).unwrap_err();
    assert_eq!(err.code, WriteErrorCode::MemoryAllocation);

    // ValRef::write_buf
    let b_ref = doc.root().unwrap().get("b").unwrap();
    let b_expected = b_ref.write(WriteFlags::NOFLAG).unwrap();
    let mut b_buf = vec![0u8; b_expected.len()];
    let bn = b_ref.write_buf(&mut b_buf, WriteFlags::NOFLAG).unwrap();
    assert_eq!(bn, b_expected.len());
    assert_eq!(std::str::from_utf8(&b_buf[..bn]).unwrap(), b_expected);
    let mut b_short = vec![0u8; b_expected.len() - 1];
    assert_eq!(
        b_ref.write_buf(&mut b_short, WriteFlags::NOFLAG).unwrap_err().code,
        WriteErrorCode::MemoryAllocation
    );

    // MutDoc::write_buf
    let mut m_buf = vec![0u8; expected.len()];
    let mn = mdoc.write_buf(&mut m_buf, WriteFlags::NOFLAG).unwrap();
    assert_eq!(mn, expected.len());
    assert_eq!(std::str::from_utf8(&m_buf[..mn]).unwrap(), expected);
    let mut m_short = vec![0u8; expected.len() - 1];
    assert_eq!(
        mdoc.write_buf(&mut m_short, WriteFlags::NOFLAG).unwrap_err().code,
        WriteErrorCode::MemoryAllocation
    );

    // MutDoc::write_val_buf with PRETTY | NEWLINE_AT_END
    let flags = WriteFlags::PRETTY | WriteFlags::NEWLINE_AT_END;
    let m_b = mdoc.ptr_get("/b").unwrap();
    let mv_expected = mdoc.write_val(m_b, flags).unwrap();
    let mut mv_buf = vec![0u8; mv_expected.len()];
    let mvn = mdoc.write_val_buf(m_b, &mut mv_buf, flags).unwrap();
    assert_eq!(mvn, mv_expected.len());
    assert_eq!(std::str::from_utf8(&mv_buf[..mvn]).unwrap(), mv_expected);
    let mut mv_short = vec![0u8; mv_expected.len() - 1];
    assert_eq!(
        mdoc.write_val_buf(m_b, &mut mv_short, flags).unwrap_err().code,
        WriteErrorCode::MemoryAllocation
    );
}

#[test]
fn test_write_buf_per_node_fp_flags() {
    let mut doc = Doc::read_str(r#"[3.14159,0.1]"#, ReadFlags::NOFLAG).unwrap();
    let idx0 = doc.root().unwrap().get_idx(0).unwrap().idx();
    let idx1 = doc.root().unwrap().get_idx(1).unwrap().idx();
    assert!(doc.set_fp_to_fixed(idx0, 2));
    assert!(doc.set_fp_to_float(idx1, true));

    let expected = "[3.14,0.1]";
    let mut buf = vec![0u8; expected.len()];
    let n = doc.write_buf(&mut buf, WriteFlags::NOFLAG).unwrap();
    assert_eq!(std::str::from_utf8(&buf[..n]).unwrap(), expected);

    // MutDoc per-node fp_to_fixed / fp_to_float
    let mut mdoc = parse_mut(r#"[3.14159,0.1]"#);
    let m0 = mdoc.ptr_get("/0").unwrap();
    let m1 = mdoc.ptr_get("/1").unwrap();
    assert!(mdoc.set_fp_to_fixed(m0, 2));
    assert!(mdoc.set_fp_to_float(m1, true));

    let mut mbuf = vec![0u8; expected.len()];
    let mn = mdoc.write_buf(&mut mbuf, WriteFlags::NOFLAG).unwrap();
    assert_eq!(std::str::from_utf8(&mbuf[..mn]).unwrap(), expected);
}

#[test]
fn test_write_number_buf_val_and_mutdoc() {
    // Standalone Val
    for s in ["0", "42", "-12345", "3.14"] {
        let (v, _) = read_number_str(s, ReadFlags::NOFLAG).unwrap();
        let mut exact = vec![0u8; s.len()];
        let n = write_number_buf(&v, &mut exact).unwrap();
        assert_eq!(n, s.len());
        assert_eq!(std::str::from_utf8(&exact[..n]).unwrap(), s);

        let mut short = vec![0u8; s.len() - 1];
        assert_eq!(
            write_number_buf(&v, &mut short).unwrap_err().code,
            WriteErrorCode::MemoryAllocation
        );
    }

    // Non-number Val returns InvalidValueType
    let mut buf = [0u8; 32];
    assert_eq!(
        write_number_buf(&Val::empty(), &mut buf).unwrap_err().code,
        WriteErrorCode::InvalidValueType
    );

    // MutDoc::write_number_buf
    let mut mdoc = MutDoc::new();
    let u = mdoc.uint(18446744073709551615);
    let s = mdoc.sint(-9223372036854775808);
    let r = mdoc.real(2.5);
    let n_null = mdoc.null();

    let u_str = "18446744073709551615";
    let mut u_buf = vec![0u8; u_str.len()];
    assert_eq!(mdoc.write_number_buf(u, &mut u_buf).unwrap(), u_str.len());
    assert_eq!(std::str::from_utf8(&u_buf).unwrap(), u_str);
    let mut u_short = vec![0u8; u_str.len() - 1];
    assert_eq!(
        mdoc.write_number_buf(u, &mut u_short).unwrap_err().code,
        WriteErrorCode::MemoryAllocation
    );

    let s_str = "-9223372036854775808";
    let mut s_buf = vec![0u8; s_str.len()];
    assert_eq!(mdoc.write_number_buf(s, &mut s_buf).unwrap(), s_str.len());
    assert_eq!(std::str::from_utf8(&s_buf).unwrap(), s_str);

    let mut r_buf = [0u8; 32];
    let rn = mdoc.write_number_buf(r, &mut r_buf).unwrap();
    assert_eq!(std::str::from_utf8(&r_buf[..rn]).unwrap(), "2.5");

    assert_eq!(
        mdoc.write_number_buf(n_null, &mut r_buf).unwrap_err().code,
        WriteErrorCode::InvalidValueType
    );
}

// ============================================================================
// 5. write_file on Standalone Values
// ============================================================================

#[test]
fn test_write_file_valref_and_mut_val() {
    let doc = Doc::read_str(r#"{"nested":{"x":1,"y":[2,3]}}"#, ReadFlags::NOFLAG).unwrap();
    let val_ref = doc.root().unwrap().get("nested").unwrap();

    let p1 = temp_json_path("valref");
    let flags1 = WriteFlags::NOFLAG;
    val_ref.write_file(&p1, flags1).unwrap();
    let read1 = std::fs::read_to_string(&p1).unwrap();
    let _ = std::fs::remove_file(&p1);
    assert_eq!(read1, val_ref.write(flags1).unwrap());

    let mdoc = doc.to_mut();
    let m_nested = mdoc.ptr_get("/nested").unwrap();
    let p2 = temp_json_path("mutval");
    let flags2 = WriteFlags::PRETTY | WriteFlags::NEWLINE_AT_END;
    mdoc.write_val_file(m_nested, &p2, flags2).unwrap();
    let read2 = std::fs::read_to_string(&p2).unwrap();
    let _ = std::fs::remove_file(&p2);
    assert_eq!(read2, mdoc.write_val(m_nested, flags2).unwrap());
}


// ============================================================================
// 6. ALLOW_UNESCAPED_CTRL, Immutable ObjIter::get/get_n, and JSON Pointer _n
// ============================================================================

#[test]
fn test_allow_unescaped_ctrl_and_json5() {
    let raw_fast = b"\"hello\tworld\x01\"";
    assert!(Doc::read(raw_fast, ReadFlags::NOFLAG).is_err());

    let doc = Doc::read(raw_fast, ReadFlags::ALLOW_UNESCAPED_CTRL).unwrap();
    let root = doc.root().unwrap();
    assert_eq!(root.as_bytes(), Some(b"hello\tworld\x01".as_slice()));
    // Must NOT be tagged NOESC so re-serialization escapes control chars properly
    assert!(!doc.raw_vals()[0].is_str_noesc());
    assert_eq!(
        doc.write(WriteFlags::NOFLAG).unwrap(),
        "\"hello\\tworld\\u0001\""
    );

    // Slow path (contains escape + unescaped control char)
    let raw_slow = b"\"hi\\\"there\n\x02\"";
    assert!(Doc::read(raw_slow, ReadFlags::NOFLAG).is_err());
    let doc_slow = Doc::read(raw_slow, ReadFlags::ALLOW_UNESCAPED_CTRL).unwrap();
    assert_eq!(
        doc_slow.root().unwrap().as_bytes(),
        Some(b"hi\"there\n\x02".as_slice())
    );
    assert_eq!(
        doc_slow.write(WriteFlags::NOFLAG).unwrap(),
        "\"hi\\\"there\\n\\u0002\""
    );

    // JSON5 includes ALLOW_UNESCAPED_CTRL
    let json5_doc = Doc::read(b"{a: 'line1\nline2'}", ReadFlags::JSON5).unwrap();
    assert_eq!(
        json5_doc.root().unwrap().get("a").unwrap().as_str(),
        Some("line1\nline2")
    );
}

#[test]
fn test_immutable_obj_iter_get_and_get_n() {
    let doc = Doc::read_str(r#"{"a":1,"b":2,"c":3,"d":4}"#, ReadFlags::NOFLAG).unwrap();
    let root = doc.root().unwrap();

    let mut it = root.iter_obj();
    assert_eq!(it.get("b").unwrap().as_u64(), Some(2));
    assert_eq!(it.get_n(b"d").unwrap().as_u64(), Some(4));
    // Wrap-around lookup
    assert_eq!(it.get("a").unwrap().as_u64(), Some(1));
    assert_eq!(it.get_n(b"c").unwrap().as_u64(), Some(3));
    assert!(it.get("missing").is_none());

    let empty_doc = Doc::read_str("{}", ReadFlags::NOFLAG).unwrap();
    let mut empty_it = empty_doc.root().unwrap().iter_obj();
    assert!(empty_it.get("a").is_none());
}

#[test]
fn test_json_pointer_byte_slice_n_variants() {
    // Immutable Doc::ptr, Doc::ptr_n, ValRef::ptr_n, ptr_get_val_n (including NUL byte key)
    let doc = Doc::read(br#"{"a\u0000b":{"c":123}}"#, ReadFlags::NOFLAG).unwrap();
    assert_eq!(doc.ptr_n(b"/a\0b/c").unwrap().as_u64(), Some(123));
    let root = doc.root().unwrap();
    assert_eq!(root.ptr_n(b"/a\0b/c").unwrap().as_u64(), Some(123));
    assert_eq!(
        vzjson::ptr_get_val_n(root, b"/a\0b/c").unwrap().as_u64(),
        Some(123)
    );

    // Mutable ptr_*_n and ptr_*_from_n
    let mut mdoc = doc.to_mut();
    let mroot = mdoc.root().unwrap();
    assert_eq!(
        mdoc.as_u64(mdoc.ptr_get_n(b"/a\0b/c").unwrap()),
        Some(123)
    );
    let sub = mdoc.ptr_get_from_n(mroot, b"/a\0b").unwrap();
    let v456 = mdoc.uint(456);
    mdoc.ptr_set_from_n(sub, b"/c", v456).unwrap();
    assert_eq!(
        mdoc.as_u64(mdoc.ptr_get_doc_ctx_n(b"/a\0b/c").unwrap().target),
        Some(456)
    );

    let v789 = mdoc.uint(789);
    mdoc.ptr_add_n(b"/a\0b/d", v789).unwrap();
    assert_eq!(
        mdoc.as_u64(mdoc.ptr_get_n(b"/a\0b/d").unwrap()),
        Some(789)
    );
    let v999 = mdoc.uint(999);
    mdoc.ptr_replace_n(b"/a\0b/d", v999).unwrap();
    let rem_d = mdoc.ptr_remove_n(b"/a\0b/d").unwrap();
    assert_eq!(mdoc.as_u64(rem_d), Some(999));
}
