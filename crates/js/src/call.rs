//! Deferred JavaScript calls and their owned Rust inputs.

use crate::{JsEnv, JsError, handle::borrow::RustHandle};
use rustier_sys::JsValue as SysValue;
use std::borrow::Cow;

pub struct Call<F>(pub F);

impl<T, F: FnOnce(JsEnv) -> Result<T, JsError>> Call<F> {
    pub fn at(self, env: JsEnv) -> Result<T, JsError> {
        (self.0)(env)
    }
}

impl<T, F: FnOnce(JsEnv) -> Result<T, JsError>> JsMacro for Call<F> {
    type Output = T;

    fn at(self, env: JsEnv) -> Result<T, JsError> {
        self.at(env)
    }
}

pub enum Input<'a> {
    Value(Cow<'a, SysValue>),
    Rust(RustHandle),
}

/// A call constructed by the [`crate::js!`] macro.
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
    /// By default this is [`crate::JsValue`] if the body contains a `return` with a value,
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
