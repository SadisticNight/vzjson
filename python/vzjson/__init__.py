"""Python ctypes bindings for vzjson (via vzjson_cabi)."""

from __future__ import annotations

import ctypes
import math
import os
import sys
from ctypes import (
    POINTER,
    byref,
    c_bool,
    c_char_p,
    c_double,
    c_int64,
    c_size_t,
    c_uint8,
    c_uint32,
    c_uint64,
    c_void_p,
)
from pathlib import Path
from typing import Any, IO, Optional, Union

__all__ = [
    "__version__",
    "VzJsonError",
    "ReadFlags",
    "WriteFlags",
    "Type",
    "Subtype",
    "Document",
    "MutDocument",
    "cabi_version",
    "loads",
    "dumps",
    "load",
    "dump",
]

__version__ = "1.1.0"


class VzJsonError(ValueError):
    """Error raised when vzjson fails to parse, serialize, or mutate JSON."""

    def __init__(
        self,
        message: str,
        *,
        code: Optional[int] = None,
        pos: Optional[int] = None,
    ) -> None:
        super().__init__(message)
        self.code = code
        self.pos = pos


class Type:
    """vzjson value types (mirrors `vzjson::Type`)."""

    NONE = 0
    RAW = 1
    NULL = 2
    BOOL = 3
    NUM = 4
    STR = 5
    ARR = 6
    OBJ = 7


class Subtype:
    """vzjson value subtypes (mirrors `vzjson::Subtype`)."""

    NONE = 0
    FALSE = 0
    UINT = 0
    TRUE = 1 << 3
    SINT = 1 << 3
    NOESC = 1 << 3
    REAL = 2 << 3


class ReadFlags:
    """Flags for JSON parsing (mirrors `vzjson::ReadFlags`)."""

    NOFLAG = 0
    INSITU = 1 << 0
    STOP_WHEN_DONE = 1 << 1
    ALLOW_TRAILING_COMMAS = 1 << 2
    ALLOW_COMMENTS = 1 << 3
    ALLOW_INF_AND_NAN = 1 << 4
    NUMBER_AS_RAW = 1 << 5
    ALLOW_INVALID_UNICODE = 1 << 6
    BIGNUM_AS_RAW = 1 << 7
    ALLOW_BOM = 1 << 8
    ALLOW_EXT_NUMBER = 1 << 9
    ALLOW_EXT_ESCAPE = 1 << 10
    ALLOW_EXT_WHITESPACE = 1 << 11
    ALLOW_SINGLE_QUOTED_STR = 1 << 12
    ALLOW_UNQUOTED_KEY = 1 << 13
    ALLOW_UNESCAPED_CTRL = 1 << 14
    JSON5 = (
        (1 << 2)
        | (1 << 3)
        | (1 << 4)
        | (1 << 9)
        | (1 << 10)
        | (1 << 11)
        | (1 << 12)
        | (1 << 13)
        | (1 << 14)
    )


class WriteFlags:
    """Flags for JSON serialization (mirrors `vzjson::WriteFlags`)."""

    NOFLAG = 0
    PRETTY = 1 << 0
    ESCAPE_UNICODE = 1 << 1
    ESCAPE_SLASHES = 1 << 2
    ALLOW_INF_AND_NAN = 1 << 3
    INF_AND_NAN_AS_NULL = 1 << 4
    ALLOW_INVALID_UNICODE = 1 << 5
    PRETTY_TWO_SPACES = 1 << 6
    NEWLINE_AT_END = 1 << 7
    LOWERCASE_HEX = 1 << 8
    PRETTY_TABS = 1 << 9
    TRAILING_COMMAS = 1 << 10
    FP_TO_FLOAT = 1 << (32 - 5)

    @staticmethod
    def fp_to_fixed(prec: int) -> int:
        return (int(prec) & 0x0F) << (32 - 4)


_READ_ERROR_MESSAGES = {
    0: "Success",
    1: "Invalid parameter",
    2: "Memory allocation failed",
    3: "Empty content",
    4: "Unexpected content",
    5: "Unexpected end of input",
    6: "Unexpected character",
    7: "Invalid JSON structure",
    8: "Invalid comment",
    9: "Invalid number",
    10: "Invalid string",
    11: "Invalid literal",
    12: "File open error",
    13: "File read error",
    14: "More data expected",
    15: "Maximum nesting depth exceeded",
}

_LIB_CACHE: Optional[ctypes.CDLL] = None
_LIB_PATH_CACHE: Optional[str] = None


def _platform_lib_name() -> str:
    if sys.platform == "win32":
        return "vzjson_cabi.dll"
    if sys.platform == "darwin":
        return "libvzjson_cabi.dylib"
    return "libvzjson_cabi.so"


def _find_library_path() -> Path:
    lib_name = _platform_lib_name()
    candidates: list[Path] = []

    env_path = os.environ.get("VZJSON_LIB_PATH")
    if env_path:
        p = Path(env_path)
        if p.is_dir():
            p = p / lib_name
        candidates.append(p)

    here = Path(__file__).resolve()
    candidates.append(here.with_name(lib_name))
    # parents[2] is the repository root when running from python/vzjson/__init__.py
    if len(here.parents) > 2:
        root = here.parents[2]
        candidates.append(root / "target" / "release" / lib_name)
        candidates.append(root / "target" / "debug" / lib_name)

    for candidate in candidates:
        if candidate.is_file():
            return candidate

    searched = ", ".join(str(c) for c in candidates)
    raise FileNotFoundError(
        f"Could not locate {lib_name}. Set VZJSON_LIB_PATH or build vzjson_cabi. Searched: {searched}"
    )


def _bind_functions(lib: ctypes.CDLL) -> ctypes.CDLL:
    # Version & memory management
    lib.vzjson_cabi_version.argtypes = []
    lib.vzjson_cabi_version.restype = c_uint32

    lib.vzjson_str_free.argtypes = [c_void_p]
    lib.vzjson_str_free.restype = None

    lib.vzjson_doc_free.argtypes = [c_void_p]
    lib.vzjson_doc_free.restype = None

    lib.vzjson_mut_doc_free.argtypes = [c_void_p]
    lib.vzjson_mut_doc_free.restype = None

    # Read / Write
    lib.vzjson_read.argtypes = [
        c_char_p,
        c_size_t,
        c_uint32,
        POINTER(c_uint32),
        POINTER(c_size_t),
    ]
    lib.vzjson_read.restype = c_void_p

    lib.vzjson_write.argtypes = [c_void_p, c_uint32, POINTER(c_size_t)]
    lib.vzjson_write.restype = c_void_p

    lib.vzjson_write_buf.argtypes = [c_void_p, c_uint32, c_char_p, c_size_t]
    lib.vzjson_write_buf.restype = c_size_t

    # Document inspection & JSON Pointer
    lib.vzjson_doc_val_count.argtypes = [c_void_p]
    lib.vzjson_doc_val_count.restype = c_size_t

    lib.vzjson_doc_ptr_idx.argtypes = [
        c_void_p,
        c_char_p,
        c_size_t,
        POINTER(c_size_t),
    ]
    lib.vzjson_doc_ptr_idx.restype = c_bool

    lib.vzjson_doc_ptr_write.argtypes = [
        c_void_p,
        c_char_p,
        c_size_t,
        c_uint32,
        POINTER(c_size_t),
    ]
    lib.vzjson_doc_ptr_write.restype = c_void_p

    # Value accessors
    lib.vzjson_val_type.argtypes = [c_void_p, c_size_t]
    lib.vzjson_val_type.restype = c_uint8

    lib.vzjson_val_subtype.argtypes = [c_void_p, c_size_t]
    lib.vzjson_val_subtype.restype = c_uint8

    lib.vzjson_val_get_bool.argtypes = [c_void_p, c_size_t, POINTER(c_bool)]
    lib.vzjson_val_get_bool.restype = c_bool

    lib.vzjson_val_get_u64.argtypes = [c_void_p, c_size_t, POINTER(c_uint64)]
    lib.vzjson_val_get_u64.restype = c_bool

    lib.vzjson_val_get_i64.argtypes = [c_void_p, c_size_t, POINTER(c_int64)]
    lib.vzjson_val_get_i64.restype = c_bool

    lib.vzjson_val_get_f64.argtypes = [c_void_p, c_size_t, POINTER(c_double)]
    lib.vzjson_val_get_f64.restype = c_bool

    lib.vzjson_val_get_str.argtypes = [c_void_p, c_size_t, POINTER(c_size_t)]
    lib.vzjson_val_get_str.restype = c_void_p

    lib.vzjson_val_len.argtypes = [c_void_p, c_size_t]
    lib.vzjson_val_len.restype = c_size_t

    lib.vzjson_val_next_sibling.argtypes = [c_void_p, c_size_t]
    lib.vzjson_val_next_sibling.restype = c_size_t

    lib.vzjson_arr_get_idx.argtypes = [
        c_void_p,
        c_size_t,
        c_size_t,
        POINTER(c_size_t),
    ]
    lib.vzjson_arr_get_idx.restype = c_bool

    lib.vzjson_obj_get_idx.argtypes = [
        c_void_p,
        c_size_t,
        c_char_p,
        c_size_t,
        POINTER(c_size_t),
    ]
    lib.vzjson_obj_get_idx.restype = c_bool

    # Mutable documents & patching
    lib.vzjson_mut_doc_new.argtypes = []
    lib.vzjson_mut_doc_new.restype = c_void_p

    lib.vzjson_doc_to_mut.argtypes = [c_void_p]
    lib.vzjson_doc_to_mut.restype = c_void_p

    lib.vzjson_mut_doc_to_doc.argtypes = [c_void_p]
    lib.vzjson_mut_doc_to_doc.restype = c_void_p

    lib.vzjson_mut_write.argtypes = [c_void_p, c_uint32, POINTER(c_size_t)]
    lib.vzjson_mut_write.restype = c_void_p

    lib.vzjson_mut_patch.argtypes = [c_void_p, c_void_p]
    lib.vzjson_mut_patch.restype = c_bool

    lib.vzjson_mut_merge_patch.argtypes = [c_void_p, c_void_p]
    lib.vzjson_mut_merge_patch.restype = c_bool

    lib.vzjson_mut_ptr_set_json.argtypes = [
        c_void_p,
        c_char_p,
        c_size_t,
        c_char_p,
        c_size_t,
        c_uint32,
    ]
    lib.vzjson_mut_ptr_set_json.restype = c_bool

    lib.vzjson_mut_ptr_remove.argtypes = [c_void_p, c_char_p, c_size_t]
    lib.vzjson_mut_ptr_remove.restype = c_bool

    return lib


def _get_lib() -> ctypes.CDLL:
    global _LIB_CACHE, _LIB_PATH_CACHE
    env_path = os.environ.get("VZJSON_LIB_PATH")
    if _LIB_CACHE is not None and (_LIB_PATH_CACHE == env_path or env_path is None):
        return _LIB_CACHE
    lib_path = _find_library_path()
    lib = ctypes.CDLL(str(lib_path))
    _bind_functions(lib)
    _LIB_CACHE = lib
    _LIB_PATH_CACHE = env_path
    return lib


def cabi_version() -> int:
    """Return the vzjson_cabi ABI version integer."""
    return int(_get_lib().vzjson_cabi_version())


def _to_utf8_bytes(data: Union[str, bytes, bytearray, memoryview]) -> bytes:
    if isinstance(data, str):
        return data.encode("utf-8")
    if isinstance(data, bytes):
        return data
    if isinstance(data, (bytearray, memoryview)):
        return bytes(data)
    raise TypeError(f"Expected str or bytes-like object, got {type(data).__name__}")


def _resolve_write_flags(
    pretty: bool = False,
    indent: Optional[Union[int, str]] = None,
    flags: int = 0,
) -> int:
    wflags = int(flags)
    if pretty:
        wflags |= WriteFlags.PRETTY
    if indent is not None:
        wflags |= WriteFlags.PRETTY
        if isinstance(indent, int) and not isinstance(indent, bool):
            if indent == 2:
                wflags |= WriteFlags.PRETTY_TWO_SPACES
        elif isinstance(indent, str):
            if "\t" in indent:
                wflags |= WriteFlags.PRETTY_TABS
            elif len(indent) == 2:
                wflags |= WriteFlags.PRETTY_TWO_SPACES
    return wflags


def _consume_owned_str(lib: ctypes.CDLL, ptr: Optional[int], length: int) -> str:
    if not ptr:
        raise VzJsonError("vzjson serialization failed")
    try:
        return ctypes.string_at(ptr, length).decode("utf-8")
    finally:
        lib.vzjson_str_free(ptr)


def _val_to_python(lib: ctypes.CDLL, doc_ptr: int, root_idx: int) -> Any:
    """Iteratively convert a vzjson Document value subtree into native Python objects."""
    out_bool = c_bool()
    out_u64 = c_uint64()
    out_i64 = c_int64()
    out_f64 = c_double()
    out_len = c_size_t()

    def read_scalar(idx: int) -> Any:
        vtype = lib.vzjson_val_type(doc_ptr, idx)
        if vtype == Type.NULL or vtype == Type.NONE:
            return None
        if vtype == Type.BOOL:
            if not lib.vzjson_val_get_bool(doc_ptr, idx, byref(out_bool)):
                raise VzJsonError("Failed to read boolean value")
            return bool(out_bool.value)
        if vtype == Type.NUM:
            sub = lib.vzjson_val_subtype(doc_ptr, idx)
            if sub == Subtype.UINT:
                if not lib.vzjson_val_get_u64(doc_ptr, idx, byref(out_u64)):
                    raise VzJsonError("Failed to read u64 value")
                return int(out_u64.value)
            if sub == Subtype.SINT:
                if not lib.vzjson_val_get_i64(doc_ptr, idx, byref(out_i64)):
                    raise VzJsonError("Failed to read i64 value")
                return int(out_i64.value)
            if sub == Subtype.REAL:
                if not lib.vzjson_val_get_f64(doc_ptr, idx, byref(out_f64)):
                    raise VzJsonError("Failed to read f64 value")
                return float(out_f64.value)
            raise VzJsonError(f"Unknown numeric subtype: {sub}")
        if vtype == Type.STR or vtype == Type.RAW:
            sptr = lib.vzjson_val_get_str(doc_ptr, idx, byref(out_len))
            if not sptr:
                if out_len.value == 0:
                    return ""
                raise VzJsonError("Failed to read string value")
            return ctypes.string_at(sptr, out_len.value).decode("utf-8")
        raise VzJsonError(f"Unsupported value type: {vtype}")

    root_type = lib.vzjson_val_type(doc_ptr, root_idx)
    if root_type != Type.ARR and root_type != Type.OBJ:
        return read_scalar(root_idx)

    # Stack frames: [container_obj, is_obj, cur_child_idx, remaining_items, pending_key]
    if root_type == Type.ARR:
        root_container: Any = []
        stack: list[list[Any]] = [
            [root_container, False, root_idx + 1, lib.vzjson_val_len(doc_ptr, root_idx), None]
        ]
    else:
        root_container = {}
        stack = [
            [root_container, True, root_idx + 1, lib.vzjson_val_len(doc_ptr, root_idx), None]
        ]

    while stack:
        frame = stack[-1]
        container, is_obj, cur_idx, rem, _ = frame
        if rem == 0:
            stack.pop()
            continue

        if is_obj:
            kptr = lib.vzjson_val_get_str(doc_ptr, cur_idx, byref(out_len))
            if not kptr and out_len.value != 0:
                raise VzJsonError("Failed to read object key")
            key = ctypes.string_at(kptr, out_len.value).decode("utf-8") if kptr else ""
            val_idx = lib.vzjson_val_next_sibling(doc_ptr, cur_idx)
            next_idx = lib.vzjson_val_next_sibling(doc_ptr, val_idx)
        else:
            key = None
            val_idx = cur_idx
            next_idx = lib.vzjson_val_next_sibling(doc_ptr, val_idx)

        frame[2] = next_idx
        frame[3] = rem - 1

        vtype = lib.vzjson_val_type(doc_ptr, val_idx)
        if vtype == Type.ARR:
            child: Any = []
            if is_obj:
                container[key] = child
            else:
                container.append(child)
            child_len = lib.vzjson_val_len(doc_ptr, val_idx)
            if child_len > 0:
                stack.append([child, False, val_idx + 1, child_len, None])
        elif vtype == Type.OBJ:
            child = {}
            if is_obj:
                container[key] = child
            else:
                container.append(child)
            child_len = lib.vzjson_val_len(doc_ptr, val_idx)
            if child_len > 0:
                stack.append([child, True, val_idx + 1, child_len, None])
        else:
            val = read_scalar(val_idx)
            if is_obj:
                container[key] = val
            else:
                container.append(val)

    return root_container


_JSON_ESCAPE_MAP = {
    '"': '\\"',
    "\\": "\\\\",
    "\b": "\\b",
    "\f": "\\f",
    "\n": "\\n",
    "\r": "\\r",
    "\t": "\\t",
}


def _escape_json_str(s: str) -> str:
    out = ['"']
    for ch in s:
        mapped = _JSON_ESCAPE_MAP.get(ch)
        if mapped is not None:
            out.append(mapped)
        elif ord(ch) < 0x20:
            out.append(f"\\u{ord(ch):04x}")
        else:
            out.append(ch)
    out.append('"')
    return "".join(out)


def _encode_python_to_json(obj: Any, *, allow_inf_nan: bool = False) -> bytes:
    """Encode a Python object graph into compact UTF-8 JSON bytes."""
    seen: set[int] = set()

    def encode(val: Any) -> str:
        if val is None:
            return "null"
        if isinstance(val, bool):
            return "true" if val else "false"
        if isinstance(val, int):
            return str(val)
        if isinstance(val, float):
            if math.isnan(val):
                if allow_inf_nan:
                    return "NaN"
                raise VzJsonError("Out of range float values are not JSON compliant: nan")
            if math.isinf(val):
                if allow_inf_nan:
                    return "Infinity" if val > 0 else "-Infinity"
                raise VzJsonError("Out of range float values are not JSON compliant: inf")
            return repr(val)
        if isinstance(val, str):
            return _escape_json_str(val)
        if isinstance(val, (list, tuple)):
            obj_id = id(val)
            if obj_id in seen:
                raise VzJsonError("Circular reference detected")
            seen.add(obj_id)
            try:
                return "[" + ",".join(encode(item) for item in val) + "]"
            finally:
                seen.remove(obj_id)
        if isinstance(val, dict):
            obj_id = id(val)
            if obj_id in seen:
                raise VzJsonError("Circular reference detected")
            seen.add(obj_id)
            try:
                parts: list[str] = []
                for k, v in val.items():
                    if isinstance(k, str):
                        k_str = _escape_json_str(k)
                    elif k is None:
                        k_str = '"null"'
                    elif isinstance(k, bool):
                        k_str = '"true"' if k else '"false"'
                    elif isinstance(k, int):
                        k_str = f'"{k}"'
                    elif isinstance(k, float):
                        if math.isnan(k) or math.isinf(k):
                            raise VzJsonError("Out of range float key is not JSON compliant")
                        k_str = f'"{repr(k)}"'
                    else:
                        raise TypeError(
                            f"keys must be str, int, float, bool or None, not {type(k).__name__}"
                        )
                    parts.append(f"{k_str}:{encode(v)}")
                return "{" + ",".join(parts) + "}"
            finally:
                seen.remove(obj_id)
        raise TypeError(f"Object of type {type(val).__name__} is not JSON serializable")

    return encode(obj).encode("utf-8")


class Document:
    """Immutable parsed JSON document backed by `vzjson_cabi`."""

    def __init__(self, ptr: int, lib: Optional[ctypes.CDLL] = None) -> None:
        if not ptr:
            raise VzJsonError("Cannot construct Document from null pointer")
        self._ptr: Optional[int] = int(ptr)
        self._lib: ctypes.CDLL = lib if lib is not None else _get_lib()

    @classmethod
    def parse(
        cls,
        data: Union[str, bytes, bytearray, memoryview],
        *,
        json5: bool = False,
        flags: int = 0,
    ) -> "Document":
        lib = _get_lib()
        raw = _to_utf8_bytes(data)
        rflags = int(flags)
        if json5:
            rflags |= ReadFlags.JSON5
        err_code = c_uint32(0)
        err_pos = c_size_t(0)
        ptr = lib.vzjson_read(raw, len(raw), rflags, byref(err_code), byref(err_pos))
        if not ptr:
            code = int(err_code.value)
            pos = int(err_pos.value)
            msg = _READ_ERROR_MESSAGES.get(code, f"Parse error (code {code})")
            raise VzJsonError(f"{msg} (at byte {pos})", code=code, pos=pos)
        return cls(ptr, lib=lib)

    def _check_open(self) -> int:
        if not self._ptr:
            raise VzJsonError("Document is closed")
        return self._ptr

    def close(self) -> None:
        if self._ptr:
            ptr = self._ptr
            self._ptr = None
            self._lib.vzjson_doc_free(ptr)

    def __enter__(self) -> "Document":
        self._check_open()
        return self

    def __exit__(self, exc_type: Any, exc_val: Any, exc_tb: Any) -> None:
        self.close()

    def __del__(self) -> None:
        try:
            self.close()
        except Exception:
            pass

    @property
    def val_count(self) -> int:
        ptr = self._check_open()
        return int(self._lib.vzjson_doc_val_count(ptr))

    def write(
        self,
        *,
        pretty: bool = False,
        indent: Optional[Union[int, str]] = None,
        flags: int = 0,
    ) -> str:
        ptr = self._check_open()
        wflags = _resolve_write_flags(pretty=pretty, indent=indent, flags=flags)
        out_len = c_size_t(0)
        sptr = self._lib.vzjson_write(ptr, wflags, byref(out_len))
        return _consume_owned_str(self._lib, sptr, int(out_len.value))

    def write_buf(
        self,
        *,
        pretty: bool = False,
        indent: Optional[Union[int, str]] = None,
        flags: int = 0,
        buf_size: int = 4096,
    ) -> str:
        ptr = self._check_open()
        wflags = _resolve_write_flags(pretty=pretty, indent=indent, flags=flags)
        size = max(16, int(buf_size))
        while True:
            buf = ctypes.create_string_buffer(size)
            written = int(self._lib.vzjson_write_buf(ptr, wflags, buf, size))
            if written > 0 and written <= size:
                return buf.raw[:written].decode("utf-8")
            if size >= 64 * 1024 * 1024:
                raise VzJsonError("vzjson_write_buf exceeded maximum buffer size")
            size *= 2

    def ptr(self, pointer: Union[str, bytes]) -> Any:
        doc_ptr = self._check_open()
        pbytes = _to_utf8_bytes(pointer)
        out_idx = c_size_t(0)
        if not self._lib.vzjson_doc_ptr_idx(doc_ptr, pbytes, len(pbytes), byref(out_idx)):
            raise KeyError(f"JSON Pointer not found: {pointer!r}")
        return _val_to_python(self._lib, doc_ptr, int(out_idx.value))

    def ptr_write(
        self,
        pointer: Union[str, bytes],
        *,
        pretty: bool = False,
        indent: Optional[Union[int, str]] = None,
        flags: int = 0,
    ) -> str:
        doc_ptr = self._check_open()
        pbytes = _to_utf8_bytes(pointer)
        wflags = _resolve_write_flags(pretty=pretty, indent=indent, flags=flags)
        out_len = c_size_t(0)
        sptr = self._lib.vzjson_doc_ptr_write(
            doc_ptr, pbytes, len(pbytes), wflags, byref(out_len)
        )
        if not sptr:
            raise KeyError(f"JSON Pointer not found: {pointer!r}")
        return _consume_owned_str(self._lib, sptr, int(out_len.value))

    def to_mut(self) -> "MutDocument":
        doc_ptr = self._check_open()
        mptr = self._lib.vzjson_doc_to_mut(doc_ptr)
        if not mptr:
            raise VzJsonError("Failed to convert Document to MutDocument")
        return MutDocument(mptr, lib=self._lib)

    def to_python(self) -> Any:
        doc_ptr = self._check_open()
        if self._lib.vzjson_doc_val_count(doc_ptr) == 0:
            return None
        return _val_to_python(self._lib, doc_ptr, 0)


class MutDocument:
    """Mutable JSON document backed by `vzjson_cabi`."""

    def __init__(
        self, ptr: Optional[int] = None, lib: Optional[ctypes.CDLL] = None
    ) -> None:
        self._lib: ctypes.CDLL = lib if lib is not None else _get_lib()
        if ptr is None:
            new_ptr = self._lib.vzjson_mut_doc_new()
            if not new_ptr:
                raise VzJsonError("Failed to allocate MutDocument")
            self._ptr: Optional[int] = int(new_ptr)
        else:
            if not ptr:
                raise VzJsonError("Cannot construct MutDocument from null pointer")
            self._ptr = int(ptr)

    def _check_open(self) -> int:
        if not self._ptr:
            raise VzJsonError("MutDocument is closed")
        return self._ptr

    def close(self) -> None:
        if self._ptr:
            ptr = self._ptr
            self._ptr = None
            self._lib.vzjson_mut_doc_free(ptr)

    def __enter__(self) -> "MutDocument":
        self._check_open()
        return self

    def __exit__(self, exc_type: Any, exc_val: Any, exc_tb: Any) -> None:
        self.close()

    def __del__(self) -> None:
        try:
            self.close()
        except Exception:
            pass

    def write(
        self,
        *,
        pretty: bool = False,
        indent: Optional[Union[int, str]] = None,
        flags: int = 0,
    ) -> str:
        ptr = self._check_open()
        wflags = _resolve_write_flags(pretty=pretty, indent=indent, flags=flags)
        out_len = c_size_t(0)
        sptr = self._lib.vzjson_mut_write(ptr, wflags, byref(out_len))
        return _consume_owned_str(self._lib, sptr, int(out_len.value))

    def to_doc(self) -> Document:
        ptr = self._check_open()
        dptr = self._lib.vzjson_mut_doc_to_doc(ptr)
        if not dptr:
            raise VzJsonError("Failed to convert MutDocument to Document")
        return Document(dptr, lib=self._lib)

    def ptr_set_json(
        self,
        pointer: Union[str, bytes],
        json_data: Union[str, bytes],
        *,
        flags: int = 0,
    ) -> None:
        ptr = self._check_open()
        pbytes = _to_utf8_bytes(pointer)
        jbytes = _to_utf8_bytes(json_data)
        ok = self._lib.vzjson_mut_ptr_set_json(
            ptr, pbytes, len(pbytes), jbytes, len(jbytes), int(flags)
        )
        if not ok:
            raise VzJsonError(f"Failed to set JSON Pointer {pointer!r}")

    def ptr_set(
        self,
        pointer: Union[str, bytes],
        value: Any,
        *,
        flags: int = 0,
    ) -> None:
        jbytes = _encode_python_to_json(value)
        self.ptr_set_json(pointer, jbytes, flags=flags)

    def ptr_remove(self, pointer: Union[str, bytes]) -> bool:
        ptr = self._check_open()
        pbytes = _to_utf8_bytes(pointer)
        return bool(self._lib.vzjson_mut_ptr_remove(ptr, pbytes, len(pbytes)))

    def _apply_patch(
        self,
        patch_doc: Union[Document, str, bytes, dict, list],
        fn: Any,
        name: str,
    ) -> None:
        ptr = self._check_open()
        if isinstance(patch_doc, Document):
            p_ptr = patch_doc._check_open()
            if not fn(ptr, p_ptr):
                raise VzJsonError(f"Failed to apply {name}")
            return

        if isinstance(patch_doc, (str, bytes, bytearray, memoryview)):
            tmp = Document.parse(patch_doc)
        else:
            tmp = Document.parse(_encode_python_to_json(patch_doc))
        try:
            if not fn(ptr, tmp._check_open()):
                raise VzJsonError(f"Failed to apply {name}")
        finally:
            tmp.close()

    def patch(self, patch_doc: Union[Document, str, bytes, dict, list]) -> None:
        self._apply_patch(patch_doc, self._lib.vzjson_mut_patch, "RFC 6902 JSON Patch")

    def merge_patch(self, patch_doc: Union[Document, str, bytes, dict, list]) -> None:
        self._apply_patch(
            patch_doc, self._lib.vzjson_mut_merge_patch, "RFC 7396 JSON Merge Patch"
        )


def loads(
    data: Union[str, bytes, bytearray, memoryview],
    *,
    json5: bool = False,
    flags: int = 0,
) -> Any:
    """Parse a JSON (or JSON5) string/bytes into native Python objects via vzjson."""
    with Document.parse(data, json5=json5, flags=flags) as doc:
        return doc.to_python()


def dumps(
    obj: Any,
    *,
    pretty: bool = False,
    indent: Optional[Union[int, str]] = None,
    flags: int = 0,
) -> str:
    """Serialize a Python object into a JSON string via vzjson."""
    wflags = _resolve_write_flags(pretty=pretty, indent=indent, flags=flags)
    allow_inf_nan = bool(
        wflags & (WriteFlags.ALLOW_INF_AND_NAN | WriteFlags.INF_AND_NAN_AS_NULL)
    )
    raw = _encode_python_to_json(obj, allow_inf_nan=allow_inf_nan)
    rflags = ReadFlags.BIGNUM_AS_RAW
    if allow_inf_nan:
        rflags |= ReadFlags.ALLOW_INF_AND_NAN
    with Document.parse(raw, flags=rflags) as doc:
        return doc.write(pretty=pretty, indent=indent, flags=flags)


def load(
    fp: IO[Any],
    *,
    json5: bool = False,
    flags: int = 0,
) -> Any:
    """Deserialize a file-like object containing JSON into Python objects."""
    return loads(fp.read(), json5=json5, flags=flags)


def dump(
    obj: Any,
    fp: IO[str],
    *,
    pretty: bool = False,
    indent: Optional[Union[int, str]] = None,
    flags: int = 0,
) -> None:
    """Serialize a Python object as JSON into a file-like object."""
    fp.write(dumps(obj, pretty=pretty, indent=indent, flags=flags))
