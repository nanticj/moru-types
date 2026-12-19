//! # moru-types
//!
//! Rust library for exact values: decimal numbers, rounding, timestamps
//! and civil dates, with no I/O.
//!
//! **Status: pre-alpha.** The API may change in any release before 1.0.
//!
//! Every type here is a value: nothing reads a clock, a file, the network,
//! the environment or randomness (repository
//! `docs/design/architecture.md#the-boundary`).
//!
//! ## API map
//!
//! | Module | Purpose | Start from |
//! |---|---|---|
//! | [`decimal`] | Exact decimal numbers: parsing, checked arithmetic, division at a named scale, rounding to a step | [`decimal::Decimal::parse`] |
//! | [`rounding`] | The rounding modes [`decimal`] and [`time`] share | [`rounding::Rounding`] |
//! | [`time`] | Timestamps with their unit, civil dates and the calendar arithmetic under them | [`time::Timestamp::new`], [`time::Date::new`] |

pub mod decimal;
pub mod rounding;
pub mod time;
