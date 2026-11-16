#!/usr/bin/env python3
"""Subset CJK fonts from l10n codepoints plus ASCII.

This is the shared implementation extracted from relic-seeker
``tools/subset-fonts.py`` and wujindian ``tools/subset_fonts.py``. Product
repos keep their own paths, locale lists, and font hashes in a config file
or a thin wrapper. This repository does not bundle Noto CJK fonts.

Validated common core:

- Noto Sans CJK tag Sans2.004 (consumers pass the URL and sha256)
- fontTools options: layout_features/name_IDs/name_languages = ["*"],
  name_legacy = True, TTFont(recalcTimestamp=False)
- Codepoints: printable ASCII U+0020..U+007E, union every character in the
  l10n inputs whose codepoint is >= U+0020 (raw text; not a RON parser)
- Fail if the source face is missing any requested glyph

See ``tools/README.md`` for adoption and documented script divergences.
"""

from __future__ import annotations

from dataclasses import dataclass
import argparse
import hashlib
import json
import shutil
import sys
import urllib.request
from pathlib import Path
from typing import Callable, Iterable, Sequence

from fontTools import subset
from fontTools.ttLib import TTFont

# Printable ASCII, inclusive range matching both product scripts
# (``range(0x20, 0x7F)`` / ``range(0x20, 0x7f)``).
ASCII_CODEPOINTS = frozenset(range(0x20, 0x7F))

UrlRetrieve = Callable[[str, Path], object]


@dataclass(frozen=True)
class FontFace:
    """One upstream face. Hashes and URLs come from consumer config."""

    name: str
    filename: str
    sha256: str
    url: str | None = None


@dataclass(frozen=True)
class SubsetJob:
    """One output font, built from one face and one or more text inputs."""

    locale: str
    face: str
    inputs: tuple[Path, ...]
    output: Path


@dataclass(frozen=True)
class SubsetConfig:
    root: Path
    source_dir: Path
    cache_paths: tuple[Path, ...]
    faces: dict[str, FontFace]
    jobs: tuple[SubsetJob, ...]


@dataclass(frozen=True)
class SubsetResult:
    locale: str
    output: Path
    glyph_count: int
    size: int
    sha256: str


def collect_codepoints(*texts: str) -> set[int]:
    """Return printable ASCII union every codepoint >= U+0020 in ``texts``."""
    points = set(ASCII_CODEPOINTS)
    for text in texts:
        points.update(ord(char) for char in text if ord(char) >= 0x20)
    return points


def collect_codepoints_from_paths(paths: Sequence[Path]) -> set[int]:
    texts = [path.read_text(encoding="utf-8") for path in paths]
    return collect_codepoints(*texts)


def sha256_file(path: Path) -> str:
    return hashlib.sha256(path.read_bytes()).hexdigest()


def verify_sha256(path: Path, expected: str) -> str:
    digest = sha256_file(path)
    if digest != expected:
        raise ValueError(f"Upstream font checksum mismatch: {path} ({digest})")
    return digest


def subset_options() -> subset.Options:
    """Return the fontTools options shared by both product scripts."""
    options = subset.Options()
    options.layout_features = ["*"]
    options.name_IDs = ["*"]
    options.name_legacy = True
    options.name_languages = ["*"]
    return options


def missing_codepoints(font: TTFont, points: Iterable[int]) -> set[int]:
    return set(points) - set(font.getBestCmap())


def require_coverage(font: TTFont, points: Iterable[int], label: str) -> None:
    missing = missing_codepoints(font, points)
    if missing:
        sample = ", ".join(f"U+{code:04X}" for code in sorted(missing)[:10])
        raise ValueError(f"Missing codepoints in {label}: {sample}")


def _default_retrieve(url: str, dest: Path) -> object:
    return urllib.request.urlretrieve(url, dest)


def _resolve_cache(cache: Path, filename: str) -> Path | None:
    if cache.is_file():
        return cache
    candidate = cache / filename
    if candidate.is_file():
        return candidate
    return None


def ensure_source(
    dest: Path,
    expected_sha256: str,
    url: str | None = None,
    cache_paths: Sequence[Path] = (),
    retrieve: UrlRetrieve | None = None,
) -> Path:
    """Make sure ``dest`` exists and matches ``expected_sha256``.

    If ``dest`` is missing, copy the first existing cache path (a file, or a
    directory containing the destination filename), then download ``url`` if
    still missing. A checksum mismatch is always a hard failure; this does
    not re-download over an existing dest.
    """
    dest = Path(dest)
    dest.parent.mkdir(parents=True, exist_ok=True)
    if not dest.exists():
        for cache in cache_paths:
            found = _resolve_cache(Path(cache), dest.name)
            if found is not None:
                shutil.copy2(found, dest)
                break
    if not dest.exists():
        if not url:
            raise FileNotFoundError(
                f"Source font not found and no URL given: {dest}"
            )
        retriever = retrieve or _default_retrieve
        retriever(url, dest)
    verify_sha256(dest, expected_sha256)
    return dest


def subset_font(
    input_path: Path,
    points: Iterable[int],
    output_path: Path,
    label: str,
) -> SubsetResult:
    points = set(points)
    font = TTFont(input_path, recalcTimestamp=False)
    require_coverage(font, points, label)
    sub = subset.Subsetter(options=subset_options())
    sub.populate(unicodes=points)
    sub.subset(font)
    output_path = Path(output_path)
    output_path.parent.mkdir(parents=True, exist_ok=True)
    font.save(output_path)
    return SubsetResult(
        locale=label,
        output=output_path,
        glyph_count=len(font.getBestCmap()),
        size=output_path.stat().st_size,
        sha256=sha256_file(output_path),
    )


def _as_path(root: Path, value: str | Path) -> Path:
    path = Path(value)
    if path.is_absolute():
        return path
    return root / path


def load_config(path: Path, root: Path | None = None) -> SubsetConfig:
    """Load a consumer JSON config. Paths are resolved against ``root``."""
    data = json.loads(Path(path).read_text(encoding="utf-8"))
    if root is None:
        raw_root = data.get("root")
        root = Path(raw_root) if raw_root else Path.cwd()
    root = Path(root).resolve()

    faces: dict[str, FontFace] = {}
    for name, spec in data["faces"].items():
        faces[name] = FontFace(
            name=name,
            filename=spec["filename"],
            sha256=spec["sha256"],
            url=spec.get("url"),
        )

    jobs: list[SubsetJob] = []
    for job in data["jobs"]:
        inputs = job.get("inputs")
        if inputs is None:
            single = job.get("input")
            if single is None:
                raise ValueError(f"Job {job!r} is missing inputs")
            inputs = [single]
        jobs.append(
            SubsetJob(
                locale=job["locale"],
                face=job["face"],
                inputs=tuple(_as_path(root, item) for item in inputs),
                output=_as_path(root, job["output"]),
            )
        )

    cache_raw = data.get("cache_paths", [])
    return SubsetConfig(
        root=root,
        source_dir=_as_path(root, data.get("source_dir", "target/font-sources")),
        cache_paths=tuple(_as_path(root, item) for item in cache_raw),
        faces=faces,
        jobs=tuple(jobs),
    )


def run_config(
    config: SubsetConfig,
    retrieve: UrlRetrieve | None = None,
) -> list[SubsetResult]:
    results: list[SubsetResult] = []
    sources: dict[str, Path] = {}
    for name, face in config.faces.items():
        dest = config.source_dir / face.filename
        sources[name] = ensure_source(
            dest,
            face.sha256,
            url=face.url,
            cache_paths=config.cache_paths,
            retrieve=retrieve,
        )
    for job in config.jobs:
        if job.face not in sources:
            raise KeyError(f"Unknown face {job.face!r} for locale {job.locale}")
        points = collect_codepoints_from_paths(job.inputs)
        results.append(
            subset_font(sources[job.face], points, job.output, job.locale)
        )
    return results


def _print_results(results: Sequence[SubsetResult]) -> None:
    for item in results:
        print(
            f"{item.locale}: {item.glyph_count} glyphs, "
            f"{item.size} bytes, {item.sha256}"
        )


def main(argv: Sequence[str] | None = None) -> int:
    parser = argparse.ArgumentParser(
        description=(
            "Subset CJK fonts from l10n codepoints plus ASCII. "
            "Pass a product-repo JSON config; this script does not ship fonts."
        )
    )
    parser.add_argument(
        "--config",
        required=True,
        type=Path,
        help="JSON config with faces, jobs, and optional cache paths",
    )
    parser.add_argument(
        "--root",
        type=Path,
        default=None,
        help="Resolve relative paths against this directory (default: cwd)",
    )
    args = parser.parse_args(argv)
    config = load_config(args.config, root=args.root)
    _print_results(run_config(config))
    return 0


if __name__ == "__main__":
    sys.exit(main())
