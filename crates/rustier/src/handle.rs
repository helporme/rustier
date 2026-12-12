pub(crate) mod borrow;

use crate::{FromJs, JsCallError, JsEnv, JsValue, ToJs, js::call::expose_handle};
pub(crate) use borrow::RustHandle;
pub use borrow::{HandleMut, HandleRef};
use std::marker::PhantomData;

/// A typed owner of a Rust value shared with JavaScript.
pub struct RsValueHandle<T> {
    handle: RustHandle,
    marker: PhantomData<T>,
}

impl<T: 'static> RsValueHandle<T> {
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

impl<T: 'static> FromJs for RsValueHandle<T> {
    fn from_js(value: JsValue) -> Result<Self, JsCallError> {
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

impl<T: 'static> ToJs for RsValueHandle<T> {
    fn to_js(self, env: JsEnv) -> Result<JsValue, JsCallError> {
        expose_handle(self.handle, env)
    }
}
