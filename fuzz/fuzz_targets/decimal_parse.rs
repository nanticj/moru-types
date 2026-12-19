//! Exact parsing: anything `Decimal::parse` accepts prints as text that
//! parses back to the same mantissa and scale.

#![no_main]

use libfuzzer_sys::fuzz_target;
use moru_types::decimal::Decimal;

fuzz_target!(|data: &[u8]| {
    if let Ok(value) = Decimal::parse(data) {
        let text = value.to_string();
        let again = Decimal::parse(text.as_bytes()).unwrap();
        assert!(again.same_representation(value), "{text}");
    }
});
