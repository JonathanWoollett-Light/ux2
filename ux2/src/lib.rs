#![cfg_attr(docsrs, feature(doc_cfg))]
// `std` only for the unit tests: the crate itself needs nothing beyond `core`.
#![cfg_attr(not(test), no_std)]
#![forbid(unsafe_code)]
// doc_cfg labels each item with the features it needs on docs.rs (it took in
// doc_auto_cfg in Rust 1.92): https://doc.rust-lang.org/rustdoc/unstable-features.html#doc_cfg-recording-what-platforms-or-features-are-required-for-code-to-be-present

//! # uX2: A better [uX](https://github.com/rust-ux/uX)
//!
//! [![Crates.io](https://img.shields.io/crates/v/ux2)](https://crates.io/crates/ux2)
//! [![docs](https://img.shields.io/crates/v/ux2?color=yellow&label=docs)](https://docs.rs/ux2)
//! [![CI](https://github.com/JonathanWoollett-Light/ux2/actions/workflows/ci.yml/badge.svg)](https://github.com/JonathanWoollett-Light/ux2/actions/workflows/ci.yml)
//! [![MSRV](https://img.shields.io/crates/msrv/ux2)](https://crates.io/crates/ux2)
//!
//! #### Non-standard integer types like `u7`, `u9`, `u10`, `u63`, `i7`, `i9` etc.
//!
//! When non-standard-width integers are required in an application, the norm is to use a larger
//! container and make sure the value is within range after manipulation. uX2 aims to take care of
//! this once and for all by providing `u1`-`u128` and `i1`-`i128` types (depending on the enabled
//! features) that offer safe arithmetic operations.
//!
//! `<core::primitive::i32 as core::ops::Add<core::primitive::i32>>::add` can panic in `Debug` or
//! overflow in `Release`, `<ux2::i32 as core::ops::Add<ux2::i32>>::add` cannot panic or overflow in
//! `Debug` or `Release`, this is because it returns `ux2::i33`. This is applied for all operations
//! and combinations of types in `ux2`. This allows for more thorough compile time type checking.
//!
//! ```
//! let a = ux2::i4::try_from(3i8).unwrap();
//! let b = ux2::i7::try_from(-7i8).unwrap();
//! let c: ux2::i8 = a + b;
//! let d: ux2::i4 = c % a;
//! let e: core::primitive::i8 = core::primitive::i8::from(d);
//! ```
//!
//! uX2 types take up as much space as the smallest integer type that can contain them.
//!
//! ## Why does this exist? Why use this over `ux`?
//!
//! I noticed [uX](https://github.com/rust-ux/uX) doesn't seem to be actively maintained and the current code
//! could use some big changes.
//!
//! So I did what any reasonable developer does and completely re-invented the wheel.
//!
//! Behold uX2, slightly better in almost every way.
//!
//! - More functionality, with optional support for `serde`.
//! - Better documentation.
//! - Better CI (e.g. automated changelog)
//!
//! I've already implemented some of the open issues from uX in this library e.g.
//! - <https://github.com/rust-ux/uX/issues/55>
//! - <https://github.com/rust-ux/uX/issues/54>
//! - <https://github.com/rust-ux/uX/issues/53>
//! - <https://github.com/rust-ux/uX/issues/17>
//!
//! Why didn't I just post a PR on uX?
//! 1. Review: The current PRs don't seem to be getting reviewed, I wasn't really confident a PR
//!    which completely changes the entire library would be merged.
//! 2. Control: If the maintainer/s of uX are inactive there is nothing I can do, I cannot get PRs
//!    merged or fix issue, if I have control I can do this.
//!
//! ## Features
//!
//! The `8`, `16`, `32`, `64` and `128` features enable support up to the types of `i8`/`u8`,
//! `i16`/`u16`, `i32`/`u32`, `i64`/`u64` and `i128`/`u128` respectively.
//!
//! Each doubling of the widest width roughly quadruples the code to compile, as there are
//! operators and conversions between every pair of types. Building ux2 itself (its dependencies
//! already built) without optimisations takes about 2s, 4s, 8s, 18s and 1.5m respectively, measured
//! with Rust 1.100 on a 20-thread x86-64 machine.
//!
//! uX2 is `no_std` and needs only `core`. The `std` feature does nothing and is kept so that
//! crates enabling it still build.

#[cfg(feature = "128")]
ux2_macros::generate_types!(128);
#[cfg(all(feature = "64", not(feature = "128")))]
ux2_macros::generate_types!(64);
#[cfg(all(feature = "32", not(feature = "64")))]
ux2_macros::generate_types!(32);
#[cfg(all(feature = "16", not(feature = "32")))]
ux2_macros::generate_types!(16);
#[cfg(all(feature = "8", not(feature = "16")))]
ux2_macros::generate_types!(8);

/// A mimic of [`core::num::TryFromIntError`] that can be constructed on stable.
#[derive(Debug, Eq, PartialEq)]
pub struct TryFromIntError;
impl core::fmt::Display for TryFromIntError {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        write!(f, "Failed `TryFrom`.")
    }
}
impl core::error::Error for TryFromIntError {}

/// A mimic of [`core::num::ParseIntError`] that can be constructed on stable.
#[derive(Debug, Eq, PartialEq)]
pub struct ParseIntError;
impl core::fmt::Display for ParseIntError {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        write!(f, "Failed to parse the integer.")
    }
}
impl core::error::Error for ParseIntError {}
