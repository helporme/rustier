use crate::{JsEnv, JsHandleError, JsValue};
use napi_sys::{
    Status, napi_close_handle_scope, napi_env, napi_get_and_clear_last_exception,
    napi_handle_scope, napi_is_exception_pending, napi_open_handle_scope, napi_status,
};

/// A Node-API scope for temporary JavaScript values.
///
/// Raw handles created in this scope are valid only until the scope
/// closes. Creating a handle panics if Node-API rejects the operation,
/// unless the method returns a `Result`.
pub struct HandleScope {
    pub(crate) env: JsEnv,
    raw: napi_handle_scope,
}

/// A JavaScript value borrowed from a Node-API [`HandleScope`].
///
/// Use [`own`](Self::own) to keep the value after the scope closes.
#[derive(Debug, Clone, Copy)]
pub struct LocalValue<'scope> {
    pub(crate) scope: &'scope JsEnv,
    pub(crate) raw: napi_sys::napi_value,
}

impl<'scope> LocalValue<'scope> {
    /// # Safety
    /// `raw` must belong to `env` and remain live for `'scope`.
    pub unsafe fn from_raw(env: &'scope JsEnv, raw: napi_sys::napi_value) -> Self {
        Self { scope: env, raw }
    }

    pub fn as_raw(self) -> napi_sys::napi_value {
        self.raw
    }

    pub fn environment(self) -> JsEnv {
        *self.scope
    }

    pub(crate) fn env(self) -> napi_env {
        self.scope.into_raw() as napi_env
    }
}

impl HandleScope {
    pub(crate) fn open(js: JsEnv) -> Self {
        let env = js.into_raw() as napi_env;
        let raw = call(|out| unsafe { napi_open_handle_scope(env, out) });
        Self { env: js, raw }
    }

    /// Opens a scope in `env` for the duration of `call`.
    ///
    /// # Panics
    ///
    /// Panics if Node-API cannot open the scope.
    #[inline]
    pub fn with<T>(env: JsEnv, call: impl FnOnce(&Self) -> T) -> T {
        call(&Self::open(env))
    }

    /// Creates a local JavaScript number.
    #[inline]
    pub fn number(&self, n: f64) -> napi_sys::napi_value {
        call(|out| unsafe { napi_sys::napi_create_double(self.env.into_raw() as napi_env, n, out) })
    }

    /// Returns a local handle to `true` or `false`.
    pub fn boolean(&self, b: bool) -> napi_sys::napi_value {
        call(|out| unsafe { napi_sys::napi_get_boolean(self.env.into_raw() as napi_env, b, out) })
    }

    /// Returns a local handle to `undefined`.
    pub fn undefined(&self) -> napi_sys::napi_value {
        call(|out| unsafe { napi_sys::napi_get_undefined(self.env.into_raw() as napi_env, out) })
    }

    /// Creates a local bigint from a signed 64-bit integer.
    pub fn i64(&self, n: i64) -> napi_sys::napi_value {
        call(|out| unsafe {
            napi_sys::napi_create_bigint_int64(self.env.into_raw() as napi_env, n, out)
        })
    }

    /// Creates a local bigint from an unsigned 64-bit integer.
    pub fn u64(&self, n: u64) -> napi_sys::napi_value {
        call(|out| unsafe {
            napi_sys::napi_create_bigint_uint64(self.env.into_raw() as napi_env, n, out)
        })
    }

    /// Creates a local bigint from a signed 128-bit integer.
    pub fn i128(&self, n: i128) -> napi_sys::napi_value {
        self.bigint(n.is_negative(), n.unsigned_abs())
    }

    /// Creates a local bigint from an unsigned 128-bit integer.
    pub fn u128(&self, n: u128) -> napi_sys::napi_value {
        self.bigint(false, n)
    }

    fn bigint(&self, negative: bool, magnitude: u128) -> napi_sys::napi_value {
        let words = [magnitude as u64, (magnitude >> 64) as u64];
        call(|out| unsafe {
            napi_sys::napi_create_bigint_words(
                self.env.into_raw() as napi_env,
                negative.into(),
                words.len(),
                words.as_ptr(),
                out,
            )
        })
    }

    /// Copies `s` into a local JavaScript string.
    pub fn string(&self, s: &str) -> napi_sys::napi_value {
        unsafe { Self::local_string(self.env, s) }
    }

    /// # Safety
    /// `js` must have an active Node-API handle scope.
    pub unsafe fn local_string(js: JsEnv, s: &str) -> napi_sys::napi_value {
        let env = js.into_raw() as napi_env;
        if s.len() < 256 {
            return call(|out| unsafe {
                napi_sys::napi_create_string_utf8(env, s.as_ptr().cast(), s.len() as isize, out)
            });
        }
        if s.is_ascii() {
            return call(|out| unsafe {
                napi_sys::napi_create_string_latin1(env, s.as_ptr().cast(), s.len() as isize, out)
            });
        }

        let mut units = Vec::with_capacity(s.len());
        units.extend(s.encode_utf16());
        call(|out| unsafe {
            napi_sys::napi_create_string_utf16(env, units.as_ptr(), units.len() as isize, out)
        })
    }

    /// Copies `bytes` into a local Node.js `Buffer`, returning an error
    /// if Node-API cannot allocate it.
    pub fn buffer(&self, bytes: &[u8]) -> Result<napi_sys::napi_value, JsHandleError> {
        checked(self.env, |out| unsafe {
            napi_sys::napi_create_buffer_copy(
                self.env.into_raw() as napi_env,
                bytes.len(),
                bytes.as_ptr().cast(),
                std::ptr::null_mut(),
                out,
            )
        })
        .map_err(Into::into)
    }

    /// Packs an encoded record into local arguments and returns the
    /// initialized part of `slots`. Records larger than 32 bytes use a
    /// single [`buffer`](Self::buffer), whose allocation can fail.
    pub fn record_args<'a>(
        &self,
        input: &[u8],
        slots: &'a mut [napi_sys::napi_value; 8],
    ) -> Result<&'a [napi_sys::napi_value], JsHandleError> {
        let mut bytes = [0; 32];
        if input.len() > bytes.len() {
            slots[0] = self.buffer(input)?;
            return Ok(&slots[..1]);
        }

        let slots = &mut slots[..input.len().div_ceil(4).max(1)];
        bytes[..input.len()].copy_from_slice(input);
        for (slot, word) in slots.iter_mut().zip(bytes.as_chunks::<4>().0) {
            *slot = self.number(u32::from_le_bytes(*word).into());
        }
        Ok(slots)
    }

    /// Returns a local handle, or an error if `value` belongs to another
    /// environment.
    pub fn value(&self, value: &JsValue) -> Result<napi_sys::napi_value, JsHandleError> {
        if value.env() != self.env {
            return Err(JsHandleError::Message(
                "JsValue belongs to another JavaScript environment",
            ));
        }
        Ok(value.value(self.env.into_raw() as napi_env))
    }
}

impl Drop for HandleScope {
    fn drop(&mut self) {
        unsafe {
            napi_close_handle_scope(self.env.into_raw() as napi_env, self.raw);
        }
    }
}

#[inline]
pub fn try_call<T: Default>(
    operation: impl FnOnce(*mut T) -> napi_status,
) -> Result<T, napi_status> {
    let mut output = T::default();
    match operation(&mut output) {
        Status::napi_ok => Ok(output),
        status => Err(status),
    }
}

pub fn checked<T: Default>(
    js: JsEnv,
    operation: impl FnOnce(*mut T) -> napi_status,
) -> Result<T, JsValue> {
    try_call(operation).map_err(|status| exception(js, status))
}

#[cold]
fn exception(js: JsEnv, status: napi_status) -> JsValue {
    let env = js.into_raw() as napi_env;
    let pending = call(|result| unsafe { napi_is_exception_pending(env, result) });

    if pending {
        let exception = call(|result| unsafe { napi_get_and_clear_last_exception(env, result) });

        return unsafe { JsValue::from_napi_value(exception as usize, js) };
    }

    if status == Status::napi_no_external_buffers_allowed {
        return JsValue::type_error(js, "external buffers are not supported");
    }

    JsValue::type_error(
        js,
        &format!("Node-API operation failed with status {status}"),
    )
}

pub fn call<T: Default>(operation: impl FnOnce(*mut T) -> napi_status) -> T {
    try_call(operation)
        .unwrap_or_else(|status| panic!("Node-API operation failed with status {status}"))
}
