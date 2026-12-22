# moru-types

Rust library for exact values: decimal numbers, rounding, timestamps and civil
dates, with no I/O.

## Map

| Path | Purpose |
|---|---|
| `Cargo.toml` | Workspace manifest: explicit `members`, shared package metadata, `moru:lints` region (generated) |
| `crates/moru-types/` | The library crate |
| `.cargo/mutants.toml` | cargo-mutants exclusions (`just mutants`), each with the reason it cannot be caught |
| `clippy.toml` | The boundary: the `std` clock, file, network, process, thread, environment and random APIs, by name, the crate may not use |
| `fuzz/` | cargo-fuzz target for the decimal text parser (own workspace; `clippy.toml` there only stops the root one applying) |
| `justfile` | Verb interface; common recipes imported from `.moru/scripts/moru.just` (`just verify` is the gate for "done") |
| `scripts/` | This repository's lists `allowed-deps.txt`, `size-exceptions.txt`, read by the moru checks |
| `moru.conf` | How the moru common rules apply here: the moru release followed (`just sync-moru` copies it in) |
| `CHANGELOG.md` / `SECURITY.md` | Changes per version (Keep a Changelog) / vulnerability reporting |
| `deny.toml` / `rustfmt.toml` | cargo-deny config (`moru:deny` region generated; this repository's exceptions after it) / rustfmt config (generated) |
| `llms.txt` | Compact map of the repository for automated readers |
| `docs/README.md` | Project knowledge index |
| `docs/rules.md` | This repository's own rules (tighten / extend the common rules) |
| `.moru/` | **moru common rules and tooling** — generated copy of the pinned moru release (`rules/`, `scripts/`, `templates/`, `README.md`, `MANIFEST`); never edited here: changed in the `moru` repository, updated by `just sync-moru` |
| `.claude/settings.json` | Claude Code settings: moru's hooks, written by `just sync-moru` |
| `.local/` | Machine-local, gitignored scratch: notes, logs |

<!-- >>> moru:claude-rules — generated from the moru repository; do not edit here. -->
## Rules

The moru common rules imported below apply in full (which are imported
where: `.moru/rules/README.md#source-of-truth`). Generated files are never
edited by hand; `just verify` fails if they drift. Repository-specific
rules come last. `.moru/rules/releasing.md` is not imported: read it before
a release, a push, a distribution, or abandoning a release.

@.moru/rules/README.md
@.moru/rules/principles.md
@.moru/rules/style.md
@.moru/rules/language.md
@.moru/rules/documentation.md
@.moru/rules/code.md
@.moru/rules/dependencies.md
@.moru/rules/testing.md
@.moru/rules/rust.md
@.moru/rules/python.md
@.moru/rules/security.md
@.moru/rules/versioning.md
@docs/rules.md
<!-- <<< moru:claude-rules -->

<!-- >>> moru:claude-assistant — generated from the moru repository; do not edit here. -->
## Claude Code

The imported files and `.moru/rules/releasing.md` are the source of every rule.

- Work that needs no approval (`.moru/rules/README.md#maintainer-decisions`),
  such as squash-merging a reviewed feature branch into `develop` and
  deleting it, goes ahead without asking, unless the repository's own
  rules make it a maintainer decision.
- Commit messages carry no session links (`check-private.sh` rejects
  them); a `Co-Authored-By: … <noreply@anthropic.com>` trailer is allowed.
<!-- <<< moru:claude-assistant -->
