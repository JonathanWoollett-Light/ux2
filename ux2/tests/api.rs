//! The parts of the API std's integers have, on ux2's.

use ux2::*;

fn u(x: core::primitive::u8) -> u7 {
    u7::try_from(x).unwrap()
}

fn i(x: core::primitive::i8) -> i7 {
    i7::try_from(x).unwrap()
}

#[test]
// `&x << n` and `x << &n` on purpose, to check the impls for references.
#[allow(clippy::op_ref)]
fn shifts() {
    assert_eq!(u(0b011_0001) << 1, u(0b110_0010));
    assert_eq!(u7::MAX << 1, u(0b111_1110));
    assert_eq!(u(0b110_0010) >> 1, u(0b011_0001));
    assert_eq!(i(-4) >> 1, i(-2));
    assert_eq!(i(-4) << 1, i(-8));
    assert_eq!(&u(1) << 2, u(4));
    assert_eq!(u(1) << &2, u(4));
    assert_eq!(u(5).checked_shl(7), None);
    assert_eq!(u(5).checked_shl(6), Some(u(0b100_0000)));
    assert_eq!(u(5).wrapping_shl(7), u(5));
    assert_eq!(u(5).overflowing_shr(8), (u(2), true));
}

#[cfg(debug_assertions)]
#[test]
#[should_panic(expected = "attempt to shift left with overflow")]
fn shifting_by_bits_panics_in_debug() {
    let _ = u(1) << 7;
}

#[test]
fn compound_assignment() {
    let mut x = u(0b101_0101);
    x &= u(0b000_1111);
    assert_eq!(x, u(0b000_0101));
    x |= u(0b100_0000);
    assert_eq!(x, u(0b100_0101));
    x ^= &u(0b000_0001);
    assert_eq!(x, u(0b100_0100));
    x >>= 2;
    assert_eq!(x, u(0b001_0001));
    x <<= 1;
    assert_eq!(x, u(0b010_0010));
    x /= u(2);
    assert_eq!(x, u(17));
    // `%` with a narrower divisor returns the narrower type, which converts back.
    x %= u3::try_from(5u8).unwrap();
    assert_eq!(x, u(2));
}

#[test]
fn bool_conversions() {
    assert_eq!(u1::from(true), u1::MAX);
    assert_eq!(u1::from(false), u1::MIN);
    assert!(bool::from(u1::MAX));
    assert!(!bool::from(u1::MIN));
    assert_eq!(u7::from(true), u(1));
    assert_eq!(i2::from(true), i2::MAX);
}

#[test]
fn bit_methods() {
    let x = u(0b000_0110);
    assert_eq!((x.count_ones(), x.count_zeros()), (2, 5));
    assert_eq!((x.leading_zeros(), x.trailing_zeros()), (4, 1));
    assert_eq!(u7::MIN.trailing_zeros(), 7);
    assert_eq!(u7::MIN.leading_zeros(), 7);
    assert_eq!((u7::MAX.leading_ones(), u7::MAX.trailing_ones()), (7, 7));
    assert_eq!(u(0b100_0001).rotate_left(1), u(0b000_0011));
    assert_eq!(u(0b100_0001).rotate_right(1), u(0b110_0000));
    assert_eq!(u(0b100_0001).rotate_left(7), u(0b100_0001));
    assert_eq!(u(1).reverse_bits(), u(0b100_0000));

    let minus_one = i(-1);
    assert_eq!((minus_one.count_ones(), minus_one.leading_zeros()), (7, 0));
    assert_eq!(minus_one.leading_ones(), 7);
    assert_eq!(i(1).reverse_bits(), i7::MIN);
    assert_eq!(i7::MIN.rotate_left(1), i(1));
}

#[test]
fn signs() {
    assert_eq!(
        (i(-5).signum(), i(0).signum(), i(5).signum()),
        (i(-1), i(0), i(1))
    );
    assert!(i(-1).is_negative() && !i(-1).is_positive());
    assert!(i(1).is_positive() && !i(0).is_positive() && !i(0).is_negative());
    assert_eq!(u7::MAX.cast_signed(), i(-1));
    assert_eq!(i7::MIN.cast_unsigned(), u(64));
    assert_eq!(u(100).cast_signed().cast_unsigned(), u(100));
}

#[test]
fn const_constructors() {
    const FIVE: u7 = u7::new_masked(0b1000_0101);
    const RAW: core::primitive::u8 = FIVE.get();
    assert_eq!(FIVE, u(5));
    assert_eq!(RAW, 5);
    assert_eq!(u7::checked_new(127), Some(u7::MAX));
    assert_eq!(u7::checked_new(128), None);
    assert_eq!(i7::new_masked(0x7f), i(-1));
    assert_eq!(i(-3).get(), -3);
}

#[test]
fn parsing() {
    assert_eq!("127".parse::<u7>(), Ok(u7::MAX));
    assert_eq!("-64".parse::<i7>(), Ok(i7::MIN));
    assert_eq!("128".parse::<u7>(), Err(ParseIntError));
}

#[test]
fn arithmetic_families() {
    assert_eq!(u7::MAX.saturating_add(u(1)), u7::MAX);
    assert_eq!(u7::MIN.saturating_sub(u(1)), u7::MIN);
    assert_eq!(u(64).saturating_mul(u(2)), u7::MAX);
    assert_eq!(u(2).saturating_pow(7), u7::MAX);
    assert_eq!(i7::MIN.saturating_add(i(-1)), i7::MIN);
    assert_eq!(i7::MAX.saturating_sub(i(-1)), i7::MAX);
    assert_eq!(i(-64).saturating_mul(i(2)), i7::MIN);
    assert_eq!(i(-64).saturating_mul(i(-2)), i7::MAX);
    assert_eq!(i(-2).saturating_pow(7), i7::MIN);
    assert_eq!(i(-2).saturating_pow(8), i7::MAX);
    assert_eq!(i7::MIN.saturating_neg(), i7::MAX);

    assert_eq!(u7::MAX.overflowing_add(u(1)), (u7::MIN, true));
    assert_eq!(u(3).overflowing_add(u(1)), (u(4), false));
    assert_eq!(u(64).wrapping_mul(u(2)), u7::MIN);
    assert_eq!(u(1).wrapping_neg(), u7::MAX);
    assert_eq!(i7::MIN.wrapping_neg(), i7::MIN);
    assert_eq!(i7::MIN.checked_neg(), None);
    assert_eq!(u(0).checked_neg(), Some(u(0)));
    assert_eq!(u(1).overflowing_neg(), (u7::MAX, true));
    assert_eq!(u(5).checked_rem(u(0)), None);
    assert_eq!(u(5).checked_rem(u(3)), Some(u(2)));
    assert_eq!(u3::MAX.checked_pow(2), None);
    assert_eq!(
        u3::try_from(3u8).unwrap().wrapping_pow(2),
        u3::try_from(1u8).unwrap()
    );
}

#[test]
fn conversions_with_primitives_of_the_other_sign() {
    assert_eq!(core::primitive::i8::from(u7::MAX), 127);
    assert_eq!(core::primitive::i16::from(u8::MAX), 255);
    assert_eq!(u7::try_from(-1i32), Err(TryFromIntError));
    assert_eq!(u7::try_from(5i32), Ok(u(5)));
    assert_eq!(u8::try_from(i7::MIN), Err(TryFromIntError));
    assert_eq!(isize::from(u7::MAX), 127);
    assert_eq!(u7::try_from(-1isize), Err(TryFromIntError));
}

#[test]
fn panics_point_at_the_caller() {
    let location = std::sync::Arc::new(std::sync::Mutex::new(None));
    let hook_location = location.clone();
    let previous = std::panic::take_hook();
    std::panic::set_hook(Box::new(move |info| {
        *hook_location.lock().unwrap() = info.location().map(|l| l.file().to_owned());
    }));
    let zero = u3::MIN;
    let results = [
        std::panic::catch_unwind(|| u7::new(200)).is_err(),
        std::panic::catch_unwind(|| u(5) % zero).is_err(),
    ];
    std::panic::set_hook(previous);
    assert_eq!(results, [true, true]);
    assert_eq!(location.lock().unwrap().as_deref(), Some(file!()));
}
