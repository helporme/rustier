//! Working with opaque Rust values in JavaScript.
//!
//! Wrap a value in [`Rs`] to pass it through JavaScript without converting
//! its contents. Use [`JsValueHandleExt`] to recover the handle from a
//! [`JsRef`], or [`Rs::try_from`] if you need an error on failure.
//!
//! In an `rs` template, owned values are converted by default. Use
//! [`into_handle`](IntoHandle::into_handle) to keep a value in Rust.
//! Borrow it in later calls with `&T` or `&mut T`, or use [`take`] to
//! move it out of the handle.
//!
//! ```js
//! import { rs } from 'rustier'
//!
//! const handle = rs`vec![1u32, 2].into_handle()`
//! rs`let v: &mut Vec<u32> = ${handle}; v.push(3);`
//! const values = rs`take::<Vec<u32>>(${handle})` // [1, 2, 3]
//! ```

pub(crate) mod borrow;

use crate::{Decoder, Encoder, Js, JsEnv, JsError, JsRef};
use borrow::RustHandle;
pub use borrow::{HandleMut, HandleRef};
use std::marker::PhantomData;

/// Moves a Rust value into an opaque handle instead of converting its contents.
pub trait IntoHandle: Sized + 'static {
    /// Equivalent to [`Rs::from`].
    fn into_handle(self) -> Rs<Self> {
        Rs::from(self)
    }
}

impl<T: 'static> IntoHandle for T {}

/// Moves the value out of a handle, leaving all its aliases empty.
///
/// Unlike [`Rs::take`], this consumes the handle and reports why the move
/// failed. In an `rs` template, use `take(${handle})?` to propagate the error.
///
/// # Errors
///
/// Returns an error if the value is borrowed or has already been taken.
///
/// # Examples
///
/// ```
/// # use rustier_js as rustier;
/// use rustier::handle::{IntoHandle, take};
///
/// let handle = vec![1, 2, 3].into_handle();
/// let values = take(handle).unwrap();
/// assert_eq!(values, [1, 2, 3]);
/// ```
pub fn take<T: 'static>(handle: Rs<T>) -> Result<T, JsError> {
    handle
        .handle
        .take()
        .map_err(|error| JsError::new(error.to_string()))
}

/// A shared handle to a Rust value of type `T`.
///
/// JavaScript can store the handle and pass it back, but cannot inspect
/// the value. `T` need not implement [`Js`].
///
/// All handles to the same value share its borrow state. There may be any
/// number of shared borrows or one mutable borrow, but not both. Attempts
/// to acquire an incompatible borrow return `None` without blocking.
/// Drop the guard before calling JavaScript if it may call back into
/// Rust and borrow the same value.
///
/// [`take`](Self::take) moves the value out of all the handles at once.
/// Otherwise the value is dropped when the last owner releases it.
/// JavaScript may retain an owner until its handle is finalized.
///
/// # Examples
///
/// ```
/// # use rustier_js as rustier;
/// use rustier::Rs;
///
/// let handle = Rs::new(String::from("a"));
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
pub struct Rs<T> {
    handle: RustHandle,
    marker: PhantomData<T>,
}

impl<T: 'static> Rs<T> {
    /// Keeps `value` in Rust, even if it implements [`Js`].
    ///
    /// Equivalent to [`new`](Self::new). To recover an existing handle
    /// from a JavaScript value, use [`try_from`](Self::try_from) instead.
    pub fn from(value: T) -> Self {
        Self::new(value)
    }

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
    /// # use rustier_js::{JsError, JsEnv, Rs};
    /// # fn example(env: JsEnv) -> Result<(), JsError> {
    /// let handle = Rs::new(vec![1_u8, 2]);
    /// let object = handle.into_value(env)?;
    /// let handle = Rs::<Vec<u8>>::try_from(object)?;
    /// assert_eq!(handle.take(), Some(vec![1, 2]));
    /// # Ok(()) }
    /// ```
    pub fn into_value(self, env: JsEnv) -> Result<JsRef, JsError> {
        let address = self.handle.as_raw();
        let value = crate::js!(return __rustier_new_handle(@{address})).at(env)?;
        self.handle.into_raw();
        Ok(value)
    }

    /// Immutably borrows the value until the returned guard is dropped.
    ///
    /// Returns `None` if the value has been [taken](Self::take) or is
    /// mutably borrowed.
    ///
    /// # Examples
    ///
    /// ```
    /// # use rustier_js as rustier;
    /// use rustier::Rs;
    ///
    /// let handle = Rs::new(5);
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
    /// use rustier::Rs;
    ///
    /// let handle = Rs::new(5);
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

    /// Moves the value out, leaving **all** handles to it empty.
    ///
    /// Returns `None` if the value has already been taken or is borrowed.
    /// A failed attempt does not change the value.
    ///
    /// # Examples
    ///
    /// ```
    /// # use rustier_js as rustier;
    /// use rustier::Rs;
    ///
    /// let handle = Rs::new(42);
    /// assert_eq!(handle.take(), Some(42));
    /// assert_eq!(handle.take(), None);
    /// ```
    pub fn take(&self) -> Option<T> {
        self.handle.take().ok()
    }
}

unsafe impl<T: 'static> Js for Rs<T> {
    type Repr = crate::repr::Handle;

    fn encode(self, out: &mut Encoder) -> Result<(), JsError> {
        out.value(self.into_value(out.env)?)
    }

    fn decode(input: &mut Decoder) -> Result<Self, JsError> {
        JsRef::decode(input)?.try_into()
    }
}

impl<T: 'static> TryFrom<JsRef> for Rs<T> {
    type Error = JsError;

    /// Recovers a handle without taking the value it holds.
    ///
    /// # Errors
    ///
    /// Returns an error if `value` is not a Rustier handle or the original
    /// Rust type is not `T`. An empty handle still has its original type.
    fn try_from(value: JsRef) -> Result<Self, JsError> {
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

/// Methods for recovering an [`Rs`] from a [`JsRef`].
///
/// Both methods perform the same type check as [`Rs::try_from`], but
/// return `None` instead of an error.
///
/// # Examples
///
/// ```
/// # use rustier_js::{JsError, JsEnv, Rs};
/// # use rustier_js as rustier;
/// use rustier::handle::JsValueHandleExt;
///
/// # fn example(env: JsEnv) -> Result<(), JsError> {
/// let object = Rs::new(7_u32).into_value(env)?;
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
    fn as_rust_handle<T: 'static>(&self) -> Option<Rs<T>>;

    /// Consumes the JavaScript value, returning its Rust handle if it
    /// represents a `T`, or `None` otherwise.
    fn into_rust_handle<T: 'static>(self) -> Option<Rs<T>>;
}

impl JsValueHandleExt for crate::JsValue<'_> {
    fn as_rust_handle<T: 'static>(&self) -> Option<Rs<T>> {
        self.retain().into_rust_handle()
    }

    fn into_rust_handle<T: 'static>(self) -> Option<Rs<T>> {
        self.as_rust_handle()
    }
}

impl JsValueHandleExt for JsRef {
    fn as_rust_handle<T: 'static>(&self) -> Option<Rs<T>> {
        self.clone().into_rust_handle()
    }

    fn into_rust_handle<T: 'static>(self) -> Option<Rs<T>> {
        self.try_into().ok()
    }
}
