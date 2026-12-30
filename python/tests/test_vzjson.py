"""Unit tests for the vzjson Python bindings."""

import io
import math
import os
import sys
import unittest
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parents[1]))

import vzjson
from vzjson import Document, MutDocument, ReadFlags, VzJsonError, WriteFlags


def _has_cabi_library() -> bool:
    try:
        vzjson._find_library_path()
        return True
    except FileNotFoundError:
        return False


_HAS_LIB = _has_cabi_library()
_SKIP_REASON = "vzjson_cabi shared library not built yet"


class TestVzJsonConstants(unittest.TestCase):
    def test_flags_and_types(self) -> None:
        self.assertEqual(ReadFlags.NOFLAG, 0)
        self.assertTrue(ReadFlags.JSON5 & ReadFlags.ALLOW_COMMENTS)
        self.assertTrue(ReadFlags.JSON5 & ReadFlags.ALLOW_TRAILING_COMMAS)
        self.assertEqual(WriteFlags.PRETTY, 1 << 0)
        self.assertEqual(WriteFlags.ESCAPE_UNICODE, 1 << 1)
        self.assertEqual(WriteFlags.PRETTY_TWO_SPACES, 1 << 6)
        self.assertTrue(issubclass(VzJsonError, ValueError))


@unittest.skipUnless(_HAS_LIB, _SKIP_REASON)
class TestVzJsonLoadsDumps(unittest.TestCase):
    def test_cabi_version(self) -> None:
        self.assertGreaterEqual(vzjson.cabi_version(), 1)

    def test_loads_primitives(self) -> None:
        self.assertIsNone(vzjson.loads("null"))
        self.assertIs(vzjson.loads("true"), True)
        self.assertIs(vzjson.loads("false"), False)
        self.assertEqual(vzjson.loads("0"), 0)
        self.assertEqual(vzjson.loads("-42"), -42)
        self.assertEqual(vzjson.loads("18446744073709551615"), 18446744073709551615)
        self.assertAlmostEqual(vzjson.loads("3.14159"), 3.14159)
        self.assertEqual(vzjson.loads('"hello"'), "hello")

    def test_loads_nested_containers(self) -> None:
        raw = '{"a": [1, true, null, "x", {"nested": 2.5}], "b": {}}'
        parsed = vzjson.loads(raw)
        self.assertEqual(
            parsed,
            {"a": [1, True, None, "x", {"nested": 2.5}], "b": {}},
        )

    def test_loads_utf8_and_bytes(self) -> None:
        raw = '{"emoji": "🦀🚀", "jp": "日本語", "accents": "café"}'
        self.assertEqual(
            vzjson.loads(raw),
            {"emoji": "🦀🚀", "jp": "日本語", "accents": "café"},
        )
        self.assertEqual(vzjson.loads(raw.encode("utf-8"))["emoji"], "🦀🚀")

    def test_loads_json5(self) -> None:
        raw = """
        {
            // line comment
            unquoted: 'single quoted',
            /* block comment */
            trailing: [1, 2, 3,],
        }
        """
        parsed = vzjson.loads(raw, json5=True)
        self.assertEqual(parsed, {"unquoted": "single quoted", "trailing": [1, 2, 3]})

    def test_dumps_compact_and_pretty(self) -> None:
        obj = {"a": 1, "b": [True, False, None, "hi"]}
        compact = vzjson.dumps(obj)
        self.assertEqual(vzjson.loads(compact), obj)
        self.assertNotIn("\n", compact)

        pretty = vzjson.dumps(obj, pretty=True)
        self.assertIn("\n", pretty)
        self.assertEqual(vzjson.loads(pretty), obj)

        indent2 = vzjson.dumps(obj, indent=2)
        self.assertIn("\n  \"a\"", indent2)
        self.assertEqual(vzjson.loads(indent2), obj)

    def test_dumps_escape_unicode_and_inf_nan(self) -> None:
        s = vzjson.dumps({"text": "café"}, flags=WriteFlags.ESCAPE_UNICODE)
        self.assertNotIn("é", s)
        self.assertEqual(vzjson.loads(s), {"text": "café"})

        with self.assertRaises(VzJsonError):
            vzjson.dumps({"x": float("nan")})

        nan_as_null = vzjson.dumps(
            {"x": float("nan"), "y": float("inf")},
            flags=WriteFlags.INF_AND_NAN_AS_NULL,
        )
        self.assertEqual(vzjson.loads(nan_as_null), {"x": None, "y": None})

        nan_allowed = vzjson.dumps(
            {"x": float("nan")}, flags=WriteFlags.ALLOW_INF_AND_NAN
        )
        res = vzjson.loads(nan_allowed, flags=ReadFlags.ALLOW_INF_AND_NAN)
        self.assertTrue(math.isnan(res["x"]))

    def test_load_and_dump_stringio(self) -> None:
        buf = io.StringIO()
        data = {"users": [{"id": 1, "name": "Alice"}, {"id": 2, "name": "Bob"}]}
        vzjson.dump(data, buf, indent=2)
        buf.seek(0)
        loaded = vzjson.load(buf)
        self.assertEqual(loaded, data)

    def test_parse_errors(self) -> None:
        with self.assertRaises(VzJsonError) as ctx:
            vzjson.loads("{bad json")
        self.assertIsNotNone(ctx.exception.code)
        self.assertIsNotNone(ctx.exception.pos)

        with self.assertRaises(VzJsonError):
            vzjson.loads("")


@unittest.skipUnless(_HAS_LIB, _SKIP_REASON)
class TestDocumentAndMutDocument(unittest.TestCase):
    def test_document_ptr_and_write(self) -> None:
        with Document.parse('{"a":{"b":[10,20,30]},"s":"ok"}') as doc:
            self.assertGreater(doc.val_count, 0)
            self.assertEqual(doc.ptr("/a/b/1"), 20)
            self.assertEqual(doc.ptr("/s"), "ok")
            self.assertEqual(doc.to_python(), {"a": {"b": [10, 20, 30]}, "s": "ok"})
            self.assertEqual(doc.write(), '{"a":{"b":[10,20,30]},"s":"ok"}')
            self.assertEqual(doc.write_buf(), '{"a":{"b":[10,20,30]},"s":"ok"}')
            self.assertEqual(doc.ptr_write("/a/b"), "[10,20,30]")
            with self.assertRaises(KeyError):
                doc.ptr("/missing/path")

    def test_document_closed_error(self) -> None:
        doc = Document.parse("[1, 2, 3]")
        doc.close()
        doc.close()  # idempotent
        with self.assertRaises(VzJsonError):
            doc.to_python()

    def test_mut_document_ptr_set_and_remove(self) -> None:
        with Document.parse('{"a":1,"b":{"c":2}}') as doc:
            with doc.to_mut() as mdoc:
                mdoc.ptr_set("/a", 99)
                mdoc.ptr_set("/b/d", ["x", "y"])
                self.assertTrue(mdoc.ptr_remove("/b/c"))
                self.assertFalse(mdoc.ptr_remove("/nonexistent"))
                with mdoc.to_doc() as updated:
                    self.assertEqual(
                        updated.to_python(),
                        {"a": 99, "b": {"d": ["x", "y"]}},
                    )
                self.assertEqual(
                    vzjson.loads(mdoc.write()),
                    {"a": 99, "b": {"d": ["x", "y"]}},
                )

    def test_mut_document_patch_and_merge_patch(self) -> None:
        with Document.parse('{"a":"foo","b":[1,2]}') as doc:
            with doc.to_mut() as mdoc:
                with Document.parse(
                    '[{"op":"replace","path":"/a","value":"bar"},{"op":"add","path":"/b/-","value":3}]'
                ) as patch_doc:
                    mdoc.patch(patch_doc)
                self.assertEqual(
                    vzjson.loads(mdoc.write()),
                    {"a": "bar", "b": [1, 2, 3]},
                )

                with Document.parse('{"a":null,"c":42}') as merge_doc:
                    mdoc.merge_patch(merge_doc)
                self.assertEqual(
                    vzjson.loads(mdoc.write()),
                    {"b": [1, 2, 3], "c": 42},
                )


if __name__ == "__main__":
    unittest.main()
