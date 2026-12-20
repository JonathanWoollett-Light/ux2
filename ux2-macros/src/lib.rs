//! The macro behind [ux2](https://docs.rs/ux2): `generate_types!(N)` defines `u1` to `uN` and
//! `i1` to `iN`, with arithmetic that widens rather than overflows and conversions between
//! every pair of them.

use proc_macro2::{Literal, TokenStream};
use quote::{format_ident, quote};

#[proc_macro]
pub fn generate_types(item: proc_macro::TokenStream) -> proc_macro::TokenStream {
    let tokens = item.into_iter().collect::<Vec<_>>();
    let max = match tokens.as_slice() {
        [proc_macro::TokenTree::Literal(literal)] => literal
            .to_string()
            .parse::<u8>()
            .expect("the widest width, from 1 to 128"),
        _ => panic!("expected the widest width, such as `8`, found: {tokens:?}"),
    };
    assert!(
        (1..=128).contains(&max),
        "the widest width must be from 1 to 128"
    );

    let ints = (1..=max).flat_map(|bits| [Int::new(bits, false), Int::new(bits, true)]);
    ints.map(|int| int.generate(max))
        .collect::<TokenStream>()
        .into()
}

/// An operator's trait, its method and the operator itself, such as `Add`, `add` and `+`.
type Operator = (TokenStream, TokenStream, TokenStream);

/// One of the integer types: `u{bits}` or `i{bits}`.
#[derive(Clone, Copy, PartialEq, Eq)]
struct Int {
    bits: u8,
    signed: bool,
}

impl Int {
    const fn new(bits: u8, signed: bool) -> Self {
        Self { bits, signed }
    }

    /// Its name, such as `u7`: in ux2 the type, in `core` (for the widths 8 to 128) the primitive.
    fn ident(self) -> proc_macro2::Ident {
        format_ident!("{}{}", if self.signed { 'i' } else { 'u' }, self.bits)
    }

    /// The primitive it's stored in: the narrowest of 8, 16, 32, 64 and 128 bits that holds it.
    fn inner(self) -> Self {
        Self::new(self.bits.next_power_of_two().max(8), self.signed)
    }

    fn primitive(self) -> TokenStream {
        let ident = self.ident();
        quote! { core::primitive::#ident }
    }

    fn bytes(self) -> usize {
        usize::from(self.bits.div_ceil(8))
    }

    /// Whether every value of `self` is a value of `other`.
    fn fits_in(self, other: Self) -> bool {
        match (self.signed, other.signed) {
            (true, false) => false,
            (false, true) => self.bits < other.bits,
            _ => self.bits <= other.bits,
        }
    }

    fn min(self) -> i128 {
        if self.signed {
            i128::MIN >> (128 - self.bits)
        } else {
            0
        }
    }

    fn max(self) -> u128 {
        if self.signed {
            (1 << (self.bits - 1)) - 1
        } else {
            u128::MAX >> (128 - self.bits)
        }
    }

    /// The type and every impl ux2 has for it.
    fn generate(self, max: u8) -> TokenStream {
        let ty = self.ident();
        let inner = self.inner().primitive();
        let suffix = self.inner().ident();
        let bits = u32::from(self.bits);
        let shift = Literal::u32_unsuffixed(u32::from(self.inner().bits - self.bits));
        let (bytes, inner_bytes) = (self.bytes(), self.inner().bytes());
        let be_start = inner_bytes - bytes;

        let (kind, wrapping_example) = if self.signed {
            ("signed", format!(" assert_eq!({ty}::MIN.wrapping_add({ty}::try_from(-1{suffix}).unwrap()), {ty}::MAX);"))
        } else {
            ("unsigned", format!(" assert_eq!({ty}::MAX.wrapping_add({ty}::try_from(1{suffix}).unwrap()), {ty}::MIN);"))
        };
        let doc = format!(" The {bits}-bit {kind} integer type.");
        let min_example = format!(
            " assert_eq!({ty}::MIN, {ty}::try_from({}{suffix}).unwrap());",
            self.min()
        );
        let max_example = format!(
            " assert_eq!({ty}::MAX, {ty}::try_from({}{suffix}).unwrap());",
            self.max()
        );
        let bits_example = format!(" assert_eq!({ty}::BITS, {bits});");
        let extra_bits = if self.signed {
            "copies of the sign bit"
        } else {
            "zero"
        };
        let to_bytes_doc = format!(" Bits beyond `BITS` are {extra_bits}.");
        let serde_inner = self.inner().primitive().to_string();

        let unsigned_inner = Self::new(self.inner().bits, false).primitive();
        let signedness = if self.signed {
            let unsigned = Self::new(self.bits, false).ident();
            quote! {
                /// The absolute value of `self`, as the unsigned type of the same width, which
                /// holds even `|MIN|`.
                #[inline]
                pub const fn abs(self) -> #unsigned {
                    #unsigned(self.0.unsigned_abs())
                }

                /// The bits of `self` as the unsigned type of the same width.
                #[inline]
                pub const fn cast_unsigned(self) -> #unsigned {
                    #unsigned(self.bits())
                }

                /// `-1` if `self` is negative, `0` if it's zero and `1` if it's positive.
                #[inline]
                pub const fn signum(self) -> Self {
                    Self(self.0.signum())
                }

                /// Whether `self` is less than zero.
                #[inline]
                pub const fn is_negative(self) -> bool {
                    self.0 < 0
                }

                /// Whether `self` is greater than zero.
                #[inline]
                pub const fn is_positive(self) -> bool {
                    self.0 > 0
                }
            }
        } else {
            let signed = Self::new(self.bits, true).ident();
            quote! {
                /// The bits of `self` as the signed type of the same width.
                #[inline]
                pub const fn cast_signed(self) -> #signed {
                    #signed::from_bits(self.0)
                }
            }
        };
        let arithmetic = self.arithmetic(&wrapping_example);
        // Shifts and rotations reduce their amount modulo `BITS`, which for one bit is `% 1`.
        let allow_modulo_one = (self.bits == 1).then(|| quote!(#[allow(clippy::modulo_one)]));
        let neg = self.signed.then(|| {
            quote! {
                impl core::ops::Neg for #ty {
                    type Output = Self;
                    #[track_caller]
                    #[inline]
                    fn neg(self) -> Self {
                        assert_ne!(self, Self::MIN, "attempt to negate with overflow");
                        Self(-self.0)
                    }
                }
            }
        });

        // The radix formats show a signed value's `BITS`-bit two's complement, as they do the
        // primitives' (`-1i8` is `ff`, so `-1` as an `i7` is `7f`).
        let formatting = [
            (quote!(Display), quote!(self.0)),
            (quote!(Binary), quote!(self.bits())),
            (quote!(LowerHex), quote!(self.bits())),
            (quote!(UpperHex), quote!(self.bits())),
            (quote!(Octal), quote!(self.bits())),
        ]
        .map(|(fmt, value)| {
            quote! {
                impl core::fmt::#fmt for #ty {
                    #[inline]
                    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
                        core::fmt::#fmt::fmt(&#value, f)
                    }
                }
            }
        });

        // With `Self` on both sides, `&`, `|` and `^` stay in range, as does `/` except for
        // `MIN / -1`.
        let same_type_ops = [
            (quote!(BitAnd), quote!(bitand), quote!(&)),
            (quote!(BitOr), quote!(bitor), quote!(|)),
            (quote!(BitXor), quote!(bitxor), quote!(^)),
        ]
        .map(|(op_trait, method, op)| {
            quote! {
                impl core::ops::#op_trait for #ty {
                    type Output = Self;
                    #[inline]
                    fn #method(self, rhs: Self) -> Self {
                        Self(self.0 #op rhs.0)
                    }
                }
            }
        });

        // One impl for each width of the other operand, and two blanket impls for references,
        // which build several times faster than an impl for each operand and reference.
        let by_reference = [
            (quote!(Add), quote!(add)),
            (quote!(Sub), quote!(sub)),
            (quote!(Mul), quote!(mul)),
            (quote!(Rem), quote!(rem)),
            (quote!(Div), quote!(div)),
            (quote!(BitAnd), quote!(bitand)),
            (quote!(BitOr), quote!(bitor)),
            (quote!(BitXor), quote!(bitxor)),
            (quote!(Shl), quote!(shl)),
            (quote!(Shr), quote!(shr)),
        ]
        .map(|(op_trait, method)| {
            quote! {
                impl<'a, R> core::ops::#op_trait<R> for &'a #ty where #ty: core::ops::#op_trait<R> {
                    type Output = <#ty as core::ops::#op_trait<R>>::Output;
                    #[inline]
                    fn #method(self, rhs: R) -> Self::Output {
                        core::ops::#op_trait::#method(*self, rhs)
                    }
                }
                impl<'a, R: Copy> core::ops::#op_trait<&'a R> for #ty where #ty: core::ops::#op_trait<R> {
                    type Output = <#ty as core::ops::#op_trait<R>>::Output;
                    #[inline]
                    fn #method(self, rhs: &'a R) -> Self::Output {
                        core::ops::#op_trait::#method(self, *rhs)
                    }
                }
            }
        });

        // `x op= y` wherever `x op y` returns a type that converts into `x`'s: never for `+`,
        // `-` and `*`, which widen.
        let assignment = [
            ("BitAnd", "bitand"),
            ("BitOr", "bitor"),
            ("BitXor", "bitxor"),
            ("Div", "div"),
            ("Rem", "rem"),
            ("Shl", "shl"),
            ("Shr", "shr"),
        ]
        .map(|(op_trait, method)| {
            let (assign_trait, assign_method) = (
                format_ident!("{op_trait}Assign"),
                format_ident!("{method}_assign"),
            );
            let (op_trait, method) = (format_ident!("{op_trait}"), format_ident!("{method}"));
            quote! {
                impl<R> core::ops::#assign_trait<R> for #ty
                where
                    #ty: core::ops::#op_trait<R>,
                    <#ty as core::ops::#op_trait<R>>::Output: Into<#ty>,
                {
                    #[track_caller]
                    #[inline]
                    fn #assign_method(&mut self, rhs: R) {
                        *self = core::ops::#op_trait::#method(*self, rhs).into();
                    }
                }
            }
        });

        let mixed_ops = (1..=max).flat_map(|rhs_bits| {
            let rhs = Self::new(rhs_bits, self.signed);
            let wider = self.bits.max(rhs_bits);
            let narrower = self.bits.min(rhs_bits);
            let sum = Self::new(wider + 1, self.signed);
            let difference = Self::new(wider + 1, true);
            let fits_sum = wider < max;
            let fits_product = u16::from(self.bits) + u16::from(rhs_bits) <= u16::from(max);
            [
                fits_sum.then(|| self.op(rhs, (quote!(Add), quote!(add), quote!(+)), sum, sum)),
                fits_sum.then(|| {
                    self.op(
                        rhs,
                        (quote!(Sub), quote!(sub), quote!(-)),
                        difference,
                        difference,
                    )
                }),
                fits_product.then(|| {
                    let product = Self::new(self.bits + rhs_bits, self.signed);
                    self.op(rhs, (quote!(Mul), quote!(mul), quote!(*)), product, product)
                }),
                // The remainder is no wider than either operand.
                Some(self.op(
                    rhs,
                    (quote!(Rem), quote!(rem), quote!(%)),
                    Self::new(narrower, self.signed),
                    Self::new(wider, self.signed),
                )),
            ]
        });

        let conversions = (1..=max)
            .flat_map(|bits| [Self::new(bits, false), Self::new(bits, true)])
            .filter(|&from| from != self)
            .map(|from| self.conversion(from));

        let primitive_conversions = [false, true]
            .into_iter()
            .flat_map(|signed| [8, 16, 32, 64, 128].map(|bits| Self::new(bits, signed)))
            .map(|primitive| {
                self.primitive_conversions(primitive, primitive.primitive(), TokenStream::new())
            });
        // usize and isize, as wide as the target's pointers, which the macro (built for the host)
        // can't know.
        let pointer_conversions = [false, true].into_iter().flat_map(|signed| {
            [16, 32, 64].map(|bits| {
                let path = if signed { quote!(isize) } else { quote!(usize) };
                let width = bits.to_string();
                let cfg = quote! { #[cfg(target_pointer_width = #width)] };
                self.primitive_conversions(Self::new(bits, signed), path, cfg)
            })
        });

        // `true` is 1, which every type but `i1` holds, and `u1` is exactly a `bool`.
        let bool_conversions = (self != Self::new(1, true)).then(|| {
            let to_bool = (self == Self::new(1, false)).then(|| {
                quote! {
                    impl From<#ty> for bool {
                        #[inline]
                        fn from(x: #ty) -> bool {
                            x.0 == 1
                        }
                    }
                }
            });
            quote! {
                impl From<bool> for #ty {
                    #[inline]
                    fn from(x: bool) -> Self {
                        Self(x as #inner)
                    }
                }
                #to_bool
            }
        });

        quote! {
            #[doc = #doc]
            #[cfg_attr(
                feature = "serde",
                derive(serde::Serialize, serde::Deserialize),
                serde(into = #serde_inner, try_from = #serde_inner)
            )]
            #[repr(transparent)]
            #[derive(Debug, Default, Eq, PartialEq, Ord, PartialOrd, Clone, Copy, Hash)]
            pub struct #ty(#inner);

            #allow_modulo_one
            impl #ty {
                /// The smallest value that can be represented by this integer type.
                ///
                /// # Examples
                ///
                /// ```
                /// # use ux2::*;
                #[doc = #min_example]
                /// ```
                pub const MIN: Self = Self(<#inner>::MIN >> #shift);

                /// The largest value that can be represented by this integer type.
                ///
                /// # Examples
                ///
                /// ```
                /// # use ux2::*;
                #[doc = #max_example]
                /// ```
                pub const MAX: Self = Self(<#inner>::MAX >> #shift);

                /// The size of this integer type in bits.
                ///
                /// # Examples
                ///
                /// ```
                /// # use ux2::*;
                #[doc = #bits_example]
                /// ```
                pub const BITS: core::primitive::u32 = #bits;

                /// `x` as this type.
                ///
                /// # Panics
                ///
                /// When `x` is out of range.
                #[track_caller]
                #[inline]
                pub const fn new(x: #inner) -> Self {
                    match Self::checked_new(x) {
                        Some(x) => x,
                        None => panic!("out of range"),
                    }
                }

                /// `x` as this type, or `None` if it's out of range.
                #[inline]
                pub const fn checked_new(x: #inner) -> Option<Self> {
                    if Self::MIN.0 <= x && x <= Self::MAX.0 {
                        Some(Self(x))
                    } else {
                        None
                    }
                }

                /// The low `BITS` bits of `x` as this type, as `as` truncates.
                #[inline]
                pub const fn new_masked(x: #inner) -> Self {
                    Self(x).mask()
                }

                /// The value as the primitive it's stored in.
                #[inline]
                pub const fn get(self) -> #inner {
                    self.0
                }

                /// `x` as this type, if it's in range, for `TryFrom`.
                #[inline]
                const fn try_new(x: #inner) -> Result<Self, TryFromIntError> {
                    match Self::checked_new(x) {
                        Some(x) => Ok(x),
                        None => Err(TryFromIntError),
                    }
                }

                /// Truncates `self.0` to `BITS`, sign-extending a signed type.
                #[inline]
                const fn mask(self) -> Self {
                    Self((self.0 << #shift) >> #shift)
                }

                /// The `BITS` bits of `self`, the bits above them zero.
                #[inline]
                const fn bits(self) -> #unsigned_inner {
                    (self.0 as #unsigned_inner) & (<#unsigned_inner>::MAX >> #shift)
                }

                /// The value whose bits are the low `BITS` bits of `x`.
                #[inline]
                const fn from_bits(x: #unsigned_inner) -> Self {
                    Self(x as #inner).mask()
                }

                /// The number of ones in the binary representation of `self`.
                #[inline]
                pub const fn count_ones(self) -> core::primitive::u32 {
                    self.bits().count_ones()
                }

                /// The number of zeros in the binary representation of `self`.
                #[inline]
                pub const fn count_zeros(self) -> core::primitive::u32 {
                    Self::BITS - self.count_ones()
                }

                /// The number of leading zeros in the binary representation of `self`.
                #[inline]
                pub const fn leading_zeros(self) -> core::primitive::u32 {
                    self.bits().leading_zeros() - #shift
                }

                /// The number of trailing zeros in the binary representation of `self`.
                #[inline]
                pub const fn trailing_zeros(self) -> core::primitive::u32 {
                    let zeros = self.bits().trailing_zeros();
                    if zeros < Self::BITS { zeros } else { Self::BITS }
                }

                /// The number of leading ones in the binary representation of `self`.
                #[inline]
                pub const fn leading_ones(self) -> core::primitive::u32 {
                    (self.bits() << #shift).leading_ones()
                }

                /// The number of trailing ones in the binary representation of `self`.
                #[inline]
                pub const fn trailing_ones(self) -> core::primitive::u32 {
                    self.bits().trailing_ones()
                }

                /// Shifts the bits left by `n` (modulo `BITS`), wrapping the truncated bits to
                /// the end.
                #[inline]
                pub const fn rotate_left(self, n: core::primitive::u32) -> Self {
                    let n = n % Self::BITS;
                    if n == 0 {
                        return self;
                    }
                    let bits = self.bits();
                    Self::from_bits((bits << n) | (bits >> (Self::BITS - n)))
                }

                /// Shifts the bits right by `n` (modulo `BITS`), wrapping the truncated bits to
                /// the start.
                #[inline]
                pub const fn rotate_right(self, n: core::primitive::u32) -> Self {
                    self.rotate_left(Self::BITS - n % Self::BITS)
                }

                /// Reverses the order of the bits.
                #[inline]
                pub const fn reverse_bits(self) -> Self {
                    Self::from_bits(self.bits().reverse_bits() >> #shift)
                }

                #signedness


                /// Create an integer value from its representation as a byte array in big
                /// endian. Bits beyond `BITS` are ignored.
                #[inline]
                pub fn from_be_bytes(bytes: [core::primitive::u8; #bytes]) -> Self {
                    let mut inner = [0; #inner_bytes];
                    inner[#be_start..].copy_from_slice(&bytes);
                    Self(<#inner>::from_be_bytes(inner)).mask()
                }

                /// Create an integer value from its representation as a byte array in little
                /// endian. Bits beyond `BITS` are ignored.
                #[inline]
                pub fn from_le_bytes(bytes: [core::primitive::u8; #bytes]) -> Self {
                    let mut inner = [0; #inner_bytes];
                    inner[..#bytes].copy_from_slice(&bytes);
                    Self(<#inner>::from_le_bytes(inner)).mask()
                }

                /// Create an integer value from its memory representation as a byte array in
                /// native endianness. Bits beyond `BITS` are ignored.
                ///
                /// As the target platform’s native endianness is used, portable code likely
                /// wants to use `from_be_bytes` or `from_le_bytes`, as appropriate instead.
                #[inline]
                pub fn from_ne_bytes(bytes: [core::primitive::u8; #bytes]) -> Self {
                    if cfg!(target_endian = "big") {
                        Self::from_be_bytes(bytes)
                    } else {
                        Self::from_le_bytes(bytes)
                    }
                }

                /// Return the memory representation of this integer as a byte array in
                /// big-endian (network) byte order.
                ///
                #[doc = #to_bytes_doc]
                #[inline]
                pub fn to_be_bytes(self) -> [core::primitive::u8; #bytes] {
                    self.0.to_be_bytes()[#be_start..].try_into().unwrap()
                }

                /// Return the memory representation of this integer as a byte array in
                /// little-endian byte order.
                ///
                #[doc = #to_bytes_doc]
                #[inline]
                pub fn to_le_bytes(self) -> [core::primitive::u8; #bytes] {
                    self.0.to_le_bytes()[..#bytes].try_into().unwrap()
                }

                /// Return the memory representation of this integer as a byte array in
                /// native byte order.
                ///
                /// As the target platform’s native endianness is used, portable code should
                /// use `to_be_bytes` or `to_le_bytes`, as appropriate, instead.
                ///
                #[doc = #to_bytes_doc]
                #[inline]
                pub fn to_ne_bytes(self) -> [core::primitive::u8; #bytes] {
                    if cfg!(target_endian = "big") {
                        self.to_be_bytes()
                    } else {
                        self.to_le_bytes()
                    }
                }

                /// Converts a string slice in a given base to an integer.
                ///
                /// The string is expected to be an optional sign followed by digits.
                /// Leading and trailing whitespace represent an error. Digits are a subset
                /// of these characters, depending on radix:
                ///
                /// - `0-9`
                /// - `a-z`
                /// - `A-Z`
                ///
                /// # Panics
                ///
                /// This function panics if `radix` is not in the range from 2 to 36.
                #[inline]
                pub fn from_str_radix(src: &str, radix: core::primitive::u32) -> Result<Self, ParseIntError> {
                    <#inner>::from_str_radix(src, radix)
                        .ok()
                        .and_then(Self::checked_new)
                        .ok_or(ParseIntError)
                }

                #arithmetic
            }

            impl core::str::FromStr for #ty {
                type Err = ParseIntError;
                #[inline]
                fn from_str(src: &str) -> Result<Self, ParseIntError> {
                    Self::from_str_radix(src, 10)
                }
            }

            // As the primitives' `/`, panicking on overflow (`MIN / -1`) even in release.
            impl core::ops::Div for #ty {
                type Output = Self;
                #[track_caller]
                #[inline]
                fn div(self, rhs: Self) -> Self {
                    match Self::checked_new(self.0 / rhs.0) {
                        Some(x) => x,
                        None => panic!("attempt to divide with overflow"),
                    }
                }
            }

            // As the primitives' `<<` and `>>`: a shift of `BITS` or more panics in debug, and
            // shifts by `rhs % BITS` in release.
            impl core::ops::Shl<core::primitive::u32> for #ty {
                type Output = Self;
                #[track_caller]
                #[inline]
                fn shl(self, rhs: core::primitive::u32) -> Self {
                    debug_assert!(rhs < Self::BITS, "attempt to shift left with overflow");
                    self.wrapping_shl(rhs)
                }
            }
            impl core::ops::Shr<core::primitive::u32> for #ty {
                type Output = Self;
                #[track_caller]
                #[inline]
                fn shr(self, rhs: core::primitive::u32) -> Self {
                    debug_assert!(rhs < Self::BITS, "attempt to shift right with overflow");
                    self.wrapping_shr(rhs)
                }
            }

            impl core::ops::Not for #ty {
                type Output = Self;
                #[inline]
                fn not(self) -> Self {
                    Self(!self.0).mask()
                }
            }
            impl core::ops::Not for &#ty {
                type Output = #ty;
                #[inline]
                fn not(self) -> #ty {
                    !*self
                }
            }

            #neg
            #(#formatting)*
            #(#same_type_ops)*
            #(#by_reference)*
            #(#assignment)*
            #(#mixed_ops)*
            #(#conversions)*
            #(#primitive_conversions)*
            #(#pointer_conversions)*
            #bool_conversions
        }
    }

    /// std's `checked_`, `wrapping_`, `overflowing_` and `saturating_` methods, and `pow`, which
    /// like the primitives' panics on overflow in debug and wraps in release.
    fn arithmetic(self, wrapping_example: &str) -> TokenStream {
        let u32 = quote!(core::primitive::u32);
        let (rhs, exp) = (quote!(rhs), quote!(exp));
        let (rhs_param, exp_param) = (quote!(, rhs: Self), quote!(, exp: #u32));
        // The bound each saturating method returns on overflow.
        let (add_bound, sub_bound, mul_bound, pow_bound, neg_bound) = if self.signed {
            (
                Some(quote!(if rhs.0 < 0 { Self::MIN } else { Self::MAX })),
                Some(quote!(if rhs.0 < 0 { Self::MAX } else { Self::MIN })),
                Some(quote!(if (self.0 < 0) != (rhs.0 < 0) {
                    Self::MIN
                } else {
                    Self::MAX
                })),
                Some(quote!(if self.0 < 0 && exp % 2 == 1 {
                    Self::MIN
                } else {
                    Self::MAX
                })),
                Some(quote!(Self::MAX)),
            )
        } else {
            (
                Some(quote!(Self::MAX)),
                Some(quote!(Self::MIN)),
                Some(quote!(Self::MAX)),
                Some(quote!(Self::MAX)),
                None,
            )
        };
        let families = [
            ("add", "addition", "`self + rhs`", &rhs_param, &rhs, quote!(rhs.0), add_bound),
            ("sub", "subtraction", "`self - rhs`", &rhs_param, &rhs, quote!(rhs.0), sub_bound),
            ("mul", "multiplication", "`self * rhs`", &rhs_param, &rhs, quote!(rhs.0), mul_bound),
            ("pow", "exponentiation", "`self.pow(exp)`", &exp_param, &exp, quote!(exp), pow_bound),
            ("neg", "negation", "`-self`", &TokenStream::new(), &TokenStream::new(), TokenStream::new(), neg_bound),
        ]
        .map(|(name, noun, computes, param, forward, arg, bound)| {
            let checked = format_ident!("checked_{name}");
            let wrapping = format_ident!("wrapping_{name}");
            let overflowing = format_ident!("overflowing_{name}");
            let saturating = format_ident!("saturating_{name}");
            let checked_doc = format!(" Checked {noun}. Computes {computes}, returning `None` if overflow occurred.");
            let wrapping_doc = format!(" Wrapping (modular) {noun}. Computes {computes}, wrapping around at the boundary of the type.");
            let overflowing_doc = format!(" Computes {computes}, returning the wrapped result and whether overflow occurred.");
            let saturating_doc = format!(" Saturating {noun}. Computes {computes}, saturating at `MIN` or `MAX` instead of overflowing.");
            let example = (name == "add").then(|| {
                quote! {
                    ///
                    /// # Examples
                    ///
                    /// ```
                    /// # use ux2::*;
                    #[doc = #wrapping_example]
                    /// ```
                }
            });
            let saturating = bound.map(|bound| {
                quote! {
                    #[doc = #saturating_doc]
                    #[inline]
                    pub const fn #saturating(self #param) -> Self {
                        match self.#checked(#forward) {
                            Some(x) => x,
                            None => #bound,
                        }
                    }
                }
            });
            quote! {
                #[doc = #checked_doc]
                #[inline]
                pub const fn #checked(self #param) -> Option<Self> {
                    match self.0.#checked(#arg) {
                        Some(x) => Self::checked_new(x),
                        None => None,
                    }
                }

                #[doc = #wrapping_doc]
                #example
                #[inline]
                pub const fn #wrapping(self #param) -> Self {
                    Self(self.0.#wrapping(#arg)).mask()
                }

                #[doc = #overflowing_doc]
                #[inline]
                pub const fn #overflowing(self #param) -> (Self, bool) {
                    (self.#wrapping(#forward), self.#checked(#forward).is_none())
                }

                #saturating
            }
        });

        let division = [
            ("checked_div", "division. Computes `self / rhs`"),
            ("checked_rem", "remainder. Computes `self % rhs`"),
        ]
        .map(|(method, doc)| {
            let method = format_ident!("{method}");
            let doc = format!(
                " Checked integer {doc}, returning `None` if `rhs == 0` or overflow occurred."
            );
            quote! {
                #[doc = #doc]
                #[inline]
                pub const fn #method(self, rhs: Self) -> Option<Self> {
                    match self.0.#method(rhs.0) {
                        Some(x) => Self::checked_new(x),
                        None => None,
                    }
                }
            }
        });

        // Unlike the others, a shift overflows only when `rhs` is `BITS` or more.
        let shifts = [("shl", "left", quote!(<<)), ("shr", "right", quote!(>>))].map(|(name, direction, op)| {
            let checked = format_ident!("checked_{name}");
            let wrapping = format_ident!("wrapping_{name}");
            let overflowing = format_ident!("overflowing_{name}");
            let checked_doc = format!(" Checked shift {direction}. Computes `self {op} rhs`, returning `None` if `rhs` is `BITS` or more.");
            let wrapping_doc = format!(" Shift {direction} by `rhs % BITS`.");
            let overflowing_doc = format!(" Shift {direction} by `rhs % BITS`, and whether `rhs` was `BITS` or more.");
            let mask = (name == "shl").then(|| quote!(.mask()));
            quote! {
                #[doc = #checked_doc]
                #[inline]
                pub const fn #checked(self, rhs: #u32) -> Option<Self> {
                    if rhs < Self::BITS {
                        Some(self.#wrapping(rhs))
                    } else {
                        None
                    }
                }

                #[doc = #wrapping_doc]
                #[inline]
                pub const fn #wrapping(self, rhs: #u32) -> Self {
                    Self(self.0 #op (rhs % Self::BITS)) #mask
                }

                #[doc = #overflowing_doc]
                #[inline]
                pub const fn #overflowing(self, rhs: #u32) -> (Self, bool) {
                    (self.#wrapping(rhs), rhs >= Self::BITS)
                }
            }
        });

        quote! {
            /// Raises self to the power of `exp`, using exponentiation by squaring.
            ///
            /// # Panics
            ///
            /// On overflow, in debug. In release it wraps.
            #[track_caller]
            #[inline]
            pub const fn pow(self, exp: #u32) -> Self {
                debug_assert!(self.checked_pow(exp).is_some(), "attempt to multiply with overflow");
                self.wrapping_pow(exp)
            }

            #(#families)*
            #(#division)*
            #(#shifts)*
        }
    }

    /// `impl #op_trait<rhs> for self`, computing in `via`, which both operands convert into.
    fn op(self, rhs: Self, (op_trait, method, op): Operator, out: Self, via: Self) -> TokenStream {
        // Only a remainder computes in a wider type than its output.
        let cast = (via.inner() != out.inner()).then(|| {
            let inner = out.inner().primitive();
            quote! { as #inner }
        });
        let (ty, rhs, out_ty, via) = (self.ident(), rhs.ident(), out.ident(), via.ident());
        // `%` panics when `rhs` is zero, which `#[track_caller]` reports where it's called.
        let track_caller = (method.to_string() == "rem").then(|| quote!(#[track_caller]));
        quote! {
            impl core::ops::#op_trait<#rhs> for #ty {
                type Output = #out_ty;
                #track_caller
                #[inline]
                fn #method(self, rhs: #rhs) -> #out_ty {
                    #out_ty((<#via>::from(self).0 #op <#via>::from(rhs).0) #cast)
                }
            }
        }
    }

    /// `From<from> for self` when every value of `from` fits, otherwise `TryFrom`.
    fn conversion(self, from: Self) -> TokenStream {
        let (ty, inner, from_ty) = (self.ident(), self.inner().primitive(), from.ident());
        if from.fits_in(self) {
            quote! {
                impl From<#from_ty> for #ty {
                    #[inline]
                    fn from(x: #from_ty) -> Self {
                        Self(x.0 as #inner)
                    }
                }
            }
        } else {
            quote! {
                impl TryFrom<#from_ty> for #ty {
                    type Error = TryFromIntError;
                    #[inline]
                    fn try_from(x: #from_ty) -> Result<Self, TryFromIntError> {
                        match <#inner>::try_from(x.0) {
                            Ok(x) => Self::try_new(x),
                            Err(_) => Err(TryFromIntError),
                        }
                    }
                }
            }
        }
    }

    /// Conversions both ways between self and the primitive at `path`, which is as wide as
    /// `primitive`, each `From` when every value fits, otherwise `TryFrom`.
    fn primitive_conversions(
        self,
        primitive: Self,
        path: TokenStream,
        cfg: TokenStream,
    ) -> TokenStream {
        let (ty, inner) = (self.ident(), self.inner().primitive());
        let into_self = if primitive.fits_in(self) {
            quote! {
                #cfg
                impl From<#path> for #ty {
                    #[inline]
                    fn from(x: #path) -> Self {
                        Self(x as #inner)
                    }
                }
            }
        } else {
            quote! {
                #cfg
                impl TryFrom<#path> for #ty {
                    type Error = TryFromIntError;
                    #[inline]
                    fn try_from(x: #path) -> Result<Self, TryFromIntError> {
                        match <#inner>::try_from(x) {
                            Ok(x) => Self::try_new(x),
                            Err(_) => Err(TryFromIntError),
                        }
                    }
                }
            }
        };
        let from_self = if self.fits_in(primitive) {
            quote! {
                #cfg
                impl From<#ty> for #path {
                    #[inline]
                    fn from(x: #ty) -> Self {
                        x.0 as #path
                    }
                }
            }
        } else {
            quote! {
                #cfg
                impl TryFrom<#ty> for #path {
                    type Error = TryFromIntError;
                    #[inline]
                    fn try_from(x: #ty) -> Result<Self, TryFromIntError> {
                        <#path>::try_from(x.0).map_err(|_| TryFromIntError)
                    }
                }
            }
        };
        quote! { #into_self #from_self }
    }
}
