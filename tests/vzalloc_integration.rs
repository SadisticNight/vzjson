use vzjson::{
    json_mut_patch, json_patch, Doc, DynAlc, IncrReader, MutDoc, PoolAlc, ReadErrorCode,
    ReadFlags, VzAlloc, WriteErrorCode, WriteFlags,
};

#[global_allocator]
static GLOBAL: VzAlloc = VzAlloc;

#[test]
fn test_vzalloc_end_to_end_json_workflows() {
    let raw = br#"{"users":[{"id":1,"name":"Alice"},{"id":2,"name":"Bob"}],"ok":true,"pi":3.14159}"#;

    // 1. Immutable read + insitu + write_buf
    let doc = Doc::read(raw, ReadFlags::NOFLAG).unwrap();
    let doc_insitu = Doc::read_insitu(raw.to_vec(), ReadFlags::NOFLAG).unwrap();
    assert_eq!(doc.write(WriteFlags::NOFLAG).unwrap(), doc_insitu.write(WriteFlags::NOFLAG).unwrap());

    let mut out_buf = [0u8; 256];
    let n = doc.write_buf(&mut out_buf, WriteFlags::NOFLAG).unwrap();
    assert_eq!(&out_buf[..n], raw);

    // 2. MutDoc + PtrCtx + mut_patch + json_patch
    let mut mdoc = doc.to_mut();
    let mut ctx = mdoc.ptr_get_doc_ctx("/users/1/name").unwrap();
    let v_charlie = mdoc.str("Charlie");
    let old = mdoc.ptr_ctx_replace(&mut ctx, v_charlie).unwrap();
    assert_eq!(mdoc.as_str(old), Some("Bob"));

    let patch_doc = Doc::read_str(
        r#"[{"op":"replace","path":"/ok","value":false},{"op":"add","path":"/users/-","value":{"id":3,"name":"Dan"}}]"#,
        ReadFlags::NOFLAG,
    )
    .unwrap();
    json_patch(&mut mdoc, &patch_doc).unwrap();
    assert_eq!(mdoc.as_bool(mdoc.ptr_get("/ok").unwrap()), Some(false));

    let mut mpatch = MutDoc::new();
    let mp_arr = mpatch.arr();
    mpatch.set_root(mp_arr);
    let op = mpatch.obj_with_str(&[("op", "test"), ("path", "/users/2/name"), ("value", "Dan")]);
    mpatch.arr_append(mp_arr, op);
    json_mut_patch(&mut mdoc, &mpatch, mp_arr).unwrap();

    // 3. IncrReader
    let mut incr = IncrReader::new(ReadFlags::NOFLAG);
    for split in 1..raw.len() {
        let res = incr.read(&raw[..split]);
        assert_eq!(res.unwrap_err().code, ReadErrorCode::More);
    }
    let final_doc = incr.read_chunk(raw, true).unwrap();
    assert_eq!(final_doc.ptr("/users/0/name").unwrap().as_str(), Some("Alice"));
}

#[test]
fn test_pool_alc_strict_budget_and_dyn_alc() {
    let input = br#"{"a":1,"b":"hello world","c":[1,2,3,4,5]}"#;

    // DynAlc (unlimited reusable pool)
    let mut dyn_alc = DynAlc::dyn_new();
    assert_eq!(dyn_alc.limit(), None);
    let mut doc = PoolAlc::alloc_doc(128);
    dyn_alc.read_into(input, ReadFlags::NOFLAG, &mut doc).unwrap();
    let used = PoolAlc::used_bytes(&doc);
    assert!(used > 0);
    let written = dyn_alc.write_opts(&doc, WriteFlags::NOFLAG).unwrap().to_vec();
    assert_eq!(written, input);

    // Strict budget: exact fit succeeds
    let mut exact_alc = PoolAlc::with_limit(used);
    assert_eq!(exact_alc.limit(), Some(used));
    let mut doc2 = Doc::empty();
    exact_alc.read_into(input, ReadFlags::NOFLAG, &mut doc2).unwrap();

    // Strict budget: 1 byte short fails with MemoryAllocation and clears doc
    let mut too_small_alc = PoolAlc::with_limit(used - 1);
    let err = too_small_alc
        .read_into(input, ReadFlags::NOFLAG, &mut doc2)
        .unwrap_err();
    assert_eq!(err.code, ReadErrorCode::MemoryAllocation);
    assert!(doc2.root().is_none());

    // Strict budget on write_opts / write_mut_opts
    let mut write_small = PoolAlc::with_limit(input.len() - 1);
    let werr = write_small.write_opts(&doc, WriteFlags::NOFLAG).unwrap_err();
    assert_eq!(werr.code, WriteErrorCode::MemoryAllocation);

    let mdoc = doc.to_mut();
    let mwerr = write_small.write_mut_opts(&mdoc, WriteFlags::NOFLAG).unwrap_err();
    assert_eq!(mwerr.code, WriteErrorCode::MemoryAllocation);

    let mut write_exact = PoolAlc::with_limit(input.len());
    assert_eq!(write_exact.write_opts(&doc, WriteFlags::NOFLAG).unwrap(), input);
    assert_eq!(
        write_exact.write_mut_opts(&mdoc, WriteFlags::NOFLAG).unwrap(),
        input
    );

    write_exact.reset();
    write_exact.shrink_to_fit();
}

#[test]
fn test_vzalloc_multithreaded_stress() {
    let handles: Vec<_> = (0..4)
        .map(|tid| {
            std::thread::spawn(move || {
                let mut pool = PoolAlc::dyn_new();
                let mut doc = PoolAlc::alloc_doc(512);
                for iter in 0..500usize {
                    let payload = format!(
                        r#"{{"thread":{tid},"iter":{iter},"items":[1,2,3,"alpha","beta"]}}"#
                    );
                    pool.read_into(payload.as_bytes(), ReadFlags::NOFLAG, &mut doc)
                        .unwrap();
                    let mut mdoc = doc.to_mut();
                    let root = mdoc.root().unwrap();
                    mdoc.obj_put_uint(root, "sum", (tid + iter) as u64);
                    let bytes = pool.write_mut_opts(&mdoc, WriteFlags::NOFLAG).unwrap();
                    assert!(!bytes.is_empty());
                }
            })
        })
        .collect();

    for h in handles {
        h.join().unwrap();
    }
}
