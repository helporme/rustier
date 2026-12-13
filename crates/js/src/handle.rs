//! Keeping Rust values alive in JavaScript.
//!
//! A [`RsValueHandle`] lets JavaScript store a Rust value and pass it back
//! to Rust without inspecting or copying it. Rust code can borrow the
//! value or take ownership of it. Borrowing is checked at run time, so
//! reentering Rust from JavaScript cannot create conflicting borrows.

pub(crate) mod borrow;

use crate::{FromJs, JsEnv, JsError, JsValue, ToJs, call::expose_handle};
use borrow::RustHandle;
pub use borrow::{HandleMut, HandleRef};
use std::marker::PhantomData;

/// A shared handle to a Rust value of type `T`.
///
/// All handles to the same value share its borrow state. There may be any
/// number of shared borrows or one mutable borrow, but not both. Attempts
/// to acquire an incompatible borrow return `None` without blocking.
///
/// [`take`](Self::take) moves the value out of all the handles at once.
/// Otherwise the value is dropped when the last owner releases it.
/// JavaScript may retain an owner until its handle is finalized.
///
/// # Examples
///
/// ```
/// # use rustier_js as rustier;
/// use rustier::RsValueHandle;
///
/// let handle = RsValueHandle::new(String::from("a"));
/// handle.borrow_mut().unwrap().push('b');
///
/// let s = handle.borrow().unwrap();
/// assert_eq!(&*s, "ab");
/// assert!(handle.take().is_none());
/// drop(s);
///
/// assert_eq!(handle.take().as_deref(), Some("ab"));
/// assert!(handle.borrow().is_none());
/// ```
// FIXME: rename to Rs?
pub struct RsValueHandle<T> {
    handle: RustHandle,
    marker: PhantomData<T>,
}

impl<T: 'static> RsValueHandle<T> {
    /// Moves `value` into a new handle without calling JavaScript.
    pub fn new(value: T) -> Self {
        Self {
            handle: RustHandle::new(value),
            marker: PhantomData,
        }
    }

    /// Consumes the handle and returns an opaque JavaScript object that
    /// holds it. The Rust value itself is not converted.
    ///
    /// # Errors
    ///
    /// Returns an error if the runtime cannot create the JavaScript handle.
    ///
    /// # Examples
    ///
    /// ```
    /// # use rustier_js::{JsError, JsEnv, RsValueHandle};
    /// # fn example(env: JsEnv) -> Result<(), JsError> {
    /// let handle = RsValueHandle::new(vec![1_u8, 2]);
    /// let object = handle.into_value(env)?;
    /// let handle = RsValueHandle::<Vec<u8>>::try_from(object)?;
    /// assert_eq!(handle.take(), Some(vec![1, 2]));
    /// # Ok(()) }
    /// ```
    pub fn into_value(self, env: JsEnv) -> Result<JsValue, JsError> {
        expose_handle(self.handle, env)
    }

    /// Immutably borrows the value until the returned guard is dropped.
    ///
    /// Returns `None` if the value has been taken or cannot be borrowed
    /// because it is mutably borrowed.
    ///
    /// # Examples
    ///
    /// ```
    /// # use rustier_js as rustier;
    /// use rustier::RsValueHandle;
    ///
    /// let handle = RsValueHandle::new(5);
    /// let a = handle.borrow().unwrap();
    /// let b = handle.borrow().unwrap();
    /// assert_eq!(*a, *b);
    /// assert!(handle.borrow_mut().is_none());
    /// ```
    pub fn borrow(&self) -> Option<HandleRef<'_, T>> {
        self.handle.borrow().ok()
    }

    /// Mutably borrows the value until the returned guard is dropped.
    ///
    /// Returns `None` if the value has been taken or is already borrowed.
    ///
    /// # Examples
    ///
    /// ```
    /// # use rustier_js as rustier;
    /// use rustier::RsValueHandle;
    ///
    /// let handle = RsValueHandle::new(5);
    /// {
    ///     let mut n = handle.borrow_mut().unwrap();
    ///     assert!(handle.borrow().is_none());
    ///     *n += 1;
    /// }
    /// assert_eq!(*handle.borrow().unwrap(), 6);
    /// ```
    pub fn borrow_mut(&self) -> Option<HandleMut<'_, T>> {
        self.handle.borrow_mut().ok()
    }

    /// Takes the value out of the handle, leaving it empty.
    ///
    /// Returns `None` if the value has already been taken or is borrowed.
    /// A failed attempt does not change the value.
    ///
    /// # Examples
    ///
    /// ```
    /// # use rustier_js as rustier;
    /// use rustier::RsValueHandle;
    ///
    /// let handle = RsValueHandle::new(42);
    /// assert_eq!(handle.take(), Some(42));
    /// assert_eq!(handle.take(), None);
    /// ```
    pub fn take(&self) -> Option<T> {
        self.handle.take().ok()
    }
}

impl<T: 'static> ToJs for RsValueHandle<T> {
    fn to_js(self, env: JsEnv) -> Result<JsValue, JsError> {
        self.into_value(env)
    }
}

impl<T: 'static> FromJs for RsValueHandle<T> {
    fn from_js(value: JsValue) -> Result<Self, JsError> {
        value.try_into()
    }
}

impl<T: 'static> TryFrom<JsValue> for RsValueHandle<T> {
    type Error = JsError;

    fn try_from(value: JsValue) -> Result<Self, JsError> {
        let address = crate::js!(
            const value = @{value.clone()};
            if (__rustier_has_handle(value)) {
                return value[" __UNSAFE_ptr"];
            }
        )
        .at(value.env())?
        .as_usize()
        .ok_or_else(|| JsError::new("expected a registered Rust handle"))?;

        // The brand identifies an immutable pointer, and `value` roots its
        // JavaScript owner until we acquire our own reference.
        let handle = unsafe { RustHandle::clone_from_raw(address) };
        if !handle.is::<T>() {
            return Err(JsError::new(format!(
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

/// Methods for recovering a [`RsValueHandle`] from a [`JsValue`].
///
/// Recovering a handle checks the original Rust type, not whether the
/// value is still present. A handle can therefore be recovered even after
/// [`RsValueHandle::take`] has emptied it.
///
/// # Examples
///
/// ```
/// # use rustier_js::{JsError, JsEnv, RsValueHandle};
/// # use rustier_js as rustier;
/// use rustier::handle::JsValueHandleExt;
///
/// # fn example(env: JsEnv) -> Result<(), JsError> {
/// let object = RsValueHandle::new(7_u32).into_value(env)?;
/// assert!(object.as_rust_handle::<i32>().is_none());
///
/// let a = object.as_rust_handle::<u32>().unwrap();
/// let b = object.into_rust_handle::<u32>().unwrap();
/// assert_eq!(a.take(), Some(7));
/// assert_eq!(b.take(), None);
/// # Ok(()) }
/// ```
pub trait JsValueHandleExt {
    /// Returns a handle to the same Rust value, or `None` if this is not
    /// a registered handle for `T`.
    fn as_rust_handle<T: 'static>(&self) -> Option<RsValueHandle<T>>;

    /// Consumes the JavaScript value, returning its Rust handle if it
    /// represents a `T`, or `None` otherwise.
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
