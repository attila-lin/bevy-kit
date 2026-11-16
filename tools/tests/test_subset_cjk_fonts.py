#!/usr/bin/env python3
"""Local tests for tools/subset_cjk_fonts.py. No full CJK font is required."""

from __future__ import annotations

import hashlib
import io
import json
import sys
import tempfile
import unittest
from pathlib import Path

from fontTools.fontBuilder import FontBuilder
from fontTools.pens.ttGlyphPen import TTGlyphPen
from fontTools.ttLib import TTFont

TOOLS = Path(__file__).resolve().parents[1]
if str(TOOLS) not in sys.path:
    sys.path.insert(0, str(TOOLS))

import subset_cjk_fonts as subsetter  # noqa: E402


def _box_glyph():
    pen = TTGlyphPen(None)
    pen.moveTo((0, 0))
    pen.lineTo((500, 0))
    pen.lineTo((500, 700))
    pen.lineTo((0, 700))
    pen.closePath()
    return pen.glyph()


def write_fixture_font(path: Path, codepoints: set[int]) -> Path:
    """Write a tiny TTF covering exactly ``codepoints``. Not a CJK source."""
    glyph_order = [".notdef"]
    cmap: dict[int, str] = {}
    for code in sorted(codepoints):
        name = f"u{code:04X}"
        glyph_order.append(name)
        cmap[code] = name

    builder = FontBuilder(unitsPerEm=1000, isTTF=True)
    builder.setupGlyphOrder(glyph_order)
    builder.setupCharacterMap(cmap)
    glyphs = {".notdef": TTGlyphPen(None).glyph()}
    for name in glyph_order[1:]:
        glyphs[name] = _box_glyph()
    builder.setupGlyf(glyphs)
    builder.setupHorizontalMetrics({name: (600, 0) for name in glyph_order})
    builder.setupHorizontalHeader(ascent=800, descent=-200)
    builder.setupMaxp()
    builder.setupNameTable({"familyName": "Fixture", "styleName": "Regular"})
    builder.setupOS2()
    builder.setupPost()
    path.parent.mkdir(parents=True, exist_ok=True)
    builder.save(path)
    return path


class CollectCodepointsTests(unittest.TestCase):
    def test_includes_printable_ascii_even_from_empty_text(self) -> None:
        points = subsetter.collect_codepoints("")
        self.assertEqual(points, set(range(0x20, 0x7F)))
        self.assertIn(ord(" "), points)
        self.assertIn(ord("~"), points)
        self.assertNotIn(0x1F, points)
        self.assertNotIn(0x7F, points)

    def test_unions_characters_at_or_above_space(self) -> None:
        # CJK ideograph U+4E00 and fullwidth space are included; TAB is not.
        text = "A\t" + "\u4e00" + "\u3000"
        points = subsetter.collect_codepoints(text)
        self.assertIn(ord("A"), points)
        self.assertIn(0x4E00, points)
        self.assertIn(0x3000, points)
        self.assertNotIn(ord("\t"), points)
        self.assertTrue(set(range(0x20, 0x7F)).issubset(points))

    def test_unions_multiple_texts_and_paths(self) -> None:
        with tempfile.TemporaryDirectory() as tmp:
            root = Path(tmp)
            first = root / "en.ron"
            second = root / "zh.ron"
            first.write_text("Hello", encoding="utf-8")
            second.write_text("\u4e00\u4e8c", encoding="utf-8")
            points = subsetter.collect_codepoints_from_paths([first, second])
        self.assertIn(ord("H"), points)
        self.assertIn(0x4E00, points)
        self.assertIn(0x4E8C, points)


class HashAndOptionsTests(unittest.TestCase):
    def test_verify_sha256_accepts_match_and_rejects_mismatch(self) -> None:
        with tempfile.TemporaryDirectory() as tmp:
            path = Path(tmp) / "font.bin"
            payload = b"fixture-font-bytes"
            path.write_bytes(payload)
            expected = hashlib.sha256(payload).hexdigest()
            self.assertEqual(subsetter.verify_sha256(path, expected), expected)
            with self.assertRaisesRegex(ValueError, "checksum mismatch"):
                subsetter.verify_sha256(path, "0" * 64)

    def test_subset_options_match_product_scripts(self) -> None:
        options = subsetter.subset_options()
        self.assertEqual(options.layout_features, ["*"])
        self.assertEqual(options.name_IDs, ["*"])
        self.assertTrue(options.name_legacy)
        self.assertEqual(options.name_languages, ["*"])


class EnsureSourceTests(unittest.TestCase):
    def test_copies_cache_file_then_checks_hash(self) -> None:
        with tempfile.TemporaryDirectory() as tmp:
            root = Path(tmp)
            payload = b"cached-source"
            digest = hashlib.sha256(payload).hexdigest()
            cache = root / "cache" / "NotoSansCJKsc-Regular.otf"
            cache.parent.mkdir(parents=True)
            cache.write_bytes(payload)
            dest = root / "sources" / "NotoSansCJKsc-Regular.otf"

            def fail_retrieve(url: str, dest_path: Path) -> None:
                raise AssertionError(f"should not download {url} to {dest_path}")

            got = subsetter.ensure_source(
                dest,
                digest,
                url="https://example.invalid/font.otf",
                cache_paths=[cache],
                retrieve=fail_retrieve,
            )
            self.assertEqual(got, dest)
            self.assertEqual(dest.read_bytes(), payload)

    def test_cache_directory_uses_destination_filename(self) -> None:
        with tempfile.TemporaryDirectory() as tmp:
            root = Path(tmp)
            payload = b"dir-cache"
            digest = hashlib.sha256(payload).hexdigest()
            cache_dir = root / "font-sources"
            cache_dir.mkdir()
            (cache_dir / "Face.ttf").write_bytes(payload)
            dest = root / "out" / "Face.ttf"
            subsetter.ensure_source(dest, digest, cache_paths=[cache_dir])
            self.assertEqual(dest.read_bytes(), payload)

    def test_downloads_when_missing_and_no_cache(self) -> None:
        with tempfile.TemporaryDirectory() as tmp:
            root = Path(tmp)
            payload = b"downloaded-source"
            digest = hashlib.sha256(payload).hexdigest()
            dest = root / "sources" / "Face.ttf"
            url = "https://example.invalid/Face.ttf"

            def retrieve(fetched_url: str, dest_path: Path) -> None:
                self.assertEqual(fetched_url, url)
                Path(dest_path).parent.mkdir(parents=True, exist_ok=True)
                Path(dest_path).write_bytes(payload)

            subsetter.ensure_source(dest, digest, url=url, retrieve=retrieve)
            self.assertEqual(dest.read_bytes(), payload)

    def test_existing_dest_with_wrong_hash_does_not_redownload(self) -> None:
        with tempfile.TemporaryDirectory() as tmp:
            dest = Path(tmp) / "Face.ttf"
            dest.write_bytes(b"wrong")

            def fail_retrieve(url: str, dest_path: Path) -> None:
                raise AssertionError("must not overwrite a bad dest")

            with self.assertRaisesRegex(ValueError, "checksum mismatch"):
                subsetter.ensure_source(
                    dest,
                    "a" * 64,
                    url="https://example.invalid/Face.ttf",
                    retrieve=fail_retrieve,
                )
            self.assertEqual(dest.read_bytes(), b"wrong")

    def test_missing_without_url_raises(self) -> None:
        with tempfile.TemporaryDirectory() as tmp:
            dest = Path(tmp) / "missing.ttf"
            with self.assertRaises(FileNotFoundError):
                subsetter.ensure_source(dest, "a" * 64)


class SubsetBehaviorTests(unittest.TestCase):
    def test_subset_keeps_requested_glyphs(self) -> None:
        with tempfile.TemporaryDirectory() as tmp:
            root = Path(tmp)
            # Source covers printable ASCII plus a CJK ideograph the request
            # must drop. "C" is ASCII, so it stays in every subset.
            source = write_fixture_font(
                root / "source.ttf",
                set(range(0x20, 0x7F)) | {0x4E00, 0x4E8C},
            )
            output = root / "out.ttf"
            points = subsetter.collect_codepoints("AB")
            result = subsetter.subset_font(source, points, output, "en")
            cmap = set(TTFont(output).getBestCmap())
            self.assertTrue(output.is_file())
            self.assertEqual(result.sha256, subsetter.sha256_file(output))
            self.assertIn(ord("A"), cmap)
            self.assertIn(ord("B"), cmap)
            self.assertIn(ord(" "), cmap)
            self.assertTrue(set(range(0x20, 0x7F)).issubset(cmap))
            self.assertNotIn(0x4E00, cmap)
            self.assertNotIn(0x4E8C, cmap)

    def test_missing_glyph_fails_before_writing_output(self) -> None:
        with tempfile.TemporaryDirectory() as tmp:
            root = Path(tmp)
            # Printable ASCII plus "A" only; "\u4e00" from l10n is missing.
            source = write_fixture_font(
                root / "source.ttf",
                set(range(0x20, 0x7F)),
            )
            output = root / "out.ttf"
            points = subsetter.collect_codepoints("A" + "\u4e00")
            with self.assertRaisesRegex(ValueError, r"Missing codepoints in zh-Hans: U\+4E00"):
                subsetter.subset_font(source, points, output, "zh-Hans")
            self.assertFalse(output.exists())


class ConfigRunTests(unittest.TestCase):
    def test_run_config_uses_consumer_paths_and_hashes(self) -> None:
        with tempfile.TemporaryDirectory() as tmp:
            root = Path(tmp)
            payload_codepoints = set(range(0x20, 0x7F)) | {0x4E00}
            source = write_fixture_font(
                root / "cache" / "NotoSansCJKsc-Regular.otf",
                payload_codepoints,
            )
            digest = subsetter.sha256_file(source)
            l10n = root / "assets" / "l10n" / "zh-Hans.ron"
            l10n.parent.mkdir(parents=True)
            l10n.write_text("OK " + "\u4e00", encoding="utf-8")
            config_path = root / "font-subset.json"
            config_path.write_text(
                json.dumps(
                    {
                        "source_dir": "target/font-sources",
                        "cache_paths": ["cache"],
                        "faces": {
                            "sc": {
                                "filename": "NotoSansCJKsc-Regular.otf",
                                "sha256": digest,
                            }
                        },
                        "jobs": [
                            {
                                "locale": "zh-Hans",
                                "face": "sc",
                                "input": "assets/l10n/zh-Hans.ron",
                                "output": "assets/fonts/noto-sans-cjk-sc-zh-hans.otf",
                            }
                        ],
                    }
                ),
                encoding="utf-8",
            )
            config = subsetter.load_config(config_path, root=root)
            results = subsetter.run_config(config)
            self.assertEqual(len(results), 1)
            self.assertTrue(results[0].output.is_file())
            cmap = set(TTFont(results[0].output).getBestCmap())
            self.assertIn(0x4E00, cmap)
            self.assertIn(ord("O"), cmap)

    def test_main_requires_config(self) -> None:
        stderr = io.StringIO()
        real_stderr = sys.stderr
        try:
            sys.stderr = stderr
            with self.assertRaises(SystemExit):
                subsetter.main([])
        finally:
            sys.stderr = real_stderr


if __name__ == "__main__":
    unittest.main()
