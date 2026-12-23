//! Deferred JavaScript calls and their owned Rust inputs.

use crate::{JsEnv, JsError};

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

/// A deferred call created by [`js!`](crate::js!).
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
    /// The Rust result type inferred or specified in [`js!`](crate::js!).
    type Output;

    /// Executes the call in `env`, consuming the captured arguments.
    ///
    /// # Errors
    ///
    /// Returns an error if an argument belongs to another environment,
    /// JavaScript throws, or an argument or result cannot be converted.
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
