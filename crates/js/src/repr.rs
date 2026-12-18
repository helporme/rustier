//! Type-level descriptions of JavaScript values.
//!
//! A representation is used as a type argument, never as an intermediate value.
//! Field order is significant even when two objects have the same keys.

use std::marker::PhantomData;

mod private {
    pub trait Sealed {}
}

/// A JavaScript shape understood by the bridge compiler.
///
/// This trait is sealed. Use an existing representation when implementing
/// [`Js`](crate::Js) for a new Rust type.
pub trait Repr: private::Sealed + 'static {
    /// The fixed number of bytes written by an input, or `None` if it varies.
    /// Memory borrowed through a pointer and length is not counted twice.
    const BYTE_SIZE: Option<usize>;

    #[doc(hidden)]
    const OPTIONAL: bool = false;
}

/// An object whose properties are the ordered tuple of fields `F`.
pub struct Object<F>(PhantomData<F>);

/// An own property named `KEY` with representation `T`.
pub struct Field<const KEY: &'static str, T>(PhantomData<T>);

/// A JavaScript set of values represented by `T`.
pub struct Set<T>(PhantomData<T>);

/// A JavaScript map, or an object when `K` is a string.
pub struct Map<K, V>(PhantomData<(K, V)>);

/// A value that must be transferred by handle, not by inspecting its bytes.
pub enum Handle {}

#[doc(hidden)]
pub struct More<F, Rest>(PhantomData<(F, Rest)>);
#[doc(hidden)]
pub struct Positional<F>(PhantomData<F>);
#[doc(hidden)]
pub struct Tagged<const TAG: &'static str, V>(PhantomData<V>);
#[doc(hidden)]
pub struct Variant<const KEY: &'static str, F, Rest>(PhantomData<(F, Rest)>);
#[doc(hidden)]
pub enum End {}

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
impl<T: Repr> Repr for Option<T> {
    const BYTE_SIZE: Option<usize> = None;
    const OPTIONAL: bool = true;
}

impl<T: Repr> private::Sealed for Vec<T> {}
impl<T: Repr> Repr for Vec<T> {
    const BYTE_SIZE: Option<usize> = None;
}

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
impl<T: Repr> Repr for Set<T> {
    const BYTE_SIZE: Option<usize> = None;
}

impl<K: Repr, V: Repr> private::Sealed for Map<K, V> {}
impl<K: Repr, V: Repr> Repr for Map<K, V> {
    const BYTE_SIZE: Option<usize> = None;
}

impl<const TAG: &'static str, V: 'static> private::Sealed for Tagged<TAG, V> {}
impl<const TAG: &'static str, V: 'static> Repr for Tagged<TAG, V> {
    const BYTE_SIZE: Option<usize> = None;
}

macro_rules! tuples {
    ([$($prev:ident,)*] $next:ident $(, $rest:ident)*) => {
        impl<$($prev: Repr,)* $next: Repr> private::Sealed for ($($prev,)* $next,) {}
        impl<$($prev: Repr,)* $next: Repr> Repr for ($($prev,)* $next,) {
            const BYTE_SIZE: Option<usize> = {
                let mut total = 0usize;
                let mut fixed = true;
                let sizes = [$($prev::BYTE_SIZE,)* $next::BYTE_SIZE];
                let mut i = 0;
                while i < sizes.len() {
                    if let Some(size) = sizes[i] {
                        total += size;
                    } else {
                        fixed = false;
                        break;
                    }
                    i += 1;
                }
                if fixed { Some(total) } else { None }
            };
        }
        tuples!([$($prev,)* $next,] $($rest),*);
    };
    ([$($prev:ident,)*]) => {};
}

tuples!([] A, B, C, D, E, F, G, H, I, J, K, L, M, N, O, P);
