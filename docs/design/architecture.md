# Architecture

Decisions and their reasons (`.moru/rules/documentation.md`).

## Place in the family

moru-types holds the value types of the moru family that are not specific to
one member's area, so each type has one definition and one import path
(`moru_types::…`). The members depend on it, never the other way: `moru-net`
and `moru-quant` use `moru-types`; `moru-market` uses `moru-net` and
`moru-types` (`.moru/rules/principles.md`, *Independent members*: this section
is the design document that names those dependencies).

A type belongs here only if it is a value with no I/O that at least one
member uses and whose meaning is not specific to that member's area (README
*Scope*). One user is enough: waiting for a second would have the first
member define the type itself and move it here later. A type that belongs to
one area, such as an order or a trading calendar, stays in that area's member.

## The boundary

Nothing here reads a clock, a file, the network, the environment or
randomness, and nothing orders its items by a per-process random seed: the
caller passes every time and every input, and the same inputs give the same
outputs on every run and target.

How it is checked:

- `clippy.toml` refuses, by name, the `std` types and functions that cross the
  boundary: the clock (`Instant`, `SystemTime` and their `now` / `elapsed`),
  files and paths (`std::fs`, `Path`, `PathBuf`), sockets (`std::net`, Unix
  sockets), the process's input, output, environment and state
  (`std::io::stdin` and the like, `std::env`, `std::process`, `std::thread`'s
  spawning and sleeping), and the hash-ordered `HashMap`, `HashSet` and
  `RandomState`. `just lint`, part of `just verify`, makes every warning an
  error. A lint refuses only what is listed: an API the list misses is added
  when found, and review checks new code for one. An `impl Hash` is allowed:
  the caller's collection chooses the order.
- `scripts/allowed-deps.txt` is empty: no external crate reaches a shipped build
  (`just deps`), so nothing can cross the boundary through a dependency.
- `fuzz/clippy.toml` sets nothing and only stops clippy from applying the
  root file to the fuzz harness, which is not shipped and opens files
  through `libfuzzer-sys` (Verified: without it clippy refuses
  `std::fs::File` there, rustc 1.100.1, 2026-12-19).

## Decimal

`Decimal` is an `i128` mantissa and a `u8` scale (at most 38 digits after the
point: an `i128` holds every 38-digit mantissa and 10^38). Text is parsed in the
number grammar of RFC 8259 §6 (JSON), so a price or quantity an API sends as a
string or a JSON number keeps every digit or is refused with a
`ParseDecimalError`; no float is used on the way in or out. Equality, ordering
and hashing are numeric (`1.0 == 1.00`); the scale is kept for printing.
Arithmetic is checked: an exact result, a result rounded with a mode the caller
names (division, rescaling, rounding to a step such as a tick size), or a
`DecimalError`.

## Rounding

One `Rounding` enum serves `Decimal` and `Timestamp`, so a caller names a
mode once for both. Each mode is a column of the summary table of Java's
`java.math.RoundingMode`, which the tests use as their reference
(`crates/moru-types/tests/decimal.rs`), named for its direction rather
than with Java's name (`crates/moru-types/src/rounding.rs` maps them).

## Time

- `Timestamp` is an `i64` count of a `TimeUnit` (seconds to nanoseconds)
  since the Unix epoch, the form exchange messages carry times in.
  Comparison and hashing are by instant across units. Conversions to a
  coarser unit round with a named mode; to a finer one they are exact or
  an overflow error. `nanos_since_epoch` and `from_nanos_since_epoch` are
  the exact bridge to another time representation: a member that reads
  the clock (`moru-net`) converts its `SystemTime` through them, so no
  type here names `SystemTime`.
- `Date` is a civil date (proleptic Gregorian), years 1 to 9999 (four digits, as
  RFC 3339 and HTTP-date write years), stored as days since 1970-01-01, so
  ordering, equality and day arithmetic are integer operations.
- `time::civil` is the calendar arithmetic under `Date` (H. Hinnant,
  "chrono-Compatible Low-Level Date Algorithms",
  <https://howardhinnant.github.io/date_algorithms.html>) on `i64` values,
  public for parsers that read years `Date` does not hold, such as
  `moru-net`'s HTTP-date. Each function checks its range and returns
  `None` outside it, so no caller input can overflow it.

## Date

- **Month and day are `u8`**, not `u32`: every valid value fits, and a
  caller cannot pass a month in the billions. A caller holding a wider integer
  converts with `u8::try_from` at its edge.
- **One constructor from fields, `Date::new`**, not also `from_ymd`: one
  way to make a date from a year, month and day.
- **One error type, `DateError`**, with a variant per cause that names the
  values (`YearOutOfRange`, `InvalidMonth`, `InvalidDay`,
  `DaysOutOfRange`, `AddDaysOutOfRange`), not a crate-wide error: a
  member wraps it in its own error type where it needs one.
- **Stored as a day count**, not as fields: `add_days`, `days_since` and
  `weekday` are one integer operation each; the fields are computed when
  read.
- **`Weekday` is not `#[non_exhaustive]`**: a week has seven days.

## Origin

The members that use each module (admission rule: `docs/rules.md`;
Verified: grep for `moru_types` in the `*.rs` files of each member's
working tree, 2026-12-19):

| Module | Used by |
|---|---|
| `decimal` | `moru-market` |
| `rounding` | `moru-net`, `moru-market` |
| `time::Timestamp` | `moru-net`, `moru-market` |
| `time::Date` | `moru-quant` |
| `time::civil` | `moru-net` (HTTP-date) |

Not here: `moru-net`'s `ClockAnchor`, clock offset and `ServerTime`, which
handle clocks, and `moru-quant`'s calendars, weekends and day counts,
which are specific to its area.

## Open questions

None.
