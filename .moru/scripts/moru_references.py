"""The words a document or a script's comments name paths with, and which
of them are references, for check-refs.py (which resolves them).

Read:
  - Markdown (`*.md`) and llms.txt, outside fenced code: the target of each
    link `[text](target)` (inline, `[text](target "title")` or `<target>`,
    or a reference definition `[id]: target`) and each code span;
  - scripts (a `.py`, `.sh` or `.just` file, a `justfile`, a `.toml`, or
    a shebang): their comment lines (`#`, the shebang line excepted), and
    in Python the docstrings too: each code span, and every other word,
    the punctuation around it dropped.
Not read: a link written in HTML (`<a href>`), a target holding
parentheses (`a_(b).md`), a footnote (`[^1]: text`) and a link in a code
span. A link in an indented code block or an HTML block (`<details>`) is
read, and reported when it names nothing (a false positive): write such
code in a fence.

A link's target is a reference whatever it holds, unless it is a URL (a
scheme such as `https:` or `mailto:`). Any other word is one when, once a
`file:line`'s line (or range) is dropped (`README.md:10` names
`README.md`), it has no space, no glob, placeholder, variable or
punctuation character that a path here does not hold (`*?<>{}$~|`, `\\`,
`@=,;`, quotes and curly quotes, parentheses, brackets, `...`, `…`), is not
a URL, an absolute path, an option (a leading `-`) or a path that starts
with `../` (whose base is the sentence's), and either
  - names a Markdown file by name alone (`SECURITY.md`, `testing.md`),
    with or without an anchor;
  - is a path of two parts or more whose first part the repository holds
    (`scripts/…`, in one of the places check-refs.py reads it from), or
    that starts with `./` (read from the file's own directory alone, as a
    link is);
  - or, in a code span, is a path of two parts or more whose last part
    has one of the file extensions in EXTENSIONS or that ends with `/` (a
    first part like a host name, `example.com/`, excepted).
A directory named alone (`release/`), read in the context of its
sentence, and any other one-part name (`Cargo.toml`, often a member's)
are not references. Nor is a file of another project, cited as
`<project>:<path>` (.moru/rules/documentation.md#evidence): a word that
starts with a name of letters, digits, `.`, `_` and `-`, beginning with a
letter, then a colon and anything but a digit, `/` or `:`
(`rustls:src/lib.rs:12`; not `std::fs` or `C:/x`, read like any other
path). By design, a word of a comment's prose whose first part the
repository does not hold is read as prose ("and/or", "src/dist/"), so a
path there under a directory that is gone is not found: a path meant to
be checked is written as a code span.
"""

import ast
import io
import re
import tokenize
from collections.abc import Iterator
from pathlib import Path

import moru_markdown

EXTENSIONS = frozenset(
    [
        "md",
        "py",
        "sh",
        "toml",
        "txt",
        "json",
        "just",
        "rs",
        "lock",
        "yml",
        "yaml",
        "conf",
        "cfg",
        "ipynb",
    ]
)
# A reference definition: `[id]: target`, at most three spaces in.
DEFINITION = re.compile(r"^ {0,3}\[(?!\^)[^\]]+\]:[ \t]*(<[^<>\n]*>|\S+)")
# A link's target, bare or in `<…>`, with an optional title after it.
LINK = re.compile(r"""\]\(\s*(<[^<>\n]*>|[^()\s]+)(?:\s+(?:"[^"]*"|'[^']*'))?\s*\)""")
# A URL's scheme (`https:`, `mailto:`).
SCHEME = re.compile(r"[A-Za-z][A-Za-z0-9+.-]*:")
# A Markdown file named alone, with or without an anchor.
BARE_MD = re.compile(r"[\w.\-]+\.md(?:#[\w\-]+)?")
SPAN = re.compile(r"`([^`\n]+)`")
# The punctuation before and after a word of prose, not part of a path (a
# path may start with a dot).
# Curly quotes (U+2018, U+2019, U+201C, U+201D) count as straight ones.
CURLY = "\u2018\u2019\u201c\u201d"
OPENING = "(['\"\u2018\u201c"
CLOSING = ")],.;:'\"!?\u2019\u201d"
NOT_A_PATH = re.compile(rf"[\s*?<>{{}}$~|\\@=,;'\"()\[\]…{CURLY}]|://|\.\.\.")
# A line or a range after a file (`file:line`, .moru/rules/documentation.md#evidence):
# the file is what is checked.
LINE_SUFFIX = re.compile(r":\d+(?:[-\u2013:]\d+)?$")
# Another project's file, `<project>:<path>` (.moru/rules/documentation.md#evidence),
# tried once the line is dropped: a crate or repository name, never a path.
OUTSIDE = re.compile(r"[A-Za-z][A-Za-z0-9_.-]*:[^\d/:]")
ANCHORED_MD = re.compile(r"[\w.\-/]*\.md#[\w\-]+")
# A first component that names a host, not a file (`example.com/x`).
HOST = re.compile(r"[\w-]+(\.[\w-]+)+")
SHEBANG = re.compile(r"#!")
# A path a code span names without a known first part has at least this
# many parts (a directory named alone is read in its sentence's context).
MIN_PARTS = 2


def markdown_words(lines: list[str]) -> Iterator[tuple[int, str, str]]:
    """(line, word, kind) of a Markdown file: link targets (`link`) and code
    spans (`span`) outside fenced code."""
    for number, (line, inside) in enumerate(
        zip(lines, moru_markdown.fenced(lines), strict=True), start=1
    ):
        if inside:
            continue
        links = [match[1] for match in LINK.finditer(SPAN.sub(" ", line))]
        definition = DEFINITION.match(line)
        for target in links + ([definition[1]] if definition else []):
            yield number, target[1:-1] if target.startswith("<") else target, "link"
        for match in SPAN.finditer(line):
            yield number, match[1], "span"


def comment_lines(name: str, text: str) -> Iterator[tuple[int, str]]:
    """(line, text) of a script's comments, and of a Python file's
    docstrings."""
    lines = text.splitlines()
    python = name.endswith(".py") or (bool(lines) and "python" in lines[0])
    if python:
        yield from python_comments(text)
        return
    for number, line in enumerate(lines, start=1):
        stripped = line.lstrip()
        if stripped.startswith("#") and not (number == 1 and SHEBANG.match(line)):
            yield number, stripped


def python_comments(text: str) -> Iterator[tuple[int, str]]:
    """A Python file's comments and docstrings, by line; a file that does
    not parse yields its comment lines read as text."""
    try:
        tree = ast.parse(text)
        tokens = list(tokenize.generate_tokens(io.StringIO(text).readline))
    except (SyntaxError, tokenize.TokenError):
        for number, line in enumerate(text.splitlines(), start=1):
            if line.lstrip().startswith("#") and number > 1:
                yield number, line
        return
    for token in tokens:
        if token.type == tokenize.COMMENT and token.start[0] > 1:
            yield token.start[0], token.string
    for node in ast.walk(tree):
        if isinstance(
            node, (ast.Module, ast.ClassDef, ast.FunctionDef, ast.AsyncFunctionDef)
        ):
            body = node.body
            if (
                body
                and isinstance(body[0], ast.Expr)
                and isinstance(body[0].value, ast.Constant)
                and isinstance(body[0].value.value, str)
            ):
                first = body[0].lineno
                for offset, line in enumerate(body[0].value.value.splitlines()):
                    yield first + offset, line


def script_words(name: str, text: str) -> Iterator[tuple[int, str, str]]:
    """(line, word, kind) of a script's comments: code spans (`span`), and
    every other word (`prose`), the punctuation around it dropped."""
    for number, line in comment_lines(name, text):
        for match in SPAN.finditer(line):
            yield number, match[1], "span"
        for word in SPAN.sub(" ", line).split():
            yield number, word.lstrip(OPENING).rstrip(CLOSING), "prose"


def is_script(name: str, first: str) -> bool:
    """Whether the file is read for its comments."""
    return (
        name.endswith((".py", ".sh", ".just", ".toml"))
        or Path(name).name == "justfile"
        or first.startswith("#!")
    )


def reference(written: str, kind: str, bases: list[Path]) -> str | None:
    """The path a word of the kind `span` or `prose` names, its `file:line`
    line dropped, or None when it is not a reference (the header); the
    word's first part is looked for in the bases."""
    word = LINE_SUFFIX.sub("", written)
    if OUTSIDE.match(word) or not is_path(word, bases, formatted=kind != "prose"):
        return None
    return word


def is_url(target: str) -> bool:
    """Whether a link's target is a URL, not a reference."""
    return SCHEME.match(target) is not None


def is_path(word: str, bases: list[Path], *, formatted: bool) -> bool:
    """Whether a word other than a link's target names a path (the header)."""
    if not word or NOT_A_PATH.search(word) or word.startswith(("/", "../", "-")):
        return False
    if ANCHORED_MD.fullmatch(word) or BARE_MD.fullmatch(word):
        return True
    path = word.split("#", 1)[0]
    parts = path.rstrip("/").split("/")
    if "/" not in path or parts[0] in ("", ".."):
        return False
    if parts[0] == ".":
        return len(parts) > 1
    if any((b / parts[0]).exists() for b in bases):
        return True
    if not formatted or len(parts) < MIN_PARTS or HOST.fullmatch(parts[0]):
        return False
    last = parts[-1]
    has_extension = "." in last and last.rsplit(".", 1)[1] in EXTENSIONS
    return path.endswith("/") or has_extension
