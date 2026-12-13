//! Deferred JavaScript calls and their owned Rust inputs.

use crate::{JsEnv, JsError, JsValue, handle::borrow::RustHandle, js};
use rustier_sys::JsValue as SysValue;
use std::{any::Any, borrow::Cow};

pub struct Capture<T>(pub T);

impl<'a> Capture<&'a JsValue> {
    pub fn capture(self) -> Input<'a> {
        Input::Value(Cow::Borrowed(self.0.as_ref()))
    }
}

pub trait CaptureOwned<M> {
    fn capture(self) -> Input<'static>;
}

impl<T: 'static + OwnedInput<M>, M> CaptureOwned<M> for Capture<T> {
    fn capture(self) -> Input<'static> {
        Input::new(self.0)
    }
}

/// Inference marker used by `js!` to reject direct reference inputs. For a
/// reference both implementations apply, so the marker cannot be inferred.
pub trait OwnedInput<Marker> {}
impl<T> OwnedInput<()> for T {}
impl<T: ?Sized> OwnedInput<&()> for &T {}
impl<T: ?Sized> OwnedInput<&()> for &mut T {}

/// Tells `js!` to export this existing `RustHandle` and don’t put it inside a new one.
struct ExposeHandleAsIs(RustHandle);

pub fn expose_handle(handle: RustHandle, env: JsEnv) -> Result<JsValue, JsError> {
    let input = ExposeHandleAsIs(handle);
    js!(return @{input}).at(env)
}

/// An argument captured by [`js!`] before the JavaScript function is called.
pub enum Input<'a> {
    /// A JavaScript number.
    Number(f64),
    /// A signed 64-bit integer passed as a bigint.
    I64(i64),
    /// An unsigned 64-bit integer passed as a bigint.
    U64(u64),
    /// A signed 128-bit integer passed as a bigint.
    I128(i128),
    /// An unsigned 128-bit integer passed as a bigint.
    U128(u128),
    /// A JavaScript boolean.
    Boolean(bool),
    /// The JavaScript value `undefined`, corresponding to `()`.
    Undefined,
    /// A string to copy into JavaScript.
    String(String),
    /// A value already held by the JavaScript environment.
    Value(Cow<'a, SysValue>),
    /// A Rust value to expose through an opaque handle.
    Rust(RustHandle),
}

impl<'a> Input<'a> {
    /// Captures the result of an interpolation without calling JavaScript.
    fn new<T: 'static>(value: T) -> Self {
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
            return Self::Value(Cow::Owned(v.take().unwrap().into()));
        }
        if let Some(handle) = any.downcast_mut::<Option<ExposeHandleAsIs>>() {
            return Self::Rust(handle.take().unwrap().0);
        }
        Self::Rust(RustHandle::new(owned.unwrap()))
    }

    /// Creates a primitive in `env` or returns an existing JavaScript value.
    ///
    /// Returns `Err(handle)` if the caller must first create a JavaScript
    /// object to hold the Rust value.
    pub fn into_value(self, env: JsEnv) -> Result<Cow<'a, SysValue>, RustHandle> {
        let env = env.into();
        let value = match self {
            Self::Number(n) => SysValue::number(env, n),
            Self::I64(n) => SysValue::i64(env, n),
            Self::U64(n) => SysValue::u64(env, n),
            Self::I128(n) => SysValue::i128(env, n),
            Self::U128(n) => SysValue::u128(env, n),
            Self::Boolean(b) => SysValue::boolean(env, b),
            Self::Undefined => SysValue::undefined(env),
            Self::String(s) => SysValue::string(env, &s),
            Self::Value(v) => return Ok(v),
            Self::Rust(handle) => return Err(handle),
        };
        Ok(Cow::Owned(value))
    }
}

/// A call constructed by the [`js!`] macro.
///
/// Use this trait to return a call from a function without specifying the
/// environment in which it will run.
///
/// # Examples
///
/// ```
/// # use rustier_js as rustier;
/// use rustier::{JsMacro, JsValue, js};
///
/// fn square(n: f64) -> impl JsMacro<Output = JsValue> {
///     js!(return @{n} * @{n})
/// }
/// ```
pub trait JsMacro {
    /// The type returned on success.
    ///
    /// This is [`JsValue`] if the body contains a `return` with a value,
    /// and `()` otherwise. Returns in nested functions do not count.
    type Output;

    /// Executes the call in `env`, consuming the captured arguments.
    ///
    /// # Errors
    ///
    /// Returns an error if the call cannot be made in `env` or if the
    /// JavaScript function throws an exception.
    ///
    /// # Examples
    ///
    /// ```
    /// # use rustier_js::{JsEnv, js};
    /// # fn example(env: JsEnv) {
    /// let call = js!(throw new Error("not ready"));
    /// let error = call.at(env).unwrap_err();
    /// assert_eq!(error.to_string(), "not ready");
    /// # }
    /// ```
    fn at(self, env: JsEnv) -> Result<Self::Output, JsError>;
}
