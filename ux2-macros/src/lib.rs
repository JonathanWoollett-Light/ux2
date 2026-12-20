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

        let checked = [
            ("checked_add", "addition. Computes `self + rhs`, returning `None` if overflow occurred."),
            ("checked_sub", "subtraction. Computes `self - rhs`, returning `None` if overflow occurred."),
            ("checked_mul", "multiplication. Computes `self * rhs`, returning `None` if overflow occurred."),
            ("checked_div", "division. Computes `self / rhs`, returning `None` if `rhs == 0` or overflow occurred."),
        ]
        .map(|(method, doc)| {
            let method = format_ident!("{method}");
            let doc = format!(" Checked integer {doc}");
            quote! {
                #[doc = #doc]
                pub fn #method(self, rhs: Self) -> Option<Self> {
                    self.0.#method(rhs.0).and_then(Self::in_range)
                }
            }
        });

        let abs = self.signed.then(|| {
            let unsigned = Self::new(self.bits, false).ident();
            quote! {
                /// The absolute value of `self`, as the unsigned type of the same width, which
                /// holds even `|MIN|`.
                pub const fn abs(self) -> #unsigned {
                    #unsigned(self.0.unsigned_abs())
                }
            }
        });
        let neg = self.signed.then(|| {
            quote! {
                impl core::ops::Neg for #ty {
                    type Output = Self;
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
        ]
        .map(|(op_trait, method)| {
            quote! {
                impl<'a, R> core::ops::#op_trait<R> for &'a #ty where #ty: core::ops::#op_trait<R> {
                    type Output = <#ty as core::ops::#op_trait<R>>::Output;
                    fn #method(self, rhs: R) -> Self::Output {
                        core::ops::#op_trait::#method(*self, rhs)
                    }
                }
                impl<'a, R: Copy> core::ops::#op_trait<&'a R> for #ty where #ty: core::ops::#op_trait<R> {
                    type Output = <#ty as core::ops::#op_trait<R>>::Output;
                    fn #method(self, rhs: &'a R) -> Self::Output {
                        core::ops::#op_trait::#method(self, *rhs)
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

        let primitive_conversions = [8, 16, 32, 64, 128].map(|bits| {
            let primitive = Self::new(bits, self.signed);
            self.primitive_conversions(primitive, primitive.primitive(), TokenStream::new())
        });
        // usize and isize, as wide as the target's pointers, which the macro (built for the host)
        // can't know.
        let pointer_conversions = [16, 32, 64].map(|bits| {
            let path = if self.signed {
                quote!(isize)
            } else {
                quote!(usize)
            };
            let width = bits.to_string();
            let cfg = quote! { #[cfg(target_pointer_width = #width)] };
            self.primitive_conversions(Self::new(bits, self.signed), path, cfg)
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
                pub const fn new(x: #inner) -> Self {
                    match Self::in_range(x) {
                        Some(x) => x,
                        None => panic!("out of range"),
                    }
                }

                /// `x` as this type, if it's in range.
                const fn in_range(x: #inner) -> Option<Self> {
                    if Self::MIN.0 <= x && x <= Self::MAX.0 {
                        Some(Self(x))
                    } else {
                        None
                    }
                }

                /// `x` as this type, if it's in range, for `TryFrom`.
                const fn try_new(x: #inner) -> Result<Self, TryFromIntError> {
                    match Self::in_range(x) {
                        Some(x) => Ok(x),
                        None => Err(TryFromIntError),
                    }
                }

                /// Truncates `self.0` to `BITS`, sign-extending a signed type.
                const fn mask(self) -> Self {
                    Self((self.0 << #shift) >> #shift)
                }

                /// The `BITS` bits of `self`, the bits above them zero.
                const fn bits(self) -> #unsigned_inner {
                    (self.0 as #unsigned_inner) & (<#unsigned_inner>::MAX >> #shift)
                }

                #abs

                /// Create an integer value from its representation as a byte array in big
                /// endian. Bits beyond `BITS` are ignored.
                pub fn from_be_bytes(bytes: [core::primitive::u8; #bytes]) -> Self {
                    let mut inner = [0; #inner_bytes];
                    inner[#be_start..].copy_from_slice(&bytes);
                    Self(<#inner>::from_be_bytes(inner)).mask()
                }

                /// Create an integer value from its representation as a byte array in little
                /// endian. Bits beyond `BITS` are ignored.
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
                pub fn to_be_bytes(self) -> [core::primitive::u8; #bytes] {
                    self.0.to_be_bytes()[#be_start..].try_into().unwrap()
                }

                /// Return the memory representation of this integer as a byte array in
                /// little-endian byte order.
                ///
                #[doc = #to_bytes_doc]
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
                pub fn from_str_radix(src: &str, radix: core::primitive::u32) -> Result<Self, ParseIntError> {
                    <#inner>::from_str_radix(src, radix)
                        .ok()
                        .and_then(Self::in_range)
                        .ok_or(ParseIntError)
                }

                /// Raises self to the power of `exp`, using exponentiation by squaring.
                ///
                /// # Panics
                ///
                /// On overflow, in debug. In release it wraps.
                #[track_caller]
                pub fn pow(self, exp: core::primitive::u32) -> Self {
                    debug_assert!(
                        matches!(self.0.checked_pow(exp).map(Self::in_range), Some(Some(_))),
                        "attempt to multiply with overflow"
                    );
                    Self(self.0.wrapping_pow(exp)).mask()
                }

                #(#checked)*

                /// Wrapping (modular) addition. Computes `self + rhs`, wrapping around at
                /// the boundary of the type.
                ///
                /// # Examples
                ///
                /// ```
                /// # use ux2::*;
                #[doc = #wrapping_example]
                /// ```
                pub fn wrapping_add(self, rhs: Self) -> Self {
                    Self(self.0.wrapping_add(rhs.0)).mask()
                }

                /// Wrapping (modular) subtraction. Computes `self - rhs`, wrapping around
                /// at the boundary of the type.
                pub fn wrapping_sub(self, rhs: Self) -> Self {
                    Self(self.0.wrapping_sub(rhs.0)).mask()
                }
            }

            // As the primitives' `/`, panicking on overflow (`MIN / -1`) even in release.
            impl core::ops::Div for #ty {
                type Output = Self;
                #[track_caller]
                fn div(self, rhs: Self) -> Self {
                    match Self::in_range(self.0 / rhs.0) {
                        Some(x) => x,
                        None => panic!("attempt to divide with overflow"),
                    }
                }
            }

            impl core::ops::Not for #ty {
                type Output = Self;
                fn not(self) -> Self {
                    Self(!self.0).mask()
                }
            }
            impl core::ops::Not for &#ty {
                type Output = #ty;
                fn not(self) -> #ty {
                    !*self
                }
            }

            #neg
            #(#formatting)*
            #(#same_type_ops)*
            #(#by_reference)*
            #(#mixed_ops)*
            #(#conversions)*
            #(#primitive_conversions)*
            #(#pointer_conversions)*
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
        quote! {
            impl core::ops::#op_trait<#rhs> for #ty {
                type Output = #out_ty;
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
                    fn from(x: #from_ty) -> Self {
                        Self(x.0 as #inner)
                    }
                }
            }
        } else {
            quote! {
                impl TryFrom<#from_ty> for #ty {
                    type Error = TryFromIntError;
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
                    fn try_from(x: #ty) -> Result<Self, TryFromIntError> {
                        <#path>::try_from(x.0).map_err(|_| TryFromIntError)
                    }
                }
            }
        };
        quote! { #into_self #from_self }
    }
}
