# Terminology

Korean ↔ English mapping for external domain terms; how they are used:
`.moru/rules/language.md`.

| Korean | English (used in code and docs) | Context |
|---|---|---|
| | decimal | An exact number held as an integer mantissa and a scale, never as a float (`Decimal`) |
| | mantissa | The integer a `Decimal` holds; its value is mantissa × 10^−scale |
| | scale | The number of digits after the decimal point of a `Decimal` |
| 호가 단위, 수량 단위 | step | The increment a price or a quantity is rounded to (`Decimal::round_to_step`): a price's step is its tick size, a quantity's its lot step |
| | rounding mode | How a value between two representable neighbours is resolved (`Rounding`) |
| | timestamp | A count of a time unit since 1970-01-01T00:00:00 UTC in Unix time (every day 86 400 s, leap seconds not counted), negative before it (`Timestamp`) |
| | time unit | The unit a timestamp counts: seconds, milliseconds, microseconds or nanoseconds (`TimeUnit`) |
| | civil date | A year, month and day of the proleptic Gregorian calendar, as UTC uses it (`Date`) |
| | proleptic Gregorian | The Gregorian rules applied to every year, before 1582 too |
| | weekday | A day of the week (`Weekday`) |
