# Versioning, branches and releases

## Terms

Said of a repository that follows moru, these words have one meaning each
in every moru document (a tool's release, such as the latest stable
release of a language, and cargo's release profile keep their own):

- **Release** — `main` fast-forwarded to `develop` (or to a hotfix) and
  tagged `v<x.y.z>` (annotated), locally. Releasing sends nothing off the
  machine; a release can be abandoned until it is pushed or deployed
  (*Distribution*).
- **Push** — sending refs to the GitHub remote; pushed content is treated
  as exposed, in a private repository too (`security.md`).
- **Distribution** — making a release available outside git:
  **publishing** a crate of a pushed release to crates.io
  (`just publish`) or **deploying** private code, from a release pushed
  or still local.

Each starts only from the maintainer's own request
(`README.md#maintainer-decisions`).

## Version numbers

Cargo-flavoured SemVer (see the Cargo book, *SemVer Compatibility*). Before
1.0 the leftmost non-zero component is the breaking one:

| Change | Before 1.0 (`0.MINOR.PATCH`) | From 1.0 |
|---|---|---|
| Breaking | MINOR (0.1 → 0.2) | MAJOR |
| Compatible addition | PATCH | MINOR |
| Bug or security fix | PATCH | PATCH |

Commit types: `feat`, `fix`, `perf`, `refactor`, `docs`, `test`, `chore`;
`!` after the type (`feat!`) or a `BREAKING CHANGE:` footer marks a breaking
change. Before 1.0, a breaking change bumps MINOR and every other change
PATCH.

Breaking includes: removing or changing any public item, removing a feature,
raising the MSRV, and changing behaviour callers rely on (rounding, error
variants returned, wire output). Additions stay non-breaking through
`#[non_exhaustive]` (`rust.md#code`) and wrapped external types
(`dependencies.md`). A public item of a published version that is
replaced is first marked `#[deprecated(since = "<x.y.z>", note = "<what to
use instead>")]` in a release, and removed only in a later breaking one.
In moru, which has no API, a change is breaking when it makes a member's
`just verify` fail until the member changes its own files. A repository
that has no API and that nothing else depends on (a store of files) has no
breaking change: before 1.0, every change bumps PATCH.

This repository's version is the newest `CHANGELOG.md` section, and in Rust
also `[workspace.package] version` in the root `Cargo.toml`, in Python
`[project] version` in `pyproject.toml`, which must equal it. Sibling
*moru* repositories version independently.

## MSRV

`rust-version` in the root `Cargo.toml`, as `<major>.<minor>`: the newest
stable Rust (`rust.md#toolchain`) when it was last set, checked by
`just msrv` before a release. It is raised to the newest stable only in a
MINOR (pre-1.0) release, recorded in `CHANGELOG.md`, and never lowered.

## Review

Every change is reviewed before it merges into `develop` by a reviewer who
did not write it: a separate Claude Code session given the diff and the
rules, not the author's reasoning — a fresh subagent counts, and a fork
of the author's session, which carries its reasoning, does not; a
reviewer's instructions may name what to check, such as wording to
search for, but not why the change is right. The reviewer:

- runs `just verify` in a fresh scratch copy on disk (`mktemp -d -p <dir>`
  with a directory on disk outside the repository: builds keep off a
  RAM-backed `/tmp`, and cargo and clippy read `.cargo/config.toml` and
  `clippy.toml` from every directory above the copy; in moru
  also in copies of the members, each with `moru = v<version on develop>`
  in its `moru.conf`, synced with `scripts/sync.py <member>...` from a moru
  copy where the reviewer has made an annotated tag of that version; when
  `develop` depends on another member's local checkout by path, that
  checkout cloned beside the copy at its `develop`), never in the tree
  under review, and
  checks that each fix's regression test fails without the fix and passes
  with it (`testing.md`); there the warning that the hooks are not enabled
  is expected, since a clone does not carry them, and the checks of the
  unpushed commits find no commits to check, since the clone's
  remote-tracking branches hold all of them: those run in the author's
  own `just verify` and on push;
- runs there too the release-tier checks that cover the changed code
  (`testing.md`: in Rust the release gates, such as `just mutants` for
  changed library code; in moru, `just verify-release` when
  `tests/release/` covers the changed scripts);
- reads what the change promises and how it is checked (contracts, tests,
  reference values, tolerances, budgets, exclusions, lint settings) before
  the code that meets it, and treats as a bug a check weakened without a
  reason that holds, or a test or fuzz target removed while it still
  protects something (`testing.md`, *A check is not weakened to get a pass*
  and the item after it);
- reads each changed file whole, with its callers, as new code, looking
  for ways to break it, and searches the repository for the same bug
  elsewhere, which is fixed wherever it occurs; in a change that syncs
  moru, the copies are checked by a sync from the pinned release that
  writes nothing (`scripts/sync.py --check <member>` from a moru checkout
  at that release), and only the repository's own files are read;
- checks the judgment rules (comments, test value, simplicity,
  documentation, commit message) and the acceptance criteria;
- searches the whole repository (documents, plans, comments, error
  messages, test names, the changelog) for each name, value, bound or
  behaviour the change alters or removes, to find any statement it
  leaves wrong (`documentation.md#principles`, *Changes update every
  statement*);
- searches for logic the change duplicates, in the change and in the code
  it touches, and asks for it to be shared (`code.md`);
- reproduces each finding or reports it as a suspicion; a deliberate way
  around a check is not a defect of the check
  (`README.md#how-these-rules-are-written`), but a change that uses one
  is;
- passes a change only on positive evidence (a test, a reproduction,
  `file:line`), reports what it could not settle, and labels its claims
  (`documentation.md#evidence`);
- blocks a change only for a bug or other correctness or security defect
  (`principles.md`).

In a repository that holds secrets on purpose (`skip = private`,
`security.md`), every scratch copy or clone — for a review or a release —
is made under its own `.local/` (gitignored), with mode `700`
(`mktemp -d -p .local` sets it) and with `umask 077`
(`(umask 077; git clone …)`), and deleted when done, so the secrets are
not copied to a shared temporary directory. Such a copy is inside the
repository, so the main tree's `.cargo/config.toml` and `clippy.toml`
apply to it as well: while it is checked, the main tree has no dev-link
and is on `develop` or the branch under review.

A finding is a **bug** when an ordinary input or setup gives a wrong
result: a check that passes when it should fail, correct work refused,
data lost, or a security defect; so is a statement the change makes or
leaves wrong. Anything else is a **nit**: wording, a message that is
unclear but not wrong, a rare setup that fails with a clear error, or a
false positive in an unusual case with an obvious workaround.

Fixes are reviewed again the same way, over the whole change against
`develop`, not only the fix; the author reproduces a finding before acting
on it. Review ends with the first round that finds no bug. A nit is fixed
in the change when the fix is small and safe, with a regression test when
it changes code; otherwise it is left, with its reason where the next
session reads it (a comment beside the code, or the rule), and is not
raised again while that reason holds. When three review rounds have
each found that a fix did not hold (the same bug remains) or that it
brought a new bug, the work stops and goes to the maintainer with the
findings and a recommendation; a round whose bugs are all in code the
earlier fixes did not touch, while every fix holds, does not count. For
example: round 1 finds bug A; round 2 finds A fixed and a new bug B in
another file (does not count); round 3 finds that the fix for B broke C
(counts, as would A still open).

An **audit** — a bug hunt over the whole repository, not a change — is made at
the maintainer's request: one pass, with the scripts split into areas (for
example sync, hooks, guard) and two reviewers each, working apart: one tries
the area's inputs and setups, the other reads the rules the area enforces
against its code. Each is given the repository's catalogue of setups and bug
classes, when it keeps one (in moru, `tests/scenarios.md`), tries every item
that applies to the area, and reports which it tried and which it could not.
A bug of a class the catalogue does not list adds that class to it, and every
bug's class is searched for in all of the repository's code, not only in the
area it was found in. The findings become one change, reviewed as *Review*
describes; code the audit covered is not audited again until the maintainer
asks for the next audit.

## Branches

| Branch | Role | Rules |
|---|---|---|
| `main` | Released state only | Points only at a tagged release. Never committed to directly. Default branch on GitHub |
| `develop` | Integration | Always passes `just verify`. One squash commit per task, merged only after an independent review; a hotfix arrives as a merge of `main` instead (*Release procedure*). The unpushed commits may be squashed into one, on top of what is pushed (or of the newest release still local, or of the newest merge of `main`) and without touching it, while no release tags them (development: `README.md#maintainer-decisions`), typed by the largest bump among them |
| `feature/<slug>` | One task | From `develop`, squash-merged back into `develop`, then deleted. Local only |
| `hotfix/<slug>` | Urgent fix to a release | From `main`; released, then merged into `develop` as *Release procedure* describes; `develop` moves on to the following PATCH version if it carried that one. Local only |

One session works on a branch at a time. Sessions that work at the same
time use separate worktrees (`git worktree add`; Claude Code puts its own
in `.claude/worktrees/`, which moru's `.gitignore` region ignores),
outside the working tree or in a directory git ignores, so no session's
files show as another's changes. A worktree inside the working tree reads
the main tree's `.cargo/config.toml` and `clippy.toml` (cargo and clippy
look in every directory above), so while it is used the main tree has no
dev-link.

`develop` carries the latest released version until the first task after a
release raises the version (*Version numbers*) and opens its `## [<x.y.z>]`
section in `CHANGELOG.md`, which may stay empty until a task adds an entry; the
tag, not the changelog, records a release. Each later task adds its entry, if it
has one to record, and raises the version, heading included, if it needs a
larger bump. `.moru/scripts/check-version.py` (in `just verify`, unless
`skip = version`) fails if the newest changelog section differs from the
version, or if a commit that is not a release does not carry a version above
the highest release tag.

## Commit messages

- Subject: `<type>: <summary>` or `<type>!: <summary>` (types in *Version
  numbers*), imperative, at most 72 characters. The `commit-msg` hook
  checks it, and `pre-push` checks the recorded subject of every commit
  pushed, as `just verify` does for the local commits of HEAD, `main` and
  `develop` no remote holds (`.moru/scripts/check-commit-msg.sh`, which
  lists the subjects git writes itself, such as a merge's, that are
  exempt).
- No body: only these trailers may follow the subject, in any case:
  `Co-Authored-By:`, `Signed-off-by:`, `BREAKING CHANGE:` (or
  `BREAKING-CHANGE:`), a long one continued on indented lines. The reason
  for a change goes where a reader of the code finds it — a comment,
  `docs/design/` or `CHANGELOG.md`; a breaking change is marked as
  *Version numbers* says. `pre-push` checks the recorded message of every
  commit pushed, except under an exempt subject.

## What goes to the remote

Only `main`, `develop` and release tags `v<x.y.z>`. Feature and hotfix
branches stay local.

- Push only finished work: a change that spans several commits or
  repositories is completed locally and pushed once; a moru release
  first, then the members that pin it, since `just sync-moru` fetches the
  pinned release from GitHub.
- Push explicit refs: `git push origin develop`; a release as in *Release
  procedure*.
- Never `git push --all` or `git push --tags`.
- Pushed work is undone with `git revert`, fixing forward; never by
  rewriting what was pushed, except as the next bullet allows.
- A force push (`--force-with-lease`, on the named ref) or the deletion of
  a remote branch or tag is made only at the maintainer's own request for
  that push (it rewrites pushed history: `README.md#maintainer-decisions`).
  `pre-push` refuses a deletion unless `MORU_PUSH_DELETE`, and a rewrite
  unless `MORU_PUSH_FORCE`, set on that push command, names that ref in
  full (`refs/heads/<branch>` or `refs/tags/<tag>`).
- GitHub rulesets, set by the maintainer, back this up: only `main`,
  `develop` and `v*` may be created.

## Release procedure

The version and its changelog section are already on `develop` (raised by
the first change after the previous release), so a release adds no commit.

1. In a fresh clone of `develop`, so that only committed files count:
   in Rust, `just verify` and the release gates pass (`testing.md`, *Two
   tiers*); in a repository without Rust (`kind = python` or `plain`),
   `just verify`; in moru, `just verify-release`. A private
   repository that depends on local moru checkouts by path
   (`rust.md#dependencies`) clones them beside it, at their release tags.
2. On `main` (a repository without one, such as a new member, creates it
   here: `git branch main develop`), `git merge --ff-only develop` and
   `git tag -a v<x.y.z> -m "<repository> v<x.y.z>"`; switch back to
   `develop`.

A hotfix squashes `hotfix/<slug>` (from `main`) into one commit that passes
step 1 in a fresh clone of that branch; `main` is fast-forwarded to it and
tagged (step 2), and `develop` merges `main` (`git merge main`, not a
squash), so it holds the released commit and the next release still
fast-forwards `main`. In the merge, `develop` keeps its own version, raised
to the following PATCH when it carried the hotfix's (*Branches*), and adds
the hotfix's changelog section below its own.

The release is pushed or abandoned at once, each only at the maintainer's
own request; a release of private code may instead stay local once it is
deployed (*Distribution*). A session reports a release left local; one
neither pushed nor deployed goes stale once `develop` moves on.

- **Push:** `git push --atomic origin develop main v<x.y.z>` — all three
  or none — after the maintainer has seen the tag and the changelog
  section; the tags of earlier releases still local (deployed) go in the
  same push, except those built against local checkouts by path, which
  no remote takes (*Distribution*).
- **Abandon:** from `develop`, `git tag -d v<x.y.z>` and
  `git branch -f main <previous>`, where `<previous>` is the newest
  release still local (deployed), or else `origin/main`; with neither,
  `git branch -D main` instead. For a hotfix, also undo its merge into
  `develop`. A local tag left behind still counts for
  `.moru/scripts/check-version.py` as the highest release. A deployed
  release is never abandoned. An abandoned release may be cut again at the
  same version from `develop` as it then is; whoever took the abandoned
  one takes the new one: every member that synced an abandoned moru
  release syncs the new one, which `scripts/sync.py --check` in moru
  shows (its `MANIFEST` names the commit it was synced from).

## Distribution

Always from a release tag on `main`. Not every release is distributed.

- **Publish** a public crate to crates.io (a public Python repository
  publishes nothing yet: `python.md#projects`) from a release already
  pushed, so the published code matches a tag anyone can check: check out
  `v<x.y.z>`, run `just semver` (`cargo semver-checks`: the version bump
  matches the changes since the last published version; a crate not on
  crates.io yet, at its first publish, has none, and is named and left
  out), `just publish-dry <crate>`, then `just publish <crate>`. A repository
  with several crates (`style.md#names`) publishes all of them at the
  release's version, each after the crates it depends on (the core
  first), so a dry run finds its dependencies published.
- **Deploy** private code internally: installed and run from a release
  tag, never from `develop` or an untagged commit, after its tests pass
  in a checkout of that tag on the machine it runs on (`just test` in
  Rust, and the tests in `verify-local`): built for that machine
  only, and tested on its own hardware. The release need not be pushed:
  the remote adds only a backup and exposure (`security.md`). A release
  not pushed reaches another machine without the remote (an ssh remote of
  the repository, `git bundle`). Once deployed, the release is
  never abandoned and its tag never moves, so what runs stays traceable
  to it; until it is pushed, it exists only on the disks that hold it.
  It may build against local moru checkouts by path, each at its release
  tag (`rust.md#dependencies`): those releases count as deployed with it,
  and the checkout on the machine it runs on has them beside it, at the
  same relative paths and tags, which `.moru/scripts/check-lock.py
  --release` checks there before the tests. The `pre-push` hook refuses
  such a release on any remote, also when it is pushed later with a newer
  one (`.moru/scripts/check-paths.py`), so that machine fetches it or
  takes a `git bundle`.

## After publishing

- A mistake in a published version is fixed forward with a new version: a
  single version cannot be deleted, only yanked (Verified:
  <https://doc.rust-lang.org/cargo/reference/publishing.html>, 2026-12-19).
  crates.io lets an owner delete a whole crate, with all its versions, under
  conditions (Verified: <https://crates.io/policies>, 2026-12-19); only the
  maintainer does that (`README.md#maintainer-decisions`).
- `cargo yank` only for a security issue or a build that cannot work; the
  advisory names the fixed version.
- Which versions receive security fixes: `SECURITY.md`.

## 1.0

When the public API has stayed unchanged across several releases of real
use. Until then, 0.x is free to improve.
