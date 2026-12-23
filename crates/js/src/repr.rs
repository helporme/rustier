//! Representations for implementing [`Js`](crate::Js) by hand.
//!
//! A representation describes a conversion using types, not values.
//! For example, an object with a numeric `x` and a boolean `visible`
//! property has the following representation:
//!
//! ```
//! # use rustier_js as rustier;
//! use rustier::repr::{Field, Object, Repr};
//!
//! type Point = Object<(Field<"x", i32>, Field<"visible", bool>)>;
//! assert_eq!(Point::BYTE_SIZE, Some(5));
//! ```
//!
//! Field order matters. See [`Encoder`](crate::Encoder) for an example of
//! writing and reading an object.

use std::marker::PhantomData;

mod private {
    pub trait Sealed {}
}

/// The JavaScript representation of a Rust type.
///
/// This trait is sealed. Use an existing representation when implementing
/// [`Js`](crate::Js) for a new Rust type.
pub trait Repr: private::Sealed + 'static {
    /// The fixed size of an encoded input in bytes, or `None` if the size
    /// depends on the value. This is not the size of the Rust type in memory.
    /// For a particular value, use [`Js::byte_size`](crate::Js::byte_size).
    const BYTE_SIZE: Option<usize> = None;
}

/// An object whose properties are an ordered tuple `F` of [`Field`] types.
pub struct Object<F>(PhantomData<F>);

/// An own property named `KEY` with representation `T`.
pub struct Field<const KEY: &'static str, T>(PhantomData<T>);

/// A JavaScript set of values represented by `T`.
pub struct Set<T>(PhantomData<T>);

/// A JavaScript object if `K` is `String` or `char`, and a `Map` otherwise.
pub struct Map<K, V>(PhantomData<(K, V)>);

/// A handle to shared storage or a Rust value, as used by
/// [`JsBuffer`](crate::JsBuffer) and [`Rs`](crate::Rs).
pub enum Handle {}

/// Concatenates two ordered groups of fields.
///
/// Use this instead of a single tuple in [`Object`] or [`Positional`]
/// when there are more than 16 fields. `F` holds the first 16 and `Rest`
/// holds the remaining tuple or another `More`.
pub struct More<F, Rest>(PhantomData<(F, Rest)>);

/// A tuple struct or tuple variant represented by a JavaScript array.
///
/// `F` lists [`Field`] types with keys `"0"`, `"1"`, and so on.
pub struct Positional<F>(PhantomData<F>);

/// An enum represented by an object with a tag property named `TAG`.
///
/// `V` lists the [`Variant`]s in declaration order. For example, the
/// following represents `{ type: "Idle" }` or `{ type: "Move", x: 5 }`:
///
/// ```
/// # use rustier_js as rustier;
/// use rustier::repr::{End, Field, Object, Tagged, Variant};
///
/// type Move = Object<(Field<"x", i32>,)>;
/// type Event = Tagged<"type", Variant<"Idle", Object<()>, Variant<"Move", Move, End>>>;
/// ```
pub struct Tagged<const TAG: &'static str, V>(PhantomData<V>);

/// One case of a [`Tagged`] enum. `KEY` is the tag's string value and
/// `F` describes the fields as an [`Object`] or [`Positional`] array.
/// `Rest` is the next variant or [`End`].
pub struct Variant<const KEY: &'static str, F, Rest>(PhantomData<(F, Rest)>);

/// The end of a [`Variant`] list.
pub enum End {}

/// A reference to the enclosing type in a [recursive shape](crate::abi::Recursive).
///
/// For example, the shape of the `children: Vec<Self>` field in a tree
/// uses `Vec<BackRef>` instead of repeating the tree's shape indefinitely.
pub enum BackRef {}

/// An [indexed enum](crate::abi::UnitEnum) named `NAME` with unit variants `V`.
///
/// `V` is a list of [`Variant`]s with `()` fields. A call can pass a
/// four-byte index instead of the variant's name when both sides agree
/// on this list. The JavaScript value is still a string.
pub struct UnitEnum<const NAME: &'static str, V>(PhantomData<V>);

impl<const NAME: &'static str, V: 'static> private::Sealed for UnitEnum<NAME, V> {}
impl<const NAME: &'static str, V: 'static> Repr for UnitEnum<NAME, V> {
    const BYTE_SIZE: Option<usize> = Some(4);
}

macro_rules! fixed {
    ($($ty:ty => $size:expr),+ $(,)?) => {$(
        impl private::Sealed for $ty {}
        impl Repr for $ty {
            const BYTE_SIZE: Option<usize> = Some($size);
        }
    )+};
}

fixed!(
    () => 0, bool => 1, i8 => 1, u8 => 1, i16 => 2, u16 => 2,
    i32 => 4, u32 => 4, f32 => 4, f64 => 8, crate::JsValue => 4, Handle => 4,
    char => 4, i64 => 8, u64 => 8, i128 => 16, u128 => 16,
    usize => size_of::<usize>(), isize => size_of::<isize>(),
);

impl private::Sealed for String {}
impl Repr for String {
    const BYTE_SIZE: Option<usize> = if cfg!(target_family = "wasm") {
        Some(size_of::<usize>() + 4)
    } else {
        None
    };
}

impl<T: Repr> private::Sealed for Option<T> {}
impl<T: Repr> Repr for Option<T> {}

impl<T: Repr> private::Sealed for Vec<T> {}
impl<T: Repr> Repr for Vec<T> {}

impl<T: Repr, const N: usize> private::Sealed for [T; N] {}
impl<T: Repr, const N: usize> Repr for [T; N] {
    const BYTE_SIZE: Option<usize> = match T::BYTE_SIZE {
        Some(size) => size.checked_mul(N),
        None if N == 0 => Some(0),
        None => None,
    };
}

impl<const KEY: &'static str, T: Repr> private::Sealed for Field<KEY, T> {}
impl<const KEY: &'static str, T: Repr> Repr for Field<KEY, T> {
    const BYTE_SIZE: Option<usize> = T::BYTE_SIZE;
}

impl<F: Repr> private::Sealed for Object<F> {}
impl<F: Repr> Repr for Object<F> {
    const BYTE_SIZE: Option<usize> = F::BYTE_SIZE;
}

impl<F: Repr, Rest: Repr> private::Sealed for More<F, Rest> {}
impl<F: Repr, Rest: Repr> Repr for More<F, Rest> {
    const BYTE_SIZE: Option<usize> = <(F, Rest)>::BYTE_SIZE;
}

impl<F: Repr> private::Sealed for Positional<F> {}
impl<F: Repr> Repr for Positional<F> {
    const BYTE_SIZE: Option<usize> = F::BYTE_SIZE;
}

impl<T: Repr> private::Sealed for Set<T> {}
impl<T: Repr> Repr for Set<T> {}

impl<K: Repr, V: Repr> private::Sealed for Map<K, V> {}
impl<K: Repr, V: Repr> Repr for Map<K, V> {}

impl<const TAG: &'static str, V: 'static> private::Sealed for Tagged<TAG, V> {}
impl<const TAG: &'static str, V: 'static> Repr for Tagged<TAG, V> {}

const fn tuple_size(mut fields: &[Option<usize>]) -> Option<usize> {
    let mut total = 0usize;
    while let [first, rest @ ..] = fields {
        let Some(size) = first else { return None };
        let Some(next) = total.checked_add(*size) else {
            return None;
        };
        total = next;
        fields = rest;
    }
    Some(total)
}

macro_rules! tuples {
    ([$($prev:ident,)*] $next:ident $(, $rest:ident)*) => {
        impl<$($prev: Repr,)* $next: Repr> private::Sealed for ($($prev,)* $next,) {}
        impl<$($prev: Repr,)* $next: Repr> Repr for ($($prev,)* $next,) {
            const BYTE_SIZE: Option<usize> = tuple_size(&[$($prev::BYTE_SIZE,)* $next::BYTE_SIZE]);
        }
        tuples!([$($prev,)* $next,] $($rest),*);
    };
    ([$($prev:ident,)*]) => {};
}

tuples!([] A, B, C, D, E, F, G, H, I, J, K, L, M, N, O, P);
