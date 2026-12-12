pub(crate) mod borrow;

use crate::{JsCallError, JsEnv, JsValue, call::expose_handle};
pub(crate) use borrow::RustHandle;
pub use borrow::{HandleMut, HandleRef};
use std::marker::PhantomData;

/// A typed owner of a Rust value shared with JavaScript.
pub struct RsValueHandle<T> {
    handle: RustHandle,
    marker: PhantomData<T>,
}

impl<T: 'static> RsValueHandle<T> {
    pub fn new(value: T) -> Self {
        Self {
            handle: RustHandle::new(value),
            marker: PhantomData,
        }
    }

    pub fn into_value(self, env: JsEnv) -> Result<JsValue, JsCallError> {
        expose_handle(self.handle, env)
    }

    /// Borrows the value unless it was moved or is mutably borrowed.
    pub fn borrow(&self) -> Option<HandleRef<'_, T>> {
        self.handle.borrow().ok()
    }

    /// Borrows the value exclusively unless it was moved or is already borrowed.
    pub fn borrow_mut(&self) -> Option<HandleMut<'_, T>> {
        self.handle.borrow_mut().ok()
    }

    /// Moves the value out once, provided there are no outstanding borrows.
    pub fn take(&self) -> Option<T> {
        self.handle.take().ok()
    }
}

impl<T: 'static> TryFrom<JsValue> for RsValueHandle<T> {
    type Error = JsCallError;

    fn try_from(value: JsValue) -> Result<Self, JsCallError> {
        let address = crate::js!(
            const value = @{value.clone()};
            if (__rustier_has_handle(value)) {
                return value[" __UNSAFE_ptr"];
            }
        )
        .at(value.env())?
        .as_usize()
        .ok_or_else(|| JsCallError::new("expected a registered Rust handle"))?;

        // The brand identifies an immutable pointer, and `value` roots its
        // JavaScript owner until we acquire our own reference.
        let handle = unsafe { RustHandle::clone_from_raw(address) };
        if !handle.is::<T>() {
            return Err(JsCallError::new(format!(
                "expected Rust handle for `{}`",
                std::any::type_name::<T>()
            )));
        }

        Ok(Self {
            handle,
            marker: PhantomData,
        })
    }
}

/// Typed Rust handle access for JavaScript values.
pub trait JsValueHandleExt {
    fn as_rust_handle<T: 'static>(&self) -> Option<RsValueHandle<T>>;
    fn into_rust_handle<T: 'static>(self) -> Option<RsValueHandle<T>>;
}

impl JsValueHandleExt for JsValue {
    fn as_rust_handle<T: 'static>(&self) -> Option<RsValueHandle<T>> {
        self.clone().into_rust_handle()
    }

    fn into_rust_handle<T: 'static>(self) -> Option<RsValueHandle<T>> {
        self.try_into().ok()
    }
}
