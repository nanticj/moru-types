# moru-types

Rust library for exact values: decimal numbers, rounding, timestamps and civil
dates, with no I/O.

> **Status: pre-alpha.** The API may change in any release before 1.0.

<!-- >>> moru:about — generated from the moru repository; do not edit here. -->
*moru* is a family of libraries. The name is Korean for *anvil*: the
block that other tools are forged on. Every moru library follows the same
priorities, in order: correctness and security, performance, minimal
external dependencies.
Family home: [nanticj/moru](https://github.com/nanticj/moru).
<!-- <<< moru:about -->

## Principles

1. **Correctness and security.** Every result is exact, rounded with a mode
   the caller names, or an error: no float on the way in or out, checked
   integer arithmetic, and reference values from published sources
   (`docs/design/architecture.md`).
2. **Performance.** Values are small `Copy` types on integers; parsing is
   one pass over the input.
3. **Minimal external dependencies.** None: the crate uses `std` only, and
   `scripts/allowed-deps.txt` stays empty.

## Scope

- Exact decimal numbers (`i128` mantissa and scale) parsed from text, with
  checked arithmetic, division at a named scale and rounding to a step
- Rounding modes shared by decimals and timestamps
- Timestamps in seconds, milliseconds, microseconds or nanoseconds since
  the Unix epoch, in Unix time (leap seconds not counted), with checked
  unit conversions and conversions to and from dates
- Civil dates (proleptic Gregorian, UTC) with weekdays and day arithmetic,
  and the calendar arithmetic under them

Out of scope: anything that reads a clock, a file, the network, the
environment or randomness. A type belongs here only if it is a value with no
I/O that at least one moru member uses and whose meaning is not specific to
that member's area.

<!-- >>> moru:development — generated from the moru repository; do not edit here. -->
## Development

Developed by Claude Code sessions under the
[moru common rules](https://github.com/nanticj/moru/blob/main/.moru/rules/README.md).
Every change passes the same mechanical gates (`just verify`) and an
independent review before it merges. Releases, pushes, distributions,
abandoning a release and rewriting pushed history each start only at
the maintainer's request.
<!-- <<< moru:development -->

<!-- >>> moru:license — generated from the moru repository; do not edit here. -->
## License

Licensed under either of

- Apache License, Version 2.0 ([LICENSE-APACHE](LICENSE-APACHE))
- MIT license ([LICENSE-MIT](LICENSE-MIT))

at your option.

Unless you explicitly state otherwise, any contribution intentionally
submitted for inclusion in the work by you, as defined in the Apache-2.0
license, shall be dual licensed as above, without any additional terms or
conditions.
<!-- <<< moru:license -->
