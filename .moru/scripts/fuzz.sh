#!/usr/bin/env bash
# Fuzzing with cargo-fuzz on stable, no sanitizer; targets in fuzz/
# (.moru/rules/rust.md#testing).
#
#   .moru/scripts/fuzz.sh run <target> <seconds>   fuzz for a bounded time
#                                                  (just fuzz)
#   .moru/scripts/fuzz.sh repro <target> <file> [<typed>]
#                                                  re-run one input once
#                                                  (just fuzz-repro, which
#                                                  passes the path resolved
#                                                  and as the user typed it,
#                                                  for the error message)
#
# A directory is refused as the input, since libFuzzer would fuzz it as a
# corpus without a time limit.
set -euo pipefail
here="$(CDPATH='' cd -- "$(dirname -- "${BASH_SOURCE[0]}")" && pwd)"
recipe=fuzz
case "${1:-}:$#" in
  run:3) ;;
  repro:3 | repro:4) recipe=fuzz-repro ;;
  *)
    echo "usage: $0 run <target> <seconds> | repro <target> <file> [<typed>]" >&2
    exit 2
    ;;
esac
[[ -f fuzz/Cargo.toml ]] || {
  echo "$recipe: no fuzz/Cargo.toml: this repository has no fuzz targets" >&2
  exit 2
}
if [[ "$1" == run ]]; then
  [[ "$3" =~ ^[1-9][0-9]{0,8}$ ]] || {
    echo "fuzz: seconds must be a positive integer, got '$3'" >&2
    exit 2
  }
  input=(-- "-max_total_time=$3")
else
  typed="${4:-$3}"
  [[ -f "$3" ]] || {
    resolved=""
    [[ "$typed" == "$3" ]] || resolved=", read as '$3'"
    echo "fuzz-repro: no file '$typed'$resolved (artifacts are under fuzz/artifacts/$2/)" >&2
    exit 2
  }
  input=("$3")
fi
"$here/gate-tool.sh" cargo-fuzz
exec "$here/guard.sh" cargo fuzz run --sanitizer none "$2" "${input[@]}"
