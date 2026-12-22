//! Pure time values: no clock is read here; the caller passes every time
//! (repository `docs/design/architecture.md#the-boundary`).
//!
//! Times are in UTC, counted as Unix time ([`Timestamp`]); there are no
//! time zones or UTC offsets: converting to a local time is the caller's.
//!
//! | Item | Purpose |
//! |---|---|
//! | [`Timestamp`] | A count of seconds, milliseconds, microseconds or nanoseconds since the Unix epoch, with its [`TimeUnit`] |
//! | [`Date`] | A proleptic Gregorian civil date (UTC), years 1 to 9999: day counts, [`Weekday`], day arithmetic |
//! | [`civil`] | The calendar arithmetic under [`Date`], on `i64` values, for parsers that check their own range |

pub mod civil;
mod date;
mod timestamp;

pub use self::date::{Date, DateError, MAX_YEAR, MIN_YEAR, Weekday};
pub use self::timestamp::{TimeUnit, Timestamp, TimestampError};
