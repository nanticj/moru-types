# Repository rules

Rules specific to this repository. They tighten or extend the moru common
rules (`.moru/rules/`), which apply in full.

- **No I/O, permanently.** Nothing reads a clock, a file, the network, the
  environment or randomness, and no collection is ordered by a random seed;
  `clippy.toml` refuses the `std` APIs it lists, and review checks for any
  it misses (`design/architecture.md#the-boundary`).
  Loosening `clippy.toml` is a maintainer decision.
- **Zero dependencies, permanently.** `scripts/allowed-deps.txt` stays
  empty.
- **Admission.** A type is added only if it is a value with no I/O that at
  least one moru member uses and whose meaning is not specific to that
  member's area; the change that adds it names the members that use it in
  `design/architecture.md#origin`.
