//! Simple wrapper for const generics.
//! # Usage
//! Currently 'the type of const parameters must not depend on other generic parameters' (E0770).
//! ```compile_fail
//! struct A<N, const C : N>(N);
//! ```
//! With this crate we can solve this by wrapping cosnt generic.
//! ```
//! # use core::mem;
//! # use core::ops::Add;
//! use const_generic_wrap::*;
//! struct A<N, C>(N, C) where C : ConstWrap<BaseType = N>;
//! // WrapU32 is ZST, so the size of A is as same as u32.
//! assert_eq!(mem::size_of::<WrapU32<12>>(), 0);
//! assert_eq!(mem::size_of::<A::<u32, WrapU32<12>>>(), mem::size_of::<u32>());
//!
//! // you can selectively use const or non const
//! struct B<N, C>(N, C) where C : ConstOrValue<N>, N : Constable; // or it can be C : Into<N>
//! fn add_b<N, C>(v : B<N, C>) -> N where N : Add<Output = N> + Constable, C : ConstOrValue<N>{
//!     v.0 + v.1.into()
//! }
//! let b_non_const = B(31, 11);
//! let b_const = B(31, WrapI32::<11>);
//! assert_eq!(add_b(b_non_const), add_b(b_const));
//! ```

#![no_std]
#![cfg_attr(feature = "unstable", feature(const_evaluatable_checked))]
#![cfg_attr(feature = "unstable", feature(const_generics))]

use core::cmp::Ordering;
pub(crate) use seal::*;
mod seal {
    /// Seal the ConstWrap not to be implemented with outer type.
    pub trait WrapSeal {}
    /// Seal the Constable not to be implemented with outer type.
    pub trait ConstableSeal {}
    /// Seal the ConstOrValue not to be implemented with outer type.
    pub trait ConstOrValueSeal<T> {}
}

/// Marker that shows it wraps const generic.
pub trait ConstWrap:
    Clone + Copy + Default + Eq + core::hash::Hash + PartialEq + PartialOrd + Ord + WrapSeal
{
    /// Type which is wrapped.
    type BaseType: Constable;
    /// Value which is wrapped.
    const VALUE: Self::BaseType;
}

/// Trait that can be a wrapped const generic or a owned value.
///
/// This trait is sealed and cannot be implemented outside this crate.
pub trait ConstOrValue<T>: Into<T> + ConstOrValueSeal<T> {
    /// Whether `Self` is a const generic wrapper whose value as `T` is fixed by its type.
    ///
    /// This is `true` for the wrapper types (such as [`WrapI32`]) converted into their
    /// base type or a reference to it, and `false` for the identity impl `T: ConstOrValue<T>`.
    /// The identity impl reports `false` even when `T` is itself a wrapper type,
    /// so use [`ConstWrap`] to check whether a type is a wrapper.
    ///
    /// ```
    /// use const_generic_wrap::*;
    /// assert!(<WrapI32<3> as ConstOrValue<i32>>::IS_CONST_WRAP);
    /// assert!(<WrapI32<3> as ConstOrValue<&i32>>::IS_CONST_WRAP);
    /// assert!(!<i32 as ConstOrValue<i32>>::IS_CONST_WRAP);
    /// assert!(!<WrapI32<3> as ConstOrValue<WrapI32<3>>>::IS_CONST_WRAP);
    /// ```
    const IS_CONST_WRAP: bool;
}

impl<T> ConstOrValueSeal<T> for T {}
impl<T> ConstOrValue<T> for T {
    const IS_CONST_WRAP: bool = false;
}

/// Marker that shows it can be used in const generic.
pub trait Constable: ConstableSeal {}

/// A lists of types for a specified values.
pub trait ConstIntTypes: Constable {
    type Zero: ConstWrap;
    type One: ConstWrap;
}

/// Failed to convert to const wrap type. 
#[derive(Clone, Copy, Debug, Default, Eq, Hash, PartialEq, PartialOrd, Ord)]
pub struct MismatchConstError;

macro_rules! wrap_impl {
    ($tb: ty, $t : ident) => {
        /// Const generic wrapper.
        #[derive(Clone, Copy, Debug, Default, Eq, Hash, PartialEq, PartialOrd, Ord)]
        pub struct $t<const T: $tb>;
        impl ConstableSeal for $tb{}
        impl Constable for $tb {}
        impl<const T: $tb> WrapSeal for $t<T>{}
        impl<const T: $tb> ConstWrap for $t<T> {
            type BaseType = $tb;
            const VALUE : $tb = T;
        }
        impl<const T: $tb> ConstOrValueSeal<$tb> for $t<T> {}
        impl<const T: $tb> ConstOrValue<$tb> for $t<T> {
            const IS_CONST_WRAP : bool = true;
        }
        impl<'a, const T: $tb> ConstOrValueSeal<&'a $tb> for $t<T> {}
        impl<'a, const T: $tb> ConstOrValue<&'a $tb> for $t<T> {
            const IS_CONST_WRAP : bool = true;
        }
        impl<const T: $tb> From<$t<T>> for $tb {
            fn from(_ : $t<T>) -> $tb { T }
        }
        impl<'a, const T: $tb> From<$t<T>> for &'a $tb {
            fn from(_ : $t<T>) -> &'a $tb { &T }
        }
        impl<const T: $tb> core::convert::TryFrom<$tb> for $t<T> {
            type Error = MismatchConstError;
            fn try_from(value : $tb) -> Result<$t<T>, MismatchConstError> {
                if value == T {
                    Ok($t)
                }else{
                    Err(MismatchConstError)
                }
            }
        }
        impl<const T: $tb> PartialEq<$tb> for $t<T> {
            fn eq(&self, other: &$tb) -> bool { T.eq(other)}
        }
        impl<const T: $tb> PartialOrd<$tb> for $t<T> {
            fn partial_cmp(&self, other: &$tb) -> Option<Ordering> { T.partial_cmp(other)}
        }
    };
    [$(($tb: ty, $t : tt)),*$(,)*] => {
        $(
            wrap_impl!($tb, $t);
        )*
    };
}

wrap_impl![
    (u8, WrapU8),
    (u16, WrapU16),
    (u32, WrapU32),
    (u64, WrapU64),
    (usize, WrapUSIZE),
    (i8, WrapI8),
    (i16, WrapI16),
    (i32, WrapI32),
    (i64, WrapI64),
    (isize, WrapISIZE),
    (bool, WrapBOOL),
    (char, WrapCHAR),
];

macro_rules! wrap_impl_ints {
    ($tb: ty, $t : ident) => {
        impl ConstIntTypes for $tb{
            type Zero = $t<0>;
            type One = $t<1>;
        }
    };
    [$(($tb: ty, $t : tt)),*$(,)*] => {
        $(
            wrap_impl_ints!($tb, $t);
        )*
    };
}

wrap_impl_ints![
    (u8, WrapU8),
    (u16, WrapU16),
    (u32, WrapU32),
    (u64, WrapU64),
    (usize, WrapUSIZE),
    (i8, WrapI8),
    (i16, WrapI16),
    (i32, WrapI32),
    (i64, WrapI64),
    (isize, WrapISIZE),
];

#[cfg(feature = "typenum")]
mod typenum_bridge;

#[cfg(test)]
mod tests {

    use crate::*;
    #[test]
    fn wrap_unwrap() {
        let n3 = WrapI32::<3>;
        assert_eq!(0, core::mem::size_of_val(&n3));
        let m: i32 = n3.into();
        assert_eq!(3, m);
    }

    #[test]
    fn is_const_wrap() {
        assert!(<WrapI32<3> as ConstOrValue<i32>>::IS_CONST_WRAP);
        assert!(!<i32 as ConstOrValue<i32>>::IS_CONST_WRAP);
    }

    #[test]
    fn const_or_value_ref() {
        fn get<'a, C: ConstOrValue<&'a i32>>(c: C) -> i32 {
            *c.into()
        }
        assert_eq!(get(WrapI32::<5>), 5);
        assert_eq!(get(&5), 5);
    }
}

/// `ConstOrValue` is sealed.
/// ```compile_fail
/// use const_generic_wrap::ConstOrValue;
/// struct NotConst(u32);
/// impl From<NotConst> for u32 { fn from(v: NotConst) -> u32 { v.0 } }
/// impl ConstOrValue<u32> for NotConst { const IS_CONST_WRAP: bool = true; }
/// ```
#[cfg(doctest)]
struct ConstOrValueIsSealed;
