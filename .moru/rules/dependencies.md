# Dependencies

Few external dependencies, each one justified (`principles.md`). In Rust
`just deps` enforces it (`rust.md#dependencies`); a Python dependency is
checked in review, and a new direct one needs the maintainer
(`python.md#dependencies`).

- External packages are allowed only where an in-house version would be
  less safe or less correct (async runtime, TLS, key-handling
  cryptography) or for pure interop (serialization).
- A package is proposed only after checking it is the one meant: its exact
  name, its repository and its publisher (a look-alike name can be a
  squatted copy).
- **No external package's types in the public API.** Wrap them, so
  upgrading a dependency is never a breaking change for users. The
  exception is a crate of another moru member that the design doc names
  (`principles.md`, *Independent members*), whose types the family shares:
  a breaking change of that crate is then a breaking change of this
  repository too.
- Test-only dependencies are allowed when a test genuinely needs one;
  prefer writing the helper. They are reviewed when added.

## Development tools

- **Machine prerequisites**, installed on Debian by `just machine` in the
  moru repository (`scripts/machine.sh`; on another distribution, by the
  machine's own setup): `git`, `curl`, `tar`, `sha256sum`, `pgrep`
  (procps), `flock` (util-linux), `gcc` and `g++` (build-essential: the
  linker, and crates that build C or C++ code, such as cargo-fuzz's
  `libfuzzer-sys`), `rustup` (with `cargo`), `just`, `uv`, `shellcheck`,
  `shfmt`; a repository without Rust (`kind = python` or `plain`) needs
  only `git`, `flock` and `pgrep` (for `guard.sh`, which runs its guarded
  checks), `just`, `uv`, `shellcheck` and `shfmt`; `just setup` checks for
  them.
  `uv` also runs moru's Python scripts, offline, with an installed Python
  that satisfies their `requires-python` (`python.md#toolchain`); it
  never downloads one there (how and why: the header of
  `.moru/scripts/moru_conf.py`). Every repository needs that Python,
  whatever its kind: the hooks and guarded builds read `moru.conf`
  through them (`just setup` names it when uv cannot find it).
  `shellcheck` and `shfmt` decide a gate but are not pinned (distribution
  packages): another version can find more or less, or format differently,
  so `just verify` can differ between machines.
- **Languages: the latest stable release**, never a nightly or
  pre-release: `rust.md#toolchain` and `python.md#toolchain`. Running
  `just machine` again updates every tool it installs.
- Each language's pinned and optional tools are listed in its rules.
- **Standard locations.** Each language and tool keeps the places it uses
  by default: in Rust `~/.rustup`, `~/.cargo` and `target/` at the root;
  in Python `.venv/` in the project's directory (the root, or
  `python.md#python-in-a-rust-repository`), uv's Pythons and cache, and
  `__pycache__/` beside the code; each tool's own cache directory (ruff's
  `.ruff_cache/` beside the `ruff.toml` it reads). moru's `.gitignore`
  region ignores those of the tools moru runs. A repository that needs
  another place for one (a `CARGO_TARGET_DIR`, `UV_PROJECT_ENVIRONMENT`,
  `PYTHONPYCACHEPREFIX` or the like in its files) states it with its
  reason in `docs/rules.md`, and ignores it in git itself. moru's scripts
  set such a variable only for a run they start, at a directory of that
  run (`guard.sh`'s temporary files under `target/`, `just min-versions`,
  a tool built by `just setup-source`), and its tests to keep the
  machine's places when they move `HOME`.

## Machine resources

Builds and tests must not exhaust the machine: an out-of-memory or full
disk can stop the whole machine, not just the build.

- A session bounds every command it runs with a timeout and stops one
  that exceeds it, signalling only the processes it started (by their own
  ID, never by a name pattern); builds and tests go through the recipes
  below, which bound their resources.
- Cargo builds and tests through the `just` recipes, not bare `cargo`, which
  is only for installing an optional tool and for what builds nothing and no
  recipe does, such as `cargo update --workspace` after a version raise (it
  updates `Cargo.lock`). The recipes that build or test (all but `just audit`
  and the toolchain install of `just msrv`) use `.moru/scripts/guard.sh`,
  which bounds their memory, parallelism, disk and temporary files, lowers
  their priority and runs one at a time per user (how: the script's header).
- Limits are per machine, never committed: `resources.conf` in the moru
  config directory (where: `xdg_home` in `.moru/scripts/moru-conf.sh`;
  keys and defaults in `.moru/scripts/guard.sh`;
  `just setup` writes a commented-out copy). Without the file, defaults
  are derived from the machine.
- A repository whose builds share a machine with work they must not
  disturb (a running service) sets minimums in its `moru.conf`: niceness,
  out-of-memory preference, a required memory cap and the free disk a run
  must leave
  (`.moru/scripts/moru_conf.py`). The stricter of each and the machine's
  value applies, and a minimum that cannot be applied refuses the run.
- A limit that is hit stops the run with an error naming the limit and
  where to change it; nothing is skipped silently.
- Limits outside the machine's own OS (e.g. the memory of a WSL virtual
  machine, set in Windows' `.wslconfig`) are set by the machine's own
  setup, like the machine prerequisites.
