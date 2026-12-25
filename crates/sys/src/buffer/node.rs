use super::{BufferData, Storage};
use crate::{
    JsBufferElement, JsBufferKind, JsEnv, JsHandleError, JsValue,
    node::{HandleScope, LocalValue, checked, try_call},
};
use napi_sys::{Status, TypedarrayType as Native, napi_env, napi_typedarray_type, napi_value};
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
            napi_sys::napi_create_typedarray(env, kind.native(), len, backing, 0, out)
        })?;
        checked(js, |_: *mut ()| unsafe {
            napi_sys::napi_type_tag_object(env, view, &buffer_brand())
        })?;
        let value = unsafe { JsValue::retain_object(js, view) };
        Ok(Self { value, data })
    }

    /// Returns a handle to the same storage if `value` is an attached
    /// typed array created by this Rustier runtime, or `None` otherwise.
    pub fn from_js_handle(value: JsValue) -> Option<Self> {
        let data =
            value.with_value(|env, view| Self::registered(env, view).map(|(data, _)| data))?;
        Some(Self { value, data })
    }

    fn registered(env: napi_env, view: napi_value) -> Option<(BufferData, napi_value)> {
        let (native, len, data, backing) = typed_array_info(env, view)?;
        if !try_call(|out| unsafe {
            napi_sys::napi_check_object_type_tag(env, view, &buffer_brand(), out)
        })
        .ok()?
        {
            return None;
        }

        let kind = JsBufferKind::from_native(native)?;
        let data = BufferData::new(data.cast(), len.checked_mul(kind.item_size())?, kind)?;
        Some((data, backing))
    }

    pub(crate) unsafe fn release_registered(
        js: JsEnv,
        view: napi_value,
    ) -> Result<(), JsHandleError> {
        let env = js.into_raw() as napi_env;
        let Some((_, backing)) = Self::registered(env, view) else {
            return Ok(());
        };
        checked(js, |_: *mut ()| unsafe {
            napi_sys::napi_detach_arraybuffer(env, backing)
        })
        .map_err(Into::into)
    }

    /// Consumes the buffer and returns its typed array without copying.
    ///
    /// # Errors
    ///
    /// Returns an error if `env` does not own the array.
    pub fn into_js_handle(self, env: JsEnv) -> Result<JsValue, JsHandleError> {
        self.check_env(env)?;
        Ok(self.value)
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
        self.check_env(env)?;
        Ok(self.value.clone())
    }

    fn check_env(&self, env: JsEnv) -> Result<(), JsHandleError> {
        if self.value.env() != env {
            return Err(JsHandleError::Message(
                "JsValue belongs to another environment",
            ));
        }
        Ok(())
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
impl LocalValue<'_> {
    pub fn copy_typed<T: JsBufferElement>(self, start: usize, count: usize) -> Option<Vec<T>> {
        let (kind, len, data, _) = typed_array_info(self.napi_env(), self.raw)?;
        if kind != T::KIND.native() || start.checked_add(count)? > len || count == 0 {
            return None;
        }
        let bytes = T::KIND.byte_len(count).ok()?;
        let mut values = Vec::<T>::with_capacity(count);
        // The view already includes its byte offset. No JS runs between checking
        // the non-shared backing store and copying its (possibly unaligned) bytes.
        unsafe {
            let source = data.cast::<u8>().add(start.checked_mul(size_of::<T>())?);
            source.copy_to_nonoverlapping(values.as_mut_ptr().cast(), bytes);
            values.set_len(count);
        }
        Some(values)
    }

    /// Calls `read` with a snapshot of a `Uint8Array` result, or returns
    /// `None` if the value is not a readable byte array.
    pub fn with_result<T>(self, read: impl FnOnce(&[u8]) -> T) -> Option<T> {
        let (kind, len, data, _) = typed_array_info(self.napi_env(), self.raw)?;
        if kind != Native::uint8_array || len > isize::MAX as usize {
            return None;
        }
        if len == 0 {
            return Some(read(&[]));
        }
        // Snapshot even small results: a custom decoder may reenter JS.
        let bytes = unsafe { std::slice::from_raw_parts(data.cast::<u8>(), len) };
        if len <= 64 {
            let mut local = [0; 64];
            local[..len].copy_from_slice(bytes);
            return Some(read(&local[..len]));
        }
        let owned = bytes.to_vec();
        Some(read(&owned))
    }
}

fn typed_array_info(
    env: napi_env,
    value: napi_value,
) -> Option<(napi_typedarray_type, usize, *mut c_void, napi_value)> {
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

    if !try_call(|out| unsafe { napi_sys::napi_is_arraybuffer(env, buffer, out) }).ok()?
        || try_call(|out| unsafe { napi_sys::napi_is_detached_arraybuffer(env, buffer, out) })
            .ok()?
    {
        return None;
    }

    Some((kind, len, data, buffer))
}

macro_rules! native_kinds {
    ($($kind:ident => $native:ident),+ $(,)?) => {
        impl JsBufferKind {
            fn native(self) -> napi_typedarray_type {
                match self { $(Self::$kind => Native::$native,)+ }
            }
            fn from_native(kind: napi_typedarray_type) -> Option<Self> {
                match kind { $(Native::$native => Some(Self::$kind),)+ _ => None }
            }
        }
    };
}

native_kinds! {
    I8 => int8_array, U8 => uint8_array,
    I16 => int16_array, U16 => uint16_array,
    I32 => int32_array, U32 => uint32_array,
    I64 => bigint64_array, U64 => biguint64_array,
    F32 => float32_array, F64 => float64_array,
}
