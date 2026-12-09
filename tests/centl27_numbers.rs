// SPDX-License-Identifier: AGPL-3.0-only
use centl_web::engine::{rational::BigInt, symbolic::Parser};

#[test]
fn signed_boundaries_and_square_roots_are_exact() {
    for n in [i64::MIN, -1, 0, 1, i64::MAX] {
        assert_eq!(BigInt::from_i64(n).to_i64(), Some(n));
    }
    assert_eq!(BigInt::from_str("9223372036854775808").unwrap().to_i64(), None);
    let root = BigInt::from_str("123456789012345678901234567891").unwrap();
    let square = &root * &root;
    assert_eq!(square.exact_sqrt(), Some(root.clone()));
    assert_eq!((&square - &BigInt::one()).sqrt().unwrap(), &root - &BigInt::one());
}

#[test]
fn powers_follow_algebraic_precedence() {
    for (input, answer) in [("-2^2", "-4"), ("(-2)^2", "4"), ("2^-3", "1/8"), ("2^3^2", "512")] {
        assert_eq!(Parser::parse(input).unwrap().simplify().to_string(), answer);
    }
    assert!(Parser::parse("2^4294967297").is_err());
}
