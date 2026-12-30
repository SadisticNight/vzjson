use vzjson::{
    read_number, read_number_str, write_number, write_number_bytes, write_number_to, Doc, MutDoc,
    ReadFlags, Type, Val, WriteFlags,
};

// ============================================================================
// 1. Standalone Number Reading & Writing
// ============================================================================

#[test]
fn test_read_number_uint_sint_real() {
    let (v, n) = read_number(b"0", ReadFlags::NOFLAG).unwrap();
    assert_eq!(n, 1);
    assert!(v.is_uint());
    assert_eq!(v.as_u64(), Some(0));

    let (v, n) = read_number_str("42", ReadFlags::NOFLAG).unwrap();
    assert_eq!(n, 2);
    assert!(v.is_uint());
    assert_eq!(v.as_u64(), Some(42));

    let (v, n) = read_number_str("18446744073709551615", ReadFlags::NOFLAG).unwrap();
    assert_eq!(n, 20);
    assert!(v.is_uint());
    assert_eq!(v.as_u64(), Some(u64::MAX));

    let (v, n) = read_number_str("-1", ReadFlags::NOFLAG).unwrap();
    assert_eq!(n, 2);
    assert!(v.is_sint());
    assert_eq!(v.as_i64(), Some(-1));

    let (v, n) = read_number_str("-9223372036854775808", ReadFlags::NOFLAG).unwrap();
    assert_eq!(n, 20);
    assert!(v.is_sint());
    assert_eq!(v.as_i64(), Some(i64::MIN));

    let (v, n) = read_number_str("3.14", ReadFlags::NOFLAG).unwrap();
    assert_eq!(n, 4);
    assert!(v.is_real());
    assert_eq!(v.as_f64(), Some(3.14));

    let (v, n) = read_number_str("1e-5", ReadFlags::NOFLAG).unwrap();
    assert_eq!(n, 4);
    assert!(v.is_real());
    assert!((v.as_f64().unwrap() - 1e-5).abs() < 1e-12);

    let (v, n) = read_number_str("-0.0", ReadFlags::NOFLAG).unwrap();
    assert_eq!(n, 4);
    assert!(v.is_real());
    let f = v.as_f64().unwrap();
    assert_eq!(f, 0.0);
    assert!(f.is_sign_negative());
}

#[test]
fn test_read_number_trailing_whitespace_and_errors() {
    let (v, n) = read_number_str("123abc", ReadFlags::NOFLAG).unwrap();
    assert_eq!(n, 3);
    assert_eq!(v.as_u64(), Some(123));

    assert!(read_number_str(" 123", ReadFlags::NOFLAG).is_err());
    assert!(read_number(b"", ReadFlags::NOFLAG).is_err());
    assert!(read_number_str("", ReadFlags::NOFLAG).is_err());
    assert!(read_number_str("abc", ReadFlags::NOFLAG).is_err());
    assert!(read_number_str("true", ReadFlags::NOFLAG).is_err());
}

#[test]
fn test_read_number_flags() {
    // ALLOW_EXT_NUMBER
    assert!(read_number_str("+42", ReadFlags::NOFLAG).is_err());
    assert!(read_number_str(".5", ReadFlags::NOFLAG).is_err());
    // Without ALLOW_EXT_NUMBER, "0x1a" stops after parsing "0" (1 byte consumed)
    let (v_hex_noext, n_hex_noext) = read_number_str("0x1a", ReadFlags::NOFLAG).unwrap();
    assert_eq!(n_hex_noext, 1);
    assert_eq!(v_hex_noext.as_u64(), Some(0));

    let (v, n) = read_number_str("+42", ReadFlags::ALLOW_EXT_NUMBER).unwrap();
    assert_eq!(n, 3);
    assert_eq!(v.as_u64(), Some(42));

    let (v, n) = read_number_str(".5", ReadFlags::ALLOW_EXT_NUMBER).unwrap();
    assert_eq!(n, 2);
    assert_eq!(v.as_f64(), Some(0.5));

    let (v, n) = read_number_str("0x1a", ReadFlags::ALLOW_EXT_NUMBER).unwrap();
    assert_eq!(n, 4);
    assert_eq!(v.as_u64(), Some(0x1a));

    // ALLOW_INF_AND_NAN
    assert!(read_number_str("Infinity", ReadFlags::NOFLAG).is_err());
    assert!(read_number_str("-Infinity", ReadFlags::NOFLAG).is_err());
    assert!(read_number_str("NaN", ReadFlags::NOFLAG).is_err());

    let (v, n) = read_number_str("Infinity", ReadFlags::ALLOW_INF_AND_NAN).unwrap();
    assert_eq!(n, 8);
    let f = v.as_f64().unwrap();
    assert!(f.is_infinite() && f.is_sign_positive());

    let (v, n) = read_number_str("-Infinity", ReadFlags::ALLOW_INF_AND_NAN).unwrap();
    assert_eq!(n, 9);
    let f = v.as_f64().unwrap();
    assert!(f.is_infinite() && f.is_sign_negative());

    let (v, n) = read_number_str("NaN", ReadFlags::ALLOW_INF_AND_NAN).unwrap();
    assert_eq!(n, 3);
    assert!(v.as_f64().unwrap().is_nan());

    // NUMBER_AS_RAW & BIGNUM_AS_RAW
    let (v, n) = read_number_str("12345", ReadFlags::NUMBER_AS_RAW).unwrap();
    assert_eq!(n, 5);
    assert_eq!(v.get_type(), Type::Raw);

    let (v, n) = read_number_str(
        "99999999999999999999999999999",
        ReadFlags::BIGNUM_AS_RAW,
    )
    .unwrap();
    assert_eq!(n, 29);
    assert_eq!(v.get_type(), Type::Raw);
}

#[test]
fn test_write_number_standalone_and_mutdoc() {
    let (u, _) = read_number_str("42", ReadFlags::NOFLAG).unwrap();
    let (s, _) = read_number_str("-42", ReadFlags::NOFLAG).unwrap();
    let (r, _) = read_number_str("3.5", ReadFlags::NOFLAG).unwrap();
    let (nan_v, _) = read_number_str("NaN", ReadFlags::ALLOW_INF_AND_NAN).unwrap();
    let (inf_v, _) = read_number_str("Infinity", ReadFlags::ALLOW_INF_AND_NAN).unwrap();

    assert_eq!(write_number(&u).unwrap(), "42");
    assert_eq!(write_number_bytes(&s).unwrap(), b"-42");
    let mut buf = Vec::new();
    write_number_to(&r, &mut buf).unwrap();
    assert_eq!(buf, b"3.5");

    // NaN / Infinity succeed implicitly in write_number
    assert_eq!(write_number(&nan_v).unwrap(), "NaN");
    assert_eq!(write_number(&inf_v).unwrap(), "Infinity");

    // Per-node fp_to_fixed and fp_to_float on Val
    let (mut fixed_v, _) = read_number_str("3.14159", ReadFlags::NOFLAG).unwrap();
    fixed_v.set_fp_to_fixed(2);
    assert_eq!(write_number(&fixed_v).unwrap(), "3.14");

    let (mut flt_v, _) = read_number_str("0.10000000149011612", ReadFlags::NOFLAG).unwrap();
    flt_v.set_fp_to_float(true);
    assert_eq!(write_number(&flt_v).unwrap(), "0.1");

    // Non-numeric Val returns Err
    assert!(write_number(&Val::empty()).is_err());

    // MutDoc::write_number & MutDoc::write_number_bytes
    let mut mdoc = MutDoc::new();
    let mu = mdoc.uint(99);
    let ms = mdoc.sint(-99);
    let mr = mdoc.real(3.14159);
    mdoc.set_fp_to_fixed(mr, 2);
    let mf = mdoc.float(0.1f32);
    let mnan = mdoc.real(f64::NAN);
    let minf = mdoc.real(f64::INFINITY);
    let mstr = mdoc.str("not a number");
    let mnull = mdoc.null();

    assert_eq!(mdoc.write_number(mu).unwrap(), "99");
    assert_eq!(mdoc.write_number_bytes(ms).unwrap(), b"-99");
    assert_eq!(mdoc.write_number(mr).unwrap(), "3.14");
    assert_eq!(mdoc.write_number(mf).unwrap(), "0.1");
    assert_eq!(mdoc.write_number(mnan).unwrap(), "NaN");
    assert_eq!(mdoc.write_number(minf).unwrap(), "Infinity");
    assert!(mdoc.write_number(mstr).is_err());
    assert!(mdoc.write_number_bytes(mnull).is_err());
}

// ============================================================================
// 2. Per-Node Formatting Flags, Precedence & Preservation
// ============================================================================

#[test]
fn test_val_per_node_flags() {
    let mut doc = Doc::read_str(r#"["hello", 3.14159, 0.10000000149011612]"#, ReadFlags::NOFLAG)
        .unwrap();
    let vals = doc.raw_vals_mut();

    // Index 1 is "hello" (automatically marked NOESC by reader), index 2 is 3.14159, index 3 is 0.10000000149011612
    assert!(vals[1].is_str());
    assert!(vals[1].is_str_noesc());
    assert!(vals[1].set_str_noesc(false));
    assert!(!vals[1].is_str_noesc());
    assert!(vals[1].set_str_noesc(true));
    assert!(vals[1].is_str_noesc());

    assert_eq!(vals[2].fp_fixed_prec(), 0);
    vals[2].set_fp_to_fixed(2);
    assert_eq!(vals[2].fp_fixed_prec(), 2);

    assert!(!vals[3].is_fp_to_float());
    vals[3].set_fp_to_float(true);
    assert!(vals[3].is_fp_to_float());
}

#[test]
fn test_mutdoc_per_node_flags_and_precedence() {
    let mut mdoc = MutDoc::new();
    let obj = mdoc.obj();
    mdoc.set_root(obj);

    let r_node_fixed = mdoc.real(3.14159);
    mdoc.set_fp_to_fixed(r_node_fixed, 2);
    let k1 = mdoc.str("node_fixed");
    mdoc.obj_add(obj, k1, r_node_fixed);

    let r_default = mdoc.real(2.71828);
    let k2 = mdoc.str("default_real");
    mdoc.obj_add(obj, k2, r_default);

    let f_node = mdoc.float(0.1f32);
    let k3 = mdoc.str("flt");
    mdoc.obj_add(obj, k3, f_node);

    let r_to_flt = mdoc.real(0.1f32 as f64);
    mdoc.set_fp_to_float(r_to_flt, true);
    let k4 = mdoc.str("set_flt");
    mdoc.obj_add(obj, k4, r_to_flt);

    let s_noesc = mdoc.str("plain");
    assert!(!mdoc.is_str_noesc(s_noesc));
    mdoc.set_str_noesc(s_noesc, true);
    assert!(mdoc.is_str_noesc(s_noesc));
    let k5 = mdoc.str("s");
    mdoc.obj_add(obj, k5, s_noesc);

    // Mutators: set_float, set_raw, set_rawn, set_strn
    let mut_node = mdoc.null();
    mdoc.set_float(mut_node, 0.25f32);
    assert_eq!(mdoc.write_number(mut_node).unwrap(), "0.25");
    mdoc.set_raw(mut_node, "123");
    assert_eq!(mdoc.raw_bytes(mut_node), Some(b"123".as_slice()));
    mdoc.set_rawn(mut_node, b"456");
    assert_eq!(mdoc.raw_bytes(mut_node), Some(b"456".as_slice()));
    mdoc.set_strn(mut_node, b"abc");
    assert_eq!(mdoc.as_str(mut_node), Some("abc"));

    // Precedence with NOFLAG: node_fixed -> 3.14, flt -> 0.1, set_flt -> 0.1
    let out_noflag = mdoc.write(WriteFlags::NOFLAG).unwrap();
    assert!(out_noflag.contains(r#""node_fixed":3.14,"#));
    assert!(out_noflag.contains(r#""flt":0.1,"#));
    assert!(out_noflag.contains(r#""set_flt":0.1,"#));

    // Precedence with WriteFlags::fp_to_fixed(4): node_fixed still uses 2, default_real uses 4
    let out_fixed4 = mdoc.write(WriteFlags::fp_to_fixed(4)).unwrap();
    assert!(out_fixed4.contains(r#""node_fixed":3.14,"#));
    assert!(out_fixed4.contains(r#""default_real":2.7183,"#));

    // Global WriteFlags::fp_to_fixed(3) applies when node has 0
    let out_fixed3 = mdoc.write(WriteFlags::fp_to_fixed(3)).unwrap();
    assert!(out_fixed3.contains(r#""default_real":2.718,"#));
}

#[test]
fn test_per_node_flags_preservation() {
    let mut mdoc = MutDoc::new();
    let arr = mdoc.arr();
    mdoc.set_root(arr);

    let s = mdoc.str("noesc_str");
    mdoc.set_str_noesc(s, true);
    let r = mdoc.real(3.14159);
    mdoc.set_fp_to_fixed(r, 2);
    let f = mdoc.float(0.1f32);

    mdoc.arr_append(arr, s);
    mdoc.arr_append(arr, r);
    mdoc.arr_append(arr, f);

    // to_doc()
    let doc = mdoc.to_doc();
    assert_eq!(doc.write(WriteFlags::NOFLAG).unwrap(), r#"["noesc_str",3.14,0.1]"#);
    assert!(doc.raw_vals()[1].is_str_noesc());
    assert_eq!(doc.raw_vals()[2].fp_fixed_prec(), 2);
    assert!(doc.raw_vals()[3].is_fp_to_float());

    // to_mut()
    let mdoc2 = doc.to_mut();
    assert_eq!(mdoc2.write(WriteFlags::NOFLAG).unwrap(), r#"["noesc_str",3.14,0.1]"#);
    let root2 = mdoc2.root().unwrap();
    let s2 = mdoc2.arr_get(root2, 0).unwrap();
    assert!(mdoc2.is_str_noesc(s2));

    // copy_from_val()
    let mut mdoc3 = MutDoc::new();
    let copied_from_val = mdoc3.copy_from_val(&doc.root().unwrap());
    mdoc3.set_root(copied_from_val);
    assert_eq!(
        mdoc3.write(WriteFlags::NOFLAG).unwrap(),
        r#"["noesc_str",3.14,0.1]"#
    );
    let s3 = mdoc3.arr_get(copied_from_val, 0).unwrap();
    assert!(mdoc3.is_str_noesc(s3));

    // copy_from_mut()
    let mut mdoc4 = MutDoc::new();
    let copied_from_mut = mdoc4.copy_from_mut(&mdoc, arr);
    mdoc4.set_root(copied_from_mut);
    assert_eq!(
        mdoc4.write(WriteFlags::NOFLAG).unwrap(),
        r#"["noesc_str",3.14,0.1]"#
    );
    let s4 = mdoc4.arr_get(copied_from_mut, 0).unwrap();
    assert!(mdoc4.is_str_noesc(s4));
}

// ============================================================================
// 3. MutDoc Array Helpers
// ============================================================================

#[test]
fn test_mutdoc_arr_remove_first_last_range() {
    let mut mdoc = MutDoc::new();
    let arr = mdoc.arr_with_u64(&[1, 2, 3]);
    mdoc.set_root(arr);

    assert!(mdoc.arr_remove_first(arr).is_some());
    assert_eq!(mdoc.write(WriteFlags::NOFLAG).unwrap(), "[2,3]");

    assert!(mdoc.arr_remove_last(arr).is_some());
    assert_eq!(mdoc.write(WriteFlags::NOFLAG).unwrap(), "[2]");

    assert!(mdoc.arr_remove_last(arr).is_some());
    assert_eq!(mdoc.write(WriteFlags::NOFLAG).unwrap(), "[]");

    // Empty array
    assert!(mdoc.arr_remove_first(arr).is_none());
    assert!(mdoc.arr_remove_last(arr).is_none());
    assert!(mdoc.arr_remove_range(arr, 0, 0));
    assert!(!mdoc.arr_remove_range(arr, 0, 1));

    // Populate [0, 1, 2, 3, 4, 5, 6]
    let arr2 = mdoc.arr_with_u64(&[0, 1, 2, 3, 4, 5, 6]);
    mdoc.set_root(arr2);

    // Out-of-bounds and usize::MAX overflow checks
    assert!(!mdoc.arr_remove_range(arr2, 7, 1));
    assert!(!mdoc.arr_remove_range(arr2, 6, 2));
    assert!(!mdoc.arr_remove_range(arr2, 1, usize::MAX));
    assert!(!mdoc.arr_remove_range(arr2, usize::MAX, 1));

    // Remove start (0, 2) -> [2, 3, 4, 5, 6]
    assert!(mdoc.arr_remove_range(arr2, 0, 2));
    assert_eq!(mdoc.write(WriteFlags::NOFLAG).unwrap(), "[2,3,4,5,6]");

    // Remove middle (1, 2) -> [2, 5, 6]
    assert!(mdoc.arr_remove_range(arr2, 1, 2));
    assert_eq!(mdoc.write(WriteFlags::NOFLAG).unwrap(), "[2,5,6]");

    // Remove end (1, 2) -> [2]
    assert!(mdoc.arr_remove_range(arr2, 1, 2));
    assert_eq!(mdoc.write(WriteFlags::NOFLAG).unwrap(), "[2]");

    // Remove full (0, 1) -> []
    assert!(mdoc.arr_remove_range(arr2, 0, 1));
    assert_eq!(mdoc.write(WriteFlags::NOFLAG).unwrap(), "[]");
}

#[test]
fn test_mutdoc_arr_with_typed_slices_and_add_helpers() {
    let mut mdoc = MutDoc::new();

    let a_i8 = mdoc.arr_with_i8(&[-128, 0, 127]);
    mdoc.set_root(a_i8);
    assert_eq!(mdoc.write(WriteFlags::NOFLAG).unwrap(), "[-128,0,127]");

    let a_i16 = mdoc.arr_with_i16(&[-32768, 32767]);
    mdoc.set_root(a_i16);
    assert_eq!(mdoc.write(WriteFlags::NOFLAG).unwrap(), "[-32768,32767]");

    let a_i32 = mdoc.arr_with_i32(&[-100000, 100000]);
    mdoc.set_root(a_i32);
    assert_eq!(mdoc.write(WriteFlags::NOFLAG).unwrap(), "[-100000,100000]");

    let a_u8 = mdoc.arr_with_u8(&[0, 255]);
    mdoc.set_root(a_u8);
    assert_eq!(mdoc.write(WriteFlags::NOFLAG).unwrap(), "[0,255]");

    let a_u16 = mdoc.arr_with_u16(&[0, 65535]);
    mdoc.set_root(a_u16);
    assert_eq!(mdoc.write(WriteFlags::NOFLAG).unwrap(), "[0,65535]");

    let a_u32 = mdoc.arr_with_u32(&[0, u32::MAX]);
    mdoc.set_root(a_u32);
    assert_eq!(mdoc.write(WriteFlags::NOFLAG).unwrap(), "[0,4294967295]");

    let a_f32 = mdoc.arr_with_f32(&[0.1f32, 0.5f32]);
    mdoc.set_root(a_f32);
    assert_eq!(mdoc.write(WriteFlags::NOFLAG).unwrap(), "[0.1,0.5]");

    let arr = mdoc.arr();
    mdoc.set_root(arr);
    assert!(mdoc.arr_add_strn(arr, b"hi"));
    assert!(mdoc.arr_add_raw(arr, "123"));
    assert!(mdoc.arr_add_rawn(arr, b"true"));
    assert!(mdoc.arr_add_float(arr, 0.1f32));
    assert_eq!(
        mdoc.write(WriteFlags::NOFLAG).unwrap(),
        r#"["hi",123,true,0.1]"#
    );
}

// ============================================================================
// 4. MutDoc Object Helpers
// ============================================================================

#[test]
fn test_mutdoc_obj_with_kv_insert_replace_rotate_remove() {
    let mut mdoc = MutDoc::new();
    let v1 = mdoc.uint(1);
    let v2 = mdoc.uint(2);
    let obj = mdoc.obj_with_kv(&[("a", v1), ("b", v2)]);
    mdoc.set_root(obj);
    assert_eq!(mdoc.write(WriteFlags::NOFLAG).unwrap(), r#"{"a":1,"b":2}"#);

    // obj_insert: index 0, middle, end, out-of-bounds
    let k0 = mdoc.str("z");
    let vz = mdoc.uint(0);
    assert!(mdoc.obj_insert(obj, k0, vz, 0));
    assert_eq!(
        mdoc.write(WriteFlags::NOFLAG).unwrap(),
        r#"{"z":0,"a":1,"b":2}"#
    );

    let km = mdoc.str("m");
    let vm = mdoc.uint(9);
    assert!(mdoc.obj_insert(obj, km, vm, 2));
    assert_eq!(
        mdoc.write(WriteFlags::NOFLAG).unwrap(),
        r#"{"z":0,"a":1,"m":9,"b":2}"#
    );

    let ke = mdoc.str("e");
    let ve = mdoc.uint(8);
    assert!(mdoc.obj_insert(obj, ke, ve, 4));
    assert_eq!(
        mdoc.write(WriteFlags::NOFLAG).unwrap(),
        r#"{"z":0,"a":1,"m":9,"b":2,"e":8}"#
    );

    let kbad = mdoc.str("bad");
    let vbad = mdoc.null();
    assert!(!mdoc.obj_insert(obj, kbad, vbad, 6));

    // obj_replace
    let km_rep = mdoc.str("m");
    let vm_new = mdoc.uint(99);
    assert!(mdoc.obj_replace(obj, km_rep, vm_new));
    assert_eq!(
        mdoc.write(WriteFlags::NOFLAG).unwrap(),
        r#"{"z":0,"a":1,"m":99,"b":2,"e":8}"#
    );
    let kmiss = mdoc.str("missing");
    let vmiss = mdoc.null();
    assert!(!mdoc.obj_replace(obj, kmiss, vmiss));

    // obj_rotate
    assert!(mdoc.obj_rotate(obj, 1));
    assert_eq!(
        mdoc.write(WriteFlags::NOFLAG).unwrap(),
        r#"{"a":1,"m":99,"b":2,"e":8,"z":0}"#
    );

    // obj_remove by MutValId (key)
    let removed = mdoc.obj_remove(obj, km);
    assert_eq!(removed, Some(vm_new));
    assert_eq!(
        mdoc.write(WriteFlags::NOFLAG).unwrap(),
        r#"{"a":1,"b":2,"e":8,"z":0}"#
    );
    assert_eq!(mdoc.obj_remove(obj, kmiss), None);
}

#[test]
fn test_mutdoc_obj_add_and_put_helpers() {
    let mut mdoc = MutDoc::new();
    let obj = mdoc.obj();
    mdoc.set_root(obj);

    assert!(mdoc.obj_add_strn(obj, "s", b"val"));
    assert!(mdoc.obj_add_raw(obj, "r", "42"));
    assert!(mdoc.obj_add_rawn(obj, "rn", b"false"));
    assert!(mdoc.obj_add_float(obj, "f", 0.1f32));
    assert_eq!(
        mdoc.write(WriteFlags::NOFLAG).unwrap(),
        r#"{"s":"val","r":42,"rn":false,"f":0.1}"#
    );

    let obj2 = mdoc.obj();
    mdoc.set_root(obj2);
    // Insert new keys
    assert!(mdoc.obj_put_null(obj2, "n"));
    assert!(mdoc.obj_put_bool(obj2, "b", true));
    assert!(mdoc.obj_put_uint(obj2, "u", 10));
    assert!(mdoc.obj_put_sint(obj2, "i", -10));
    assert!(mdoc.obj_put_real(obj2, "d", 1.5));
    assert!(mdoc.obj_put_float(obj2, "f", 0.1f32));
    assert!(mdoc.obj_put_str(obj2, "s", "one"));
    assert!(mdoc.obj_put_strn(obj2, "sn", b"two"));
    assert!(mdoc.obj_put_raw(obj2, "r", "123"));
    assert_eq!(mdoc.len(obj2), 9);

    // Replace existing keys
    assert!(mdoc.obj_put_bool(obj2, "n", false));
    assert!(mdoc.obj_put_null(obj2, "b"));
    assert!(mdoc.obj_put_uint(obj2, "u", 20));
    assert!(mdoc.obj_put_sint(obj2, "i", -20));
    assert!(mdoc.obj_put_real(obj2, "d", 2.5));
    assert!(mdoc.obj_put_float(obj2, "f", 0.25f32));
    assert!(mdoc.obj_put_str(obj2, "s", "ONE"));
    assert!(mdoc.obj_put_strn(obj2, "sn", b"TWO"));
    assert!(mdoc.obj_put_raw(obj2, "r", "456"));
    assert_eq!(mdoc.len(obj2), 9);

    assert_eq!(
        mdoc.write(WriteFlags::NOFLAG).unwrap(),
        r#"{"n":false,"b":null,"u":20,"i":-20,"d":2.5,"f":0.25,"s":"ONE","sn":"TWO","r":456}"#
    );
}

// ============================================================================
// 5. Cursor-style Mutable Iterators
// ============================================================================

#[test]
fn test_mutdoc_arr_iter_and_remove() {
    // Remove first, middle, last
    let mut mdoc = MutDoc::new();
    let arr = mdoc.arr_with_u64(&[10, 20, 30, 40, 50]);
    mdoc.set_root(arr);

    let v0 = mdoc.arr_get(arr, 0).unwrap();
    let v2 = mdoc.arr_get(arr, 2).unwrap();
    let v4 = mdoc.arr_get(arr, 4).unwrap();

    {
        let mut it = mdoc.arr_iter(arr);
        while it.has_next() {
            let cur = it.next(&mdoc).unwrap();
            if cur == v0 || cur == v2 || cur == v4 {
                assert_eq!(it.remove(&mut mdoc), Some(cur));
            }
        }
        assert!(!it.has_next());
        assert_eq!(it.next(&mdoc), None);
        assert_eq!(it.remove(&mut mdoc), None);
    }
    assert_eq!(mdoc.write(WriteFlags::NOFLAG).unwrap(), "[20,40]");

    // Remove all elements
    {
        let mut it = mdoc.arr_iter(arr);
        while it.has_next() {
            let cur = it.next(&mdoc).unwrap();
            assert_eq!(it.remove(&mut mdoc), Some(cur));
        }
    }
    assert_eq!(mdoc.len(arr), 0);
    assert_eq!(mdoc.write(WriteFlags::NOFLAG).unwrap(), "[]");
}

#[test]
fn test_mutdoc_obj_iter_remove_and_get() {
    let mut mdoc = MutDoc::new();
    let obj = mdoc.obj_with_str(&[("a", "1"), ("b", "2"), ("c", "3"), ("d", "4")]);
    mdoc.set_root(obj);

    let vb = mdoc.obj_get(obj, "b").unwrap();
    let vc = mdoc.obj_get(obj, "c").unwrap();
    let vd = mdoc.obj_get(obj, "d").unwrap();

    // In-order and wrap-around get / get_n
    {
        let mut it = mdoc.obj_iter(obj);
        assert_eq!(it.get(&mdoc, "b"), Some(vb)); // advances cursor
        assert_eq!(it.get_n(&mdoc, b"d"), Some(vd)); // advances cursor
        assert_eq!(it.get(&mdoc, "b"), Some(vb)); // wraps around
        assert_eq!(it.get_n(&mdoc, b"c"), Some(vc)); // in-order after wrap
        assert_eq!(it.get(&mdoc, "missing"), None);
    }

    // Remove first, middle, last
    let va_id = mdoc.obj_first_key(obj).unwrap();
    let vb_id = mdoc.obj_next_key(obj, va_id).unwrap();
    let vc_id = mdoc.obj_next_key(obj, vb_id).unwrap();
    let vd_id = mdoc.obj_next_key(obj, vc_id).unwrap();

    {
        let mut it = mdoc.obj_iter(obj);
        while it.has_next() {
            let (k, _v) = it.next(&mdoc).unwrap();
            if k == va_id || k == vc_id || k == vd_id {
                assert!(it.remove(&mut mdoc).is_some());
            }
        }
        assert!(!it.has_next());
        assert_eq!(it.next(&mdoc), None);
    }
    assert_eq!(mdoc.write(WriteFlags::NOFLAG).unwrap(), r#"{"b":"2"}"#);

    // Remove remaining pair
    {
        let mut it = mdoc.obj_iter(obj);
        while it.has_next() {
            let _ = it.next(&mdoc).unwrap();
            assert!(it.remove(&mut mdoc).is_some());
        }
    }
    assert_eq!(mdoc.len(obj), 0);
    assert_eq!(mdoc.write(WriteFlags::NOFLAG).unwrap(), "{}");
}

// ============================================================================
// 6. In-place Leaf Mutation on Doc
// ============================================================================

#[test]
fn test_doc_in_place_leaf_mutation() {
    let mut doc = Doc::read_str(
        r#"{"a":[1,2,3,4,5,6,7,8,9,10],"o":{"k":"v"}}"#,
        ReadFlags::NOFLAG,
    )
    .unwrap();

    let root_idx = doc.root().unwrap().idx();
    let arr_idx = doc.root().unwrap().get("a").unwrap().idx();
    let obj_idx = doc.root().unwrap().get("o").unwrap().idx();

    let mut idxs = Vec::new();
    for item in doc.root().unwrap().get("a").unwrap().iter_arr() {
        idxs.push(item.idx());
    }

    // Containers and out-of-bounds return false
    assert!(!doc.set_null(root_idx));
    assert!(!doc.set_bool(arr_idx, true));
    assert!(!doc.set_uint(obj_idx, 1));
    assert!(!doc.set_fp_to_fixed(arr_idx, 2));
    assert!(!doc.set_fp_to_float(obj_idx, true));
    assert!(!doc.set_str_noesc(arr_idx, true));
    assert!(!doc.set_null(doc.val_count()));
    assert!(!doc.set_uint(usize::MAX, 1));

    // Mutate all 10 array leaves
    assert!(doc.set_null(idxs[0]));
    assert!(doc.set_bool(idxs[1], true));
    assert!(doc.set_uint(idxs[2], 42));
    assert!(doc.set_sint(idxs[3], -42));
    assert!(doc.set_real(idxs[4], 3.14159));
    assert!(doc.set_fp_to_fixed(idxs[4], 2));
    assert!(doc.set_float(idxs[5], 0.1f32));
    assert!(doc.set_real(idxs[6], 0.1f32 as f64));
    assert!(doc.set_fp_to_float(idxs[6], true));
    assert!(doc.set_str(idxs[7], "hello"));
    assert!(doc.set_str_noesc(idxs[7], true));
    assert!(doc.set_strn(idxs[8], b"world"));
    assert!(doc.set_raw(idxs[9], "999"));

    // Also test set_rawn on "k":"v"
    let kv_idx = doc.root().unwrap().get("o").unwrap().get("k").unwrap().idx();
    assert!(doc.set_rawn(kv_idx, b"true"));

    // Verify raw_vals_mut is accessible
    assert!(doc.raw_vals_mut()[idxs[7]].is_str_noesc());

    assert_eq!(
        doc.write(WriteFlags::NOFLAG).unwrap(),
        r#"{"a":[null,true,42,-42,3.14,0.1,0.1,"hello","world",999],"o":{"k":true}}"#
    );
}
