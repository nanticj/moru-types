"""The files of the repository check-structure.py checks, read as git, grep
and the tools read them, with the findings about them and the shape tests
(moru_shapes.py) its checks are written in.
"""

import sys
import tomllib
from pathlib import Path

import moru_markdown
import moru_shapes


class Check:
    """One repository's files and the findings about them."""

    def __init__(self, root: Path) -> None:
        self.root = root
        self.failed = False

    def fail(self, message: str) -> None:
        """Print a finding to stderr; any one fails the check."""
        self.failed = True
        print(f"check-structure: {message}", file=sys.stderr)

    def exists(self, path: str) -> bool:
        """Whether the repository has this file."""
        return (self.root / path).is_file()

    def lines(self, path: str) -> list[str]:
        """The file's lines, split on LF only."""
        # Not read_text: it would also split on a lone CR.
        text = (self.root / path).read_bytes().decode("utf-8", errors="surrogateescape")
        return text.split("\n")[: -1 if text.endswith("\n") else None]

    def toml(self, path: str) -> dict:
        """The parsed TOML file; empty (and a finding) when it cannot be read or is not TOML."""
        try:
            return tomllib.loads((self.root / path).read_text(encoding="utf-8"))
        except OSError as error:
            self.fail(f"{path}: cannot be read ({error.strerror})")
        except ValueError as error:
            self.fail(f"{path}: not readable as TOML ({error})")
        return {}

    def in_order(self, path: str, order: tuple[tuple[str, str], ...]) -> None:
        """Each labelled pattern matches a line outside fenced code, in this
        order (the first match counts)."""
        lines = self.lines(path)
        prev = 0
        for label, pattern in order:
            n = moru_shapes.first_match(lines, pattern) + 1
            if not n:
                self.fail(f"{path}: missing {label}")
                continue
            if n <= prev:
                self.fail(f"{path}: {label} is out of order")
            prev = n

    def spans(self, path: str) -> None:
        """Nothing but the blocks of each span of the document (moru_shapes.SPANS)."""
        anchor, spans = moru_shapes.SPANS[path]
        lines = self.lines(path)
        for start_at, stop_at, blocks in spans:
            start = 1 if start_at is None else moru_shapes.first_match(lines, start_at)
            end = (
                len(lines)
                if stop_at is None
                else moru_shapes.first_match(lines, stop_at, max(start, 0))
            )
            if start < 0 or end < 0:
                continue  # reported as a missing part
            if (stray := moru_shapes.stray_block(lines, start, end, blocks)) >= 0:
                labels = ", ".join(label for label, _, _ in blocks)
                where = (
                    f"from {blocks[0][0]} on" if start_at else f"before '{lines[end]}'"
                )
                self.fail(
                    f"{path}:{stray + 1}: unexpected '{lines[stray]}'; {where} come only, in this order, {labels} "
                    f"and blank lines (.moru/rules/style.md#{anchor})"
                )

    def last_line_is(self, path: str, expected: str) -> None:
        """The last line that is not blank is exactly `expected`."""
        filled = [line for line in self.lines(path) if line.strip()]
        if not filled or filled[-1] != expected:
            self.fail(f"{path}: must end with '{expected}'")

    def title_is(self, path: str, expected: str) -> None:
        """The first line is exactly `expected`."""
        lines = self.lines(path)
        if not lines or lines[0] != expected:
            self.fail(f"{path}: first line must be '{expected}'")

    def one_title(self, path: str) -> None:
        """Exactly one level-1 heading (moru_markdown.headings), the title
        (.moru/rules/style.md#formats)."""
        count = sum(1 for h in moru_markdown.headings(self.lines(path)) if h.level == 1)
        if count != 1:
            self.fail(
                f"{path}: needs exactly one '# ' heading, the title (found {count})"
            )

    def sections_outside_regions(self, path: str) -> list[str]:
        """The sections outside the moru regions: the top-level level-2
        headings (moru_markdown.headings), each as `## <text>` (an underlined
        one as its text, then `(underlined)`)."""
        lines = self.lines(path)
        sections = {
            h.index: h
            for h in moru_markdown.headings(lines)
            if h.level == moru_markdown.SECTION_LEVEL and h.top
        }
        inside = False
        found = []
        # A marker in fenced code or inside an HTML block is not one.
        read = moru_markdown.marker_lines(lines)
        for i, line in enumerate(lines):
            if not read[i]:
                continue
            if line.startswith("<!-- >>> moru:"):
                inside = True
            elif line.startswith("<!-- <<< moru:"):
                inside = False
            elif not inside and i in sections:
                h = sections[i]
                found.append(
                    f"{h.text} (underlined)" if h.underlined else f"## {h.text}"
                )
        return found

    def paragraph_after_title(self, path: str, prefix: str = "") -> str:
        """The first paragraph after the title line, joined into one line; with
        a prefix (`//! `), lines lose it first and a bare `//!` is empty."""
        words: list[str] = []
        for raw in self.lines(path)[1:]:
            line = raw.removeprefix(prefix) if raw.startswith(prefix) else raw
            if prefix and raw == prefix.rstrip():
                line = ""
            if not line:
                if words:
                    break
                continue
            words.append(line)
        return " ".join(words)

    def blockquote(self, path: str) -> str:
        """The first run of `> ` lines, joined into one line."""
        words: list[str] = []
        for line in self.lines(path):
            if line.startswith("> "):
                words.append(line[2:])
            elif words:
                break
        return " ".join(words)
