//! Behaviour the generated types once got wrong.

use ux2::*;

#[test]
fn not_flips_the_bits() {
    assert_eq!(!u3::MIN, u3::MAX);
    assert_eq!(!u8::MAX, u8::MIN);
    assert_eq!(!i3::try_from(0i8).unwrap(), i3::try_from(-1i8).unwrap());
    assert_eq!(!i3::MAX, i3::MIN);
}

#[test]
fn max_is_in_range() {
    let one = u7::try_from(1u8).unwrap();
    assert_eq!(u7::from_str_radix("127", 10), Ok(u7::MAX));
    assert_eq!(i7::from_str_radix("63", 10), Ok(i7::MAX));
    assert_eq!(i7::from_str_radix("-64", 10), Ok(i7::MIN));
    assert_eq!(u7::try_from(126u8).unwrap().checked_add(one), Some(u7::MAX));
    assert_eq!(u7::MAX.checked_add(one), None);
    assert_eq!(u7::MAX / one, u7::MAX);
    assert_eq!(u7::MAX.pow(1), u7::MAX);
}

#[test]
fn from_bytes_ignores_bits_beyond_the_width() {
    assert_eq!(u7::from_le_bytes([0xff]), u7::MAX);
    assert_eq!(u7::from_be_bytes([0x80]), u7::MIN);
    assert_eq!(i7::from_le_bytes([0x7f]), i7::try_from(-1i8).unwrap());
    assert_eq!(i7::from_be_bytes([0x3f]), i7::MAX);
}

#[cfg(feature = "16")]
#[test]
fn to_ne_bytes_is_native_endian() {
    let x = u16::try_from(0x1234u16).unwrap();
    assert_eq!(x.to_ne_bytes(), 0x1234u16.to_ne_bytes());
    assert_eq!(u16::from_ne_bytes(x.to_ne_bytes()), x);
}

#[cfg(feature = "32")]
#[test]
fn bytes_round_trip_when_narrower_than_the_inner_integer() {
    let x = u24::try_from(0x12_3456u32).unwrap();
    assert_eq!(x.to_be_bytes(), [0x12, 0x34, 0x56]);
    assert_eq!(x.to_le_bytes(), [0x56, 0x34, 0x12]);
    assert_eq!(u24::from_be_bytes([0x12, 0x34, 0x56]), x);
    assert_eq!(u24::from_le_bytes([0x56, 0x34, 0x12]), x);
    let y = i24::try_from(-2i32).unwrap();
    assert_eq!(i24::from_be_bytes(y.to_be_bytes()), y);
}

#[test]
fn abs_of_min_fits() {
    assert_eq!(i7::MIN.abs(), u7::try_from(64u8).unwrap());
    assert_eq!(i8::MIN.abs(), u8::from(128u8));
    assert_eq!(i1::MIN.abs(), u1::MAX);
}

#[test]
fn formatting_flags_apply() {
    assert_eq!(format!("{:>4}", u7::MAX), " 127");
    assert_eq!(format!("{:04}", i7::MIN), "-064");
}

#[cfg(feature = "serde")]
#[test]
fn deserialize_rejects_out_of_range_values() {
    assert_eq!(serde_json::to_string(&u7::MAX).unwrap(), "127");
    assert_eq!(serde_json::from_str::<u7>("127").unwrap(), u7::MAX);
    assert!(serde_json::from_str::<u7>("128").is_err());
    assert!(serde_json::from_str::<i7>("64").is_err());
}

#[test]
#[should_panic(expected = "attempt to divide with overflow")]
fn dividing_min_by_minus_one_panics_as_the_primitives_do() {
    let _ = i7::MIN / i7::try_from(-1i8).unwrap();
}

#[cfg(not(debug_assertions))]
#[test]
fn pow_wraps_in_release() {
    assert_eq!(
        u3::try_from(3u8).unwrap().pow(2),
        u3::try_from(1u8).unwrap()
    );
}

#[cfg(debug_assertions)]
#[test]
#[should_panic(expected = "attempt to multiply with overflow")]
fn pow_overflow_panics_in_debug() {
    let _ = u3::try_from(3u8).unwrap().pow(2);
}

#[test]
fn radix_formats_show_the_types_own_width() {
    let minus_one = i7::try_from(-1i8).unwrap();
    assert_eq!(format!("{minus_one:b}"), "1111111");
    assert_eq!(format!("{minus_one:x}"), "7f");
    assert_eq!(format!("{minus_one:X}"), "7F");
    assert_eq!(format!("{minus_one:o}"), "177");
    assert_eq!(format!("{:x}", i8::from(-1i8)), "ff");
    assert_eq!(format!("{minus_one}"), "-1");
}
