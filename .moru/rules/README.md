# moru common rules

Rules every *moru* repository follows. The canonical copy lives in the `moru`
repository; each member repository carries a generated copy under
`.moru/rules/` and adds only its own rules in `docs/rules.md`. Any other
private repository can follow them the same way (*Using moru elsewhere*).

| Path | Purpose |
|---|---|
| `principles.md` | Priority order and the boundary / error-reporting rules |
| `style.md` | Names, document set, document shapes and formats shared by every repository |
| `language.md` | English-only, Korean ↔ English external terms, names in external APIs' messages |
| `code.md` | Code rules for any language; formatting and linting of every file |
| `dependencies.md` | External-dependency policy; development tools; machine resources |
| `testing.md` | Test doctrine; what a pass of `just verify` shows; live checks; benchmarks |
| `rust.md` | Rust: toolchain, code, crates, fuzzing, mutation testing, benchmarks |
| `python.md` | Python: toolchain, uv projects, Python in a Rust repository, dependencies, scripts |
| `documentation.md` | The reader (a Claude Code session with no prior context); evidence labels; API docs, `llms.txt`, plans |
| `security.md` | Secrets, public-repository hygiene |
| `versioning.md` | Terms (release, push, distribution), version numbers, MSRV, review, branches, commit messages, remote, release and distribution procedures |

## How these rules are written

- **Who works.** All work in moru and its members is done by Claude Code
  sessions: a **session** is one Claude Code run with its own context, and
  a fresh subagent it starts is a session of its own (an independent reviewer:
  `versioning.md#review`). The maintainer is the one person: the
  maintainer makes the decisions of *Maintainer decisions*.
- **Code and process.** Rules state what the code and the process must be
  ("public items are documented"); they name a Claude Code feature where
  that makes a rule concrete (subagents, worktrees, `@` imports).
- **Mechanical first.** A rule that can be checked is enforced by the
  compiler, a lint or a script (`just verify`), or by a release or publish
  gate (`testing.md`, *Two tiers*; `versioning.md#distribution`), so it
  holds whichever session writes the code. Checks
  catch honest mistakes — ordinary files, common git and cargo settings;
  deliberate circumvention is caught in review, not by more checking code.
  Judgment rules (comment content, test value, simplicity) are checked in
  review.
- **`CLAUDE.md` is the entry point.** Claude Code reads each repository's
  `CLAUDE.md` first: its description (optional in a private repository) and map,
  then the generated regions that import these rules and the repository's
  `docs/rules.md` (`@` imports) and give the instructions that concern Claude
  Code itself (shape: `style.md#document-set`). A rule lives in
  `.moru/rules/` or `docs/rules.md`, never only in `CLAUDE.md`.
- A repository may add rules and tighten them (e.g. "zero dependencies,
  permanently"). It may turn off only the checks its `moru.conf` can name
  with `skip` (the names `.moru/scripts/moru_conf.py` lists), each a
  maintainer decision (*Maintainer decisions*) with its reason on the line;
  any other exception is proposed in moru.

## Maintainer decisions

These are never made by a session on its own; they need the
maintainer's explicit approval:

- a release, a push and a distribution (terms: `versioning.md#terms`),
  abandoning a release, and anything that rewrites pushed history;
- loosening a common rule, or a repository diverging from one (including a
  `skip` in its `moru.conf`);
- adding a crate to a repository's `scripts/allowed-deps.txt`, a direct
  dependency to a Python project (`python.md#dependencies`), an
  advisory ignore to its `deny.toml`, or a license exception to a private
  repository's (`rust.md#dependencies`);
- deleting a crate from crates.io (`versioning.md#after-publishing`);
- an `unsafe` exception;
- supporting a platform other than Linux (`code.md`);
- changing what a repository publicly covers (its description and its
  README's *Scope*); keeping its documents current within that scope
  (`documentation.md#repository-documents`), such as listing in *Scope*
  what is implemented, needs no approval.

Approval is given for one action, when it is taken, by the maintainer to
whoever takes it: a decision passed on by another session
is not approval until the maintainer confirms it there, and of two
decisions the newer one holds. Approving a plan,
schedule or task list that contains the action, or an instruction to
continue, is not approval of it. The actions of the first item start only
from the maintainer's own request, which is that approval: a session
never asks for one or proposes one, and reports what is
ready instead: "develop passes the release gates and is ready to release"
is a report; "shall I release?" is a proposal. Development — feature
branches, reviewed merges into `develop`, squashing into one the unpushed
`develop` commits that no release tags (squashing a tagged one would
abandon the release; `versioning.md#branches` gives the limits) — needs
none of these approvals.

## Source of truth

The `moru` repository is the only source of `.moru/`: the rules
(`.moru/rules/`), the shared scripts, hooks and recipes (`.moru/scripts/`), and
the templates of what a sync writes outside `.moru/` (`.moru/templates/`): the
`moru:*` regions of `Cargo.toml`, `deny.toml`, `.gitignore`, `.gitattributes`,
`README.md`, `CLAUDE.md` and `llms.txt`, moru's hooks in
`.claude/settings.json`, and the root files `rustfmt.toml` (Rust) and, when
public, `LICENSE-*` and `SECURITY.md`. In moru `.moru/` is edited directly.
Every other repository that follows moru carries a copy of `.moru/` from the
moru release its `moru.conf` pins (`moru = v<x.y.z>`), byte for byte the same
(the scripts its kind needs), with a `.moru/MANIFEST` naming the release; there
`.moru/` holds nothing else and is never edited, and `just verify` fails if a
copy or a generated region or root file was edited, if `.moru/` holds a file of
its own, if its `.moru/MANIFEST` names another release, or if no release is
pinned. `CLAUDE.md` imports the rule files that apply to the repository's kind
(`rust.md` only where `kind` lists rust); moru, their source, imports every one.
The Claude Code hooks refuse an edit under a copy of `.moru/`, format each
edited file of the checkout `CLAUDE_PROJECT_DIR` names that git does not ignore,
and say at the start of a session which release the repository follows and
whether the git hooks are enabled
(`.moru/scripts/claude-hook.py`); the repository's own settings in
`.claude/settings.json` keep their content (a sync may lay the file out
again).

## Changing a rule

1. In the moru repository, edit `.moru/` (never a member's copy), run
   `just sync-moru` for what it generates there, and merge the change
   into its `develop`.
2. Release moru and push the release (`versioning.md#release-procedure`),
   at the maintainer's own request (*Maintainer decisions*).
3. Each member raises `moru = v<x.y.z>` in its `moru.conf`, runs
   `just sync-moru`, and commits the result after `just verify`.
4. A new member: in moru, `just new-member moru-<area> "<one-sentence
   description>"` creates it from `skeleton/` of the newest
   moru release and pins that release.

## Using moru elsewhere

Any other private repository can follow these rules the way a member does,
pinning a moru release in its `moru.conf`. It pulls moru itself; moru never
names it. A public repository that follows moru is a member: named
`moru-<area>` (`style.md#names`) and listed in moru's README and
`llms.txt`.

- `scripts/new-member.sh --private <path> "<description>"` creates a
  private one from the skeleton, pinned like a new member; its
  `moru.conf` also says `visibility = private`.
- `just sync-moru` there fetches the pinned release from GitHub and copies
  it in. A release not pushed yet is copied in from a local moru checkout
  at that release: `<moru checkout>/scripts/sync.py .` there, which
  refuses a checkout at another release. A sync refuses uncommitted
  changes to files it does not write.
- A repository without Rust, a member included, says `kind = python` in
  its `moru.conf` when it is a Python project, a uv project at the root
  (`python.md#projects`), and `kind = plain` otherwise, and imports
  `.moru/scripts/moru-plain.just` in its `justfile`. It needs no
  `Cargo.toml`, and it gets the rules, the hooks, the regions of its
  documents and every check that is not about Rust (formatting,
  structure, version, private data, drift from moru); `rust.md` does not
  apply to it. `new-member.sh` creates a Rust repository; the steps that
  turn a new one into one without Rust are in its header.
- To adopt moru in an existing repository, remove its own copies of files
  moru generates, add the `moru:*` region markers its files need (copied
  from `skeleton/`) and commit, then sync with
  `<moru checkout>/scripts/sync.py .` there (no recipe runs before the
  first sync brings the files the `justfile` imports), and run `just hooks`
  before the next commit (a sync does not enable them; `just verify`
  checks the commits made without them). Local commits no remote holds are
  checked too, older ones included, so in a repository without a remote
  those that break `versioning.md#commit-messages` or `security.md` (an
  identity that is not a `noreply` address among it) are rewritten first.
- A private repository has no public documents or license, publishes no
  crate, and is not checked for the private terms (`security.md`); the
  public-only parts of `style.md` are named there, and every other rule
  applies.
- A repository's own checks go in a `verify-local` recipe in its
  `justfile`; `just verify` runs it last. Checks to run before every push
  go in a `pre-push-local` recipe, which the `pre-push` hook runs last, on
  the working tree; checks against real services, in a `live-local`
  recipe, which `just live` runs (`testing.md#live-checks`).
