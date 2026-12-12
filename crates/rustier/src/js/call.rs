//! Deferred JavaScript calls and their owned Rust inputs.

use crate::{JsCallError, JsEnv, JsValue, handle::RustHandle, js, sys::js as js_imp};
use std::any::Any;

/// Inference marker used by `js!` to reject direct reference inputs. For a
/// reference both implementations apply, so the marker cannot be inferred.
pub trait OwnedInput<Marker> {}
impl<T> OwnedInput<()> for T {}
impl<T: ?Sized> OwnedInput<&()> for &T {}
impl<T: ?Sized> OwnedInput<&()> for &mut T {}

/// Tells `js!` to export this existing `RustHandle` and don’t put it inside a new one.
struct ExposeHandleAsIs(RustHandle);

#[doc(hidden)]
pub fn write_handle<T: 'static>(value: T, env: JsEnv) -> Result<JsValue, JsCallError> {
    expose_handle(RustHandle::new(value), env)
}

pub(crate) fn expose_handle(handle: RustHandle, env: JsEnv) -> Result<JsValue, JsCallError> {
    let input = ExposeHandleAsIs(handle);
    js!(return @{input}).at(env)
}

/// An evaluated interpolation held by a deferred `js!` call until execution.
pub enum Input {
    /// A supported Rust integer or float represented as a JavaScript number.
    Number(f64),
    I64(i64),
    U64(u64),
    I128(i128),
    U128(u128),
    /// A Rust boolean.
    Boolean(bool),
    /// Rust `()`, passed to JavaScript as `undefined`.
    Undefined,
    /// An owned Rust string.
    String(String),
    /// An existing JavaScript value, passed without changing its identity.
    Value(JsValue),
    /// An opaque Rust value whose ownership will pass to a JavaScript `Rs` handle.
    Rust(RustHandle),
}

impl Input {
    pub fn new<T: 'static + OwnedInput<M>, M>(value: T) -> Self {
        let any = &value as &dyn Any;
        macro_rules! numbers {
            ($($ty:ty),*) => { $(if let Some(n) = any.downcast_ref::<$ty>() {
                return Self::Number(f64::from(*n));
            })* };
        }
        numbers!(i8, i16, i32, u8, u16, u32, f32, f64);
        if let Some(n) = any.downcast_ref::<i64>() {
            return Self::I64(*n);
        }
        if let Some(n) = any.downcast_ref::<i128>() {
            return Self::I128(*n);
        }
        if let Some(n) = any.downcast_ref::<usize>() {
            return Self::U64(*n as u64);
        }
        if let Some(n) = any.downcast_ref::<u64>() {
            return Self::U64(*n);
        }
        if let Some(n) = any.downcast_ref::<u128>() {
            return Self::U128(*n);
        }
        if let Some(b) = any.downcast_ref::<bool>() {
            return Self::Boolean(*b);
        }
        if any.is::<()>() {
            return Self::Undefined;
        }

        let mut owned = Some(value);
        let any = &mut owned as &mut dyn Any;
        if let Some(s) = any.downcast_mut::<Option<String>>() {
            return Self::String(s.take().unwrap());
        }
        if let Some(v) = any.downcast_mut::<Option<JsValue>>() {
            return Self::Value(v.take().unwrap());
        }
        if let Some(handle) = any.downcast_mut::<Option<ExposeHandleAsIs>>() {
            return Self::Rust(handle.take().unwrap().0);
        }
        Self::Rust(RustHandle::new(owned.unwrap()))
    }

    /// Converts a primitive in `env` or returns an existing JavaScript value.
    /// `Err(handle)` hands an opaque value to the bridge to construct its `Rs`
    /// object; it does not mean JavaScript threw an exception.
    pub fn into_value(self, env: JsEnv) -> Result<JsValue, RustHandle> {
        let inner = match self {
            Self::Number(n) => js_imp::JsValue::number(env.inner, n),
            Self::I64(n) => js_imp::JsValue::i64(env.inner, n),
            Self::U64(n) => js_imp::JsValue::u64(env.inner, n),
            Self::I128(n) => js_imp::JsValue::i128(env.inner, n),
            Self::U128(n) => js_imp::JsValue::u128(env.inner, n),
            Self::Boolean(b) => js_imp::JsValue::boolean(env.inner, b),
            Self::Undefined => js_imp::JsValue::undefined(env.inner),
            Self::String(s) => js_imp::JsValue::string(env.inner, &s),
            Self::Value(v) => return Ok(v),
            Self::Rust(handle) => return Err(handle),
        };
        Ok(JsValue { inner })
    }
}

/// A deferred, single-use JavaScript call.
pub trait JsMacro {
    /// [`JsValue`] for a body with a value-bearing return, otherwise `()`.
    type Output;

    /// Executes the body in `env`.
    fn at(self, env: JsEnv) -> Result<Self::Output, JsCallError>;
}
