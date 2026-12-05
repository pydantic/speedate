#![no_main]
use libfuzzer_sys::fuzz_target;
use speedate::{float_parse_str, int_parse_str, IntFloat};

/// Non-empty, and every byte is an ASCII digit, `+`, `-` or `.`.
fn is_plain(data: &str) -> bool {
    !data.is_empty()
        && data
            .bytes()
            .all(|b| b.is_ascii_digit() || b == b'+' || b == b'-' || b == b'.')
}

/// A digits-only integer, optionally signed, that does not fit in `i64`.
fn is_oversized_integer(data: &str) -> bool {
    let digits = data
        .strip_prefix('+')
        .or_else(|| data.strip_prefix('-'))
        .unwrap_or(data);
    !digits.is_empty() && digits.bytes().all(|b| b.is_ascii_digit()) && data.parse::<i64>().is_err()
}

fn check_float_matches(data: &str) {
    match float_parse_str(data) {
        IntFloat::Int(i) => assert_eq!(data.parse::<i64>().unwrap(), i),
        IntFloat::Float(f) => assert_eq!(data.parse::<f64>().unwrap(), f),
        // `float_parse_bytes` is deliberately narrower than `str::parse::<f64>`: it accepts plain
        // integers within i64 range and decimal-point floats, and rejects exponent forms (`1e3`),
        // `inf` and `NaN`, all of which `str::parse::<f64>` accepts - see `float_err_tests` in
        // tests/main.rs, which pins that narrowness. Asserting `data.parse::<f64>().is_err()` here
        // was therefore wrong: it can never hold for those inputs.
        //
        // What is asserted instead is that the two parsers agree inside the documented grammar:
        // any plain decimal (`[+-]?[0-9.]+`) that `str::parse` accepts must not be rejected, unless
        // it is a digits-only integer outside i64 range, which is rejected on purpose.
        IntFloat::Err => {
            assert!(
                int_parse_str(data).is_none(),
                "{data:?} was rejected by float_parse_str but parses as an integer"
            );
            if is_plain(data) {
                assert!(
                    data.parse::<f64>().is_err() || is_oversized_integer(data),
                    "{data:?} is a plain decimal that str::parse accepts but float_parse_str rejected"
                );
            }
        }
    }
}

fuzz_target!(|data: String| {
    check_float_matches(&data);
});
