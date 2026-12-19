#!/usr/bin/env bash
# Lint a Rust repository (just lint): every other file with formats.sh,
# then clippy, warnings as errors, with default and with all features;
# with several crates, each crate alone too (crates.sh); the fuzz targets
# in fuzz/ with clippy's own lints (.moru/rules/rust.md#code).
#
#   .moru/scripts/lint.sh
#
# Code behind cfg(fuzzing) is not linted: cargo-fuzz sets that cfg only for
# its own builds, and setting it here would rebuild every crate.
set -euo pipefail
here="$(CDPATH='' cd -- "$(dirname -- "${BASH_SOURCE[0]}")" && pwd)"
(($# == 0)) || {
  echo "usage: $0" >&2
  exit 2
}
clippy() { "$here/guard.sh" cargo clippy "$@" --all-targets --locked -- -D warnings; }
"$here/formats.sh" lint
clippy --workspace
clippy --workspace --all-features
list="$("$here/crates.sh")"
mapfile -t crates <<<"$list"
if ((${#crates[@]} > 1)); then
  for crate in "${crates[@]}"; do
    clippy -p "$crate"
    clippy -p "$crate" --all-features
  done
fi
[[ -f fuzz/Cargo.toml ]] || exit 0
# Nothing else builds cargo-fuzz's workspace, so its Cargo.lock falls
# behind a version raise.
metadata=(cargo metadata --format-version 1 --manifest-path fuzz/Cargo.toml --locked)
"${metadata[@]}" --offline >/dev/null 2>&1 || "${metadata[@]}" >/dev/null || {
  echo "lint: fuzz/Cargo.lock is out of date or missing, or cargo failed (above); if out of date, with no dev-link active, run 'cargo metadata --format-version 1 --manifest-path fuzz/Cargo.toml >/dev/null' and commit it" >&2
  exit 1
}
clippy --manifest-path fuzz/Cargo.toml
