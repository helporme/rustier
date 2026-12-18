use super::{BufferData, Storage};
use crate::{
    JsBufferElement, JsBufferKind, JsEnv, JsHandleError, JsValue,
    node::{HandleScope, checked},
};
use napi_sys::{Status, napi_env, napi_value};
use std::{ffi::c_void, ptr};

static BUFFER_BRAND: u8 = 0;

fn buffer_brand() -> napi_sys::napi_type_tag {
    napi_sys::napi_type_tag {
        lower: ptr::addr_of!(BUFFER_BRAND) as usize as u64,
        upper: 0x726573746965725f,
    }
}

/// A handle to a Rustier typed array backed by a Node.js `ArrayBuffer`.
///
/// The handle keeps the array alive, but cannot prevent JavaScript from
/// detaching its storage. The length and pointers are recorded when the
/// handle is created and are not updated on detachment.
#[derive(Debug)]
pub struct JsBuffer {
    value: JsValue,
    data: BufferData,
}

impl JsBuffer {
    /// Creates a typed array of `len` zeroed elements of the given kind.
    ///
    /// # Errors
    ///
    /// Returns an error if the size exceeds [`isize::MAX`] bytes or Node.js
    /// cannot create the backing store or the typed array.
    pub fn new(js: JsEnv, kind: JsBufferKind, len: usize) -> Result<Self, JsHandleError> {
        Self::with_backing(js, kind, len, |env, bytes| {
            let mut data = ptr::null_mut();
            let backing = checked(js, |out| unsafe {
                napi_sys::napi_create_arraybuffer(env, bytes, &mut data, out)
            })?;
            Ok((backing, BufferData::new(data.cast(), bytes, kind).unwrap()))
        })
    }

    /// Transfers a vector's allocation to a typed array without copying.
    ///
    /// Only the initialized elements are exposed. The finalizer retains
    /// the original capacity so it can free the entire allocation.
    ///
    /// # Errors
    ///
    /// Returns an error if the host disallows external array buffers or
    /// cannot create the typed array.
    pub fn from_vec<T: JsBufferElement>(js: JsEnv, values: Vec<T>) -> Result<Self, JsHandleError> {
        unsafe extern "C" fn finalize(_: napi_env, _: *mut c_void, hint: *mut c_void) {
            drop(unsafe { Box::from_raw(hint.cast::<Storage>()) });
        }

        if values.capacity() == 0 {
            return Self::new(js, T::KIND, 0);
        }

        Self::with_backing(js, T::KIND, values.len(), |env, bytes| {
            let storage = Storage::from_vec(values);
            let ptr = storage.ptr.as_ptr();
            let data = BufferData::new(ptr, bytes, T::KIND)
                .ok_or(JsHandleError::Message("invalid buffer pointer"))?;
            let hint = Box::into_raw(Box::new(storage));
            let backing = checked(js, |out| {
                let status = unsafe {
                    napi_sys::napi_create_external_arraybuffer(
                        env,
                        ptr.cast(),
                        bytes,
                        Some(finalize),
                        hint.cast(),
                        out,
                    )
                };
                // Node may invoke the finalizer even on a failed allocation.
                // Reclaim the owner here only for rejections before handoff.
                if matches!(
                    status,
                    Status::napi_no_external_buffers_allowed
                        | Status::napi_pending_exception
                        | Status::napi_cannot_run_js
                        | Status::napi_invalid_arg
                ) {
                    drop(unsafe { Box::from_raw(hint) });
                }
                status
            })?;
            Ok((backing, data))
        })
    }

    fn with_backing(
        js: JsEnv,
        kind: JsBufferKind,
        len: usize,
        create: impl FnOnce(napi_env, usize) -> Result<(napi_value, BufferData), JsHandleError>,
    ) -> Result<Self, JsHandleError> {
        let bytes = kind.byte_len(len)?;
        let env = js.into_raw() as napi_env;
        let _scope = HandleScope::open(js);
        let (backing, data) = create(env, bytes)?;
        let view = checked(js, |out| unsafe {
            napi_sys::napi_create_typedarray(
                env,
                native_typed_array_kind(kind),
                len,
                backing,
                0,
                out,
            )
        })?;
        checked(js, |_: *mut ()| unsafe {
            napi_sys::napi_type_tag_object(env, view, &buffer_brand())
        })?;
        let value = unsafe { JsValue::from_napi_value(view as usize, js) };
        Ok(Self { value, data })
    }

    /// Returns a handle to the same storage if `value` is an attached
    /// typed array created by this Rustier runtime, or `None` otherwise.
    pub fn from_js_handle(value: JsValue) -> Option<Self> {
        let data = value.with_value(|env, view| {
            let (native, len, data, _) = typed_array_info(env, view)?;
            let mut branded = false;
            let status = unsafe {
                napi_sys::napi_check_object_type_tag(env, view, &buffer_brand(), &mut branded)
            };
            if status != Status::napi_ok || !branded {
                return None;
            }

            use napi_sys::TypedarrayType as Native;
            let kind = match native {
                Native::int8_array => JsBufferKind::I8,
                Native::uint8_array => JsBufferKind::U8,
                Native::int16_array => JsBufferKind::I16,
                Native::uint16_array => JsBufferKind::U16,
                Native::int32_array => JsBufferKind::I32,
                Native::uint32_array => JsBufferKind::U32,
                Native::bigint64_array => JsBufferKind::I64,
                Native::biguint64_array => JsBufferKind::U64,
                Native::float32_array => JsBufferKind::F32,
                Native::float64_array => JsBufferKind::F64,
                _ => return None,
            };
            BufferData::new(data.cast(), len.checked_mul(kind.item_size())?, kind)
        })?;
        Some(Self { value, data })
    }

    /// Returns the element type of the array.
    pub fn kind(&self) -> JsBufferKind {
        self.data.kind
    }

    /// Returns the original length in elements, not bytes.
    pub fn len(&self) -> usize {
        self.data.byte_len / self.data.kind.item_size()
    }

    /// Returns `true` if the original length is zero.
    pub fn is_empty(&self) -> bool {
        self.len() == 0
    }

    /// Returns a pointer to the start of the storage.
    ///
    /// Do not dereference it if the array is empty or detached. A read
    /// must not conflict with a write through another view.
    pub fn ptr(&self) -> *const u8 {
        self.data.data.as_ptr()
    }

    /// Returns a mutable pointer to the start of the storage.
    ///
    /// The restrictions on [`ptr`](Self::ptr) also apply here. A write
    /// requires exclusive access to the affected bytes.
    pub fn mut_ptr(&mut self) -> *mut u8 {
        self.data.data.as_ptr()
    }

    /// Returns another handle to the same JavaScript typed array.
    ///
    /// # Errors
    ///
    /// Returns an error if `env` is not the environment that owns the array.
    pub fn as_js_handle(&mut self, env: JsEnv) -> Result<JsValue, JsHandleError> {
        if self.value.env() != env {
            return Err(JsHandleError::Message(
                "JsValue belongs to another environment",
            ));
        }
        Ok(self.value.clone())
    }

    /// Detaches the backing `ArrayBuffer`, invalidating all its views.
    ///
    /// # Errors
    ///
    /// Returns an error if Node.js fails to detach the buffer.
    ///
    /// # Safety
    ///
    /// All borrows of the storage must have ended. No Rust or JavaScript
    /// code may access the bytes again, including through other views or
    /// previously obtained pointers.
    pub unsafe fn free(self) -> Result<(), JsHandleError> {
        self.value.with_value(|env, value| {
            let Some((_, _, _, buffer)) = typed_array_info(env, value) else {
                return Ok(());
            };
            checked(self.value.env(), |_: *mut ()| unsafe {
                napi_sys::napi_detach_arraybuffer(env, buffer)
            })
            .map_err(Into::into)
        })
    }
}
impl JsValue {
    /// Copies a generated adapter's Uint8Array result before closing its scope.
    #[doc(hidden)]
    pub fn result_bytes(&self) -> Option<Vec<u8>> {
        self.with_value(|env, value| {
            let (kind, len, data, _) = typed_array_info(env, value)?;
            if kind != napi_sys::TypedarrayType::uint8_array || len > isize::MAX as usize {
                return None;
            }
            if len == 0 {
                return Some(Vec::new());
            }
            // `typed_array_info` checked the backing store. No JS runs while
            // copying the initialized view into independent Rust storage.
            Some(unsafe { std::slice::from_raw_parts(data.cast::<u8>(), len) }.to_vec())
        })
    }
}

fn typed_array_info(
    env: napi_env,
    value: napi_value,
) -> Option<(
    napi_sys::napi_typedarray_type,
    usize,
    *mut c_void,
    napi_value,
)> {
    let mut kind = 0;
    let mut len = 0;
    let mut data = ptr::null_mut();
    let mut buffer = ptr::null_mut();
    let status = unsafe {
        napi_sys::napi_get_typedarray_info(
            env,
            value,
            &mut kind,
            &mut len,
            &mut data,
            &mut buffer,
            ptr::null_mut(),
        )
    };
    if status != Status::napi_ok || (data.is_null() && len != 0) {
        return None;
    }

    let mut ordinary = false;
    let status = unsafe { napi_sys::napi_is_arraybuffer(env, buffer, &mut ordinary) };
    if status != Status::napi_ok || !ordinary {
        return None;
    }

    let mut detached = false;
    let status = unsafe { napi_sys::napi_is_detached_arraybuffer(env, buffer, &mut detached) };
    (status == Status::napi_ok && !detached).then_some((kind, len, data, buffer))
}

fn native_typed_array_kind(kind: JsBufferKind) -> napi_sys::napi_typedarray_type {
    use napi_sys::TypedarrayType as Native;

    match kind {
        JsBufferKind::I8 => Native::int8_array,
        JsBufferKind::U8 => Native::uint8_array,
        JsBufferKind::I16 => Native::int16_array,
        JsBufferKind::U16 => Native::uint16_array,
        JsBufferKind::I32 => Native::int32_array,
        JsBufferKind::U32 => Native::uint32_array,
        JsBufferKind::I64 => Native::bigint64_array,
        JsBufferKind::U64 => Native::biguint64_array,
        JsBufferKind::F32 => Native::float32_array,
        JsBufferKind::F64 => Native::float64_array,
    }
}
