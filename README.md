# vzjson

A high-performance, `#![no_std]`-capable pure-Rust JSON library with **1:1 API and feature parity** with [yyjson](https://github.com/ibireme/yyjson) `master` (v0.13.0 + `ALLOW_UNESCAPED_CTRL`), formally verified with **Verus + Z3** and audited under **Miri**.

> By default (`default` features), `vzjson` has **zero external dependencies** and **zero `unsafe` code**, enforced by `#![cfg_attr(not(feature = "simd"), forbid(unsafe_code))]`.

## Features

- **100% Safe Rust by Default**: Enforced with `#![cfg_attr(not(feature = "simd"), forbid(unsafe_code))]` and zero runtime crate dependencies (`#![no_std]` + `alloc` supported).
- **Flat Pre-Order DOM (`Doc`, `ValRef`)**: Immutable `Doc` stores 16-byte `Val` nodes in a contiguous `Vec<Val>` with `u64` payloads and a pooled string buffer (plus zero-copy `Doc::read_insitu`, `ObjIter::get`/`get_n`, and safe in-place leaf mutation via `Doc::set_*`).
- **Mutable DOM (`MutDoc`)**: Build, edit, and serialize JSON trees with arena-backed circular doubly-linked lists, `Doc::to_mut()` / `MutDoc::to_doc()`, typed array/object helpers (`arr_remove_range`, `obj_insert`/`replace`/`rotate`/`put_*`), and cursor-style `MutArrIter` / `MutObjIter` with O(1) in-place removal.
- **Standalone Numbers & Per-Node Formatting**: `read_number*` / `write_number*`, plus per-node `set_fp_to_fixed`, `set_fp_to_float`, and `set_str_noesc` flags matching `yyjson` precedence.
- **SWAR & Opt-in SIMD Acceleration**:
  - Default safe 8-byte SWAR string scanning (`swar_scan_str_ascii`) and 4/8-byte ASCII digit parsing (`swar_parse_4_digits`, `swar_parse_8_digits`).
  - Optional `--features simd` for 16-byte SSE2 / 32-byte AVX2 string scanning and whitespace skipping on `x86_64`.
- **Standards & Extensions**:
  - Strict RFC 8259 parsing and serialization by default (`ReadFlags::NOFLAG`).
  - Full JSON5 extensions (`comments`, `trailing commas`, `Inf`/`NaN`, hex/ext numbers, single quotes, unquoted keys, `ALLOW_UNESCAPED_CTRL`).
  - RFC 6901 JSON Pointer (`PtrCtx` O(1) context mutations, relative `ptr_*_from`, byte-slice `*_n` variants), RFC 6902 JSON Patch, and RFC 7386 JSON Merge-Patch (both `Doc -> MutDoc` and direct `MutDoc -> MutDoc`).
  - Incremental reader (`IncrReader`, O(N)), zero-allocation `write_buf`, `write_file`/`write_to` on documents and standalone values, Schubfach `f64` formatting, and strict-budget `PoolAlc::with_limit` / `DynAlc`.

---

## `unsafe` Boundary & Formal Verification Architecture

`vzjson` isolates all core algorithms, tag bit-packing, UTF-8 decoding, JSON Pointer parsing, and circular-list arena transitions inside **100% safe, formally verified Rust**:

| Component | `unsafe` Policy | Responsibility | Verification |
| --- | --- | --- | --- |
| **Default build (`vzjson`)** | **`#![forbid(unsafe_code)]`** (`0` `unsafe` blocks) | Complete `Doc` / `MutDoc` DOM, SWAR reader, Schubfach writer, JSON Pointer / Patch / Merge-Patch, `IncrReader`, `PoolAlc` | **Verus + Z3** + `JSONTestSuite` + integration tests |
| **`verus/verified_*.rs`** | **`#![forbid(unsafe_code)]`** (`0` `unsafe` blocks) | Formal proofs of 16-byte tags, per-node FP flags, RFC 3629 UTF-8, SWAR bit-hacks, JSON Pointer bounds, circular-list & budget invariants | **Verus + Z3** (`5/5 files, 158 verified, 0 errors, 0 warnings`) |
| **`simd_impl` (`--features simd`)** | Isolated `x86_64` SSE2/AVX2 module | 16-byte SSE2 & 32-byte AVX2 `scan_str_ascii` and `skip_ws` | **Miri** (`cargo +nightly miri test --features simd`) + bit-exact differential tests vs SWAR |
| **`vzalloc` (`--features vzalloc`)** | `0` `unsafe` added in `vzjson` | Opt-in re-export of `VzAlloc` (`#[global_allocator]`) from [`vzalloc`](https://github.com/SadisticNight/vzalloc) | `vzalloc` Verus + Miri suite + multi-threaded `vzalloc_integration` |

### `unsafe` Audit Rules (for `--features simd`)
1. **Zero `unsafe` by default**: `#![cfg_attr(not(feature = "simd"), forbid(unsafe_code))]` guarantees `unsafe` cannot compile unless `--features simd` is explicitly enabled.
2. **Every `unsafe fn` and `unsafe` block requires a `// SAFETY:` justification** documenting:
   - **Bounds & Provenance**: loop guards (`p + 16 <= bytes.len()` for SSE2, `p + 32 <= bytes.len()` for AVX2) keep `bytes.as_ptr().add(p)` strictly within the slice allocation.
   - **Alignment**: `_mm_loadu_si128` and `_mm256_loadu_si256` perform unaligned loads (alignment 1).
   - **CPU Features**: SSE2 is baseline on `x86_64`; AVX2 is gated by runtime `std::is_x86_feature_detected!("avx2")` (and falls back to SSE2 under `#[cfg(miri)]`).
3. **Zero UB under Miri**: `cargo +nightly miri test --features simd` executes the `unsafe` SSE2 path and differential suite with zero UB.
4. **Bit-exact differential oracle**: `test_simd_vs_swar_differential` compares SIMD results against the Verus-verified safe SWAR path across unaligned offsets, lengths, and all byte values `0x00..=0xFF`.

---

## Cargo Feature Flags

| Feature | Default | Description |
| --- | :---: | --- |
| `std` | Yes | Standard library support (`fs`, `io::Read`/`Write`, `std::error::Error`, runtime AVX2 detection). Disable for `#![no_std]` + `alloc`. |
| `reader` | Yes | JSON parser (`Doc::read*`, `IncrReader`, `read_number*`). |
| `writer` | Yes | JSON serializer (`write*`, `write_buf`, `write_number*`, Schubfach). |
| `utils` | Yes | JSON Pointer (`PtrCtx`, `*_n`), JSON Patch, and JSON Merge-Patch. |
| `non-standard` | Yes | JSON5 extensions, comments, trailing commas, `Inf`/`NaN`, `ALLOW_UNESCAPED_CTRL`, BOM. |
| `utf8-validation` | Yes | Strict RFC 3629 UTF-8 validation (disable to omit validation branches at compile time). |
| `simd` | No | Opt-in `x86_64` SSE2/AVX2 acceleration for string scanning and whitespace skipping. |
| `vzalloc` | No | Opt-in integration with [`vzalloc`](https://github.com/SadisticNight/vzalloc) (`vzjson::VzAlloc` global allocator). |

---

## Quick Start

```rust
use vzjson::{Doc, MutDoc, ReadFlags, WriteFlags};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let input = r#"{"project":"vzjson","version":1,"tags":["rust","swar","json"]}"#;
    let doc = Doc::read_str(input, ReadFlags::NOFLAG)?;
    let root = doc.root().unwrap();

    assert_eq!(root.get("project").unwrap().as_str(), Some("vzjson"));
    assert_eq!(root.get("version").unwrap().as_u64(), Some(1));
    assert_eq!(doc.ptr("/tags/0").unwrap().as_str(), Some("rust"));

    // Mutate and serialize
    let mut mdoc = doc.to_mut();
    let mroot = mdoc.root().unwrap();
    mdoc.obj_add_bool(mroot, "safe", true);
    let out = mdoc.write(WriteFlags::PRETTY)?;
    println!("{out}");
    Ok(())
}
```

### Using `vzjson` with `vzalloc` (`--features vzalloc`)

```rust
use vzjson::{Doc, ReadFlags, VzAlloc, WriteFlags};

#[global_allocator]
static GLOBAL: VzAlloc = VzAlloc;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let doc = Doc::read_str(r#"{"allocator":"vzalloc","parity":"1:1"}"#, ReadFlags::NOFLAG)?;
    println!("{}", doc.write(WriteFlags::NOFLAG)?);
    Ok(())
}
```

### C, C++17, and Python Bindings (`crates/vzjson-cabi` & `python/`)

Build the native shared and static libraries (`vzjson_cabi.dll` / `libvzjson_cabi.so` / `libvzjson_cabi.dylib` + `.a`/`.lib`):

```sh
cargo build -p vzjson-cabi --release
# Optional: enable x86_64 SIMD + vzalloc in the native library
cargo build -p vzjson-cabi --release --features "simd,vzalloc"
```

- **C11**: `#include "vzjson.h"` (from `crates/vzjson-cabi/include/`) and link `-lvzjson_cabi`.
- **C++17**: `#include "vzjson.hpp"` (header-only RAII wrapper: `vzjson::Doc`, `vzjson::MutDoc`).
- **Python**: add `python/` to `PYTHONPATH` (or `pip install ./python`) and `import vzjson` (`loads`, `dumps`, `load`, `dump`, `Document`, `MutDocument`).

---

## Verification & Testing

```sh
# Formal verification (Verus + Z3: --no-cheating, --no-external-by-default, -V check-api-safety, --rlimit 10, -D warnings)
pwsh -NoProfile -ExecutionPolicy Bypass -File tools/verify_all_verus.ps1

# Default safe build & tests (#![forbid(unsafe_code)], 0 dependencies)
cargo test --lib
cargo test --test parity_blocks_1_2
cargo test --test parity_blocks_3_4

# Opt-in SIMD & Miri UB audit
cargo test --features simd --lib
cargo +nightly miri test --features simd --lib
cargo +nightly miri test --features simd --test parity_blocks_1_2
MIRIFLAGS="-Zmiri-disable-isolation" cargo +nightly miri test --features simd --test parity_blocks_3_4

# #![no_std] + alloc build check
cargo check --no-default-features --features "reader,writer,utils"

# Opt-in vzalloc integration
cargo test --features "vzalloc,simd" --test vzalloc_integration
```

---

## Conformance ([JSONTestSuite](https://github.com/nst/JSONTestSuite))

Tested against `nst/JSONTestSuite` (`test_parsing`) with `ReadFlags::NOFLAG`:

- `y_*` (must accept): **95 / 95 passed** (0 failed)
- `n_*` (must reject): **188 / 188 rejected** (0 accepted)
- `i_*` (implementation-defined): **35 / 35 handled without panics** (6 accepted)

To run the suite locally:

```sh
git clone --depth 1 https://github.com/nst/JSONTestSuite.git tests/JSONTestSuite
cargo test --test json_test_suite -- --nocapture
```

## Benchmarks

Run the Criterion benchmark suite:

```sh
cargo bench --bench json_bench
```

Measured on Windows x86_64 (`opt-level = 3`, `lto = "fat"`, `codegen-units = 1`) comparing `vzjson::Doc` against `serde_json::Value`:

| Operation / Workload | `vzjson` | `serde_json::Value` | Relative |
| --- | ---: | ---: | ---: |
| **Read** `mixed_1000_records` | 357.20 µs (`476.01 MiB/s`) | 1.0892 ms (`156.11 MiB/s`) | **3.05x faster** |
| **Read** `pretty_400_records` | 169.14 µs (`814.19 MiB/s`) | 471.90 µs (`291.83 MiB/s`) | **2.79x faster** |
| **Read** `dense_numbers_20k` | 327.06 µs (`285.12 MiB/s`) | 530.62 µs (`175.74 MiB/s`) | **1.62x faster** |
| **Read** `long_strings_1000x256` | 146.02 µs (`1.65 GiB/s`) | 120.29 µs (`2.01 GiB/s`) | 0.82x |
| **Read** `numbers_5000` | 125.42 µs (`532.23 MiB/s`) | 107.28 µs (`622.23 MiB/s`) | 0.86x |
| **Write** `long_strings_1000x256` | 21.60 µs (`11.17 GiB/s`) | 86.38 µs (`2.79 GiB/s`) | **4.00x faster** |
| **Write** `mixed_1000_records` | 146.63 µs (`1.13 GiB/s`) | 157.10 µs (`1.06 GiB/s`) | **1.07x faster** |
| **Write** `mixed_400_pretty` | 109.21 µs (`1.23 GiB/s`) | 107.55 µs (`1.25 GiB/s`) | 0.98x |
| **Write** `dense_numbers_20k` | 174.04 µs (`535.79 MiB/s`) | 104.28 µs (`894.26 MiB/s`) | 0.60x |

## Author

- **Luis Morinigo** — [LinkedIn](https://www.linkedin.com/in/luis-morinigo/)

## Acknowledgments

`vzjson` is a pure-Rust port/adaptation inspired by YaoYuan's C library **[yyjson](https://github.com/ibireme/yyjson)** (v0.13.0).

## License

Licensed under the [MIT License](LICENSE).
