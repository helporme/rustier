use std::{
    any::{Any, TypeId, type_name},
    fmt,
    marker::PhantomData,
    ops::{Deref, DerefMut},
    rc::Rc,
    sync::{RwLock, RwLockReadGuard, RwLockWriteGuard},
};

type Value = Option<Box<dyn Any>>;

struct Allocation {
    type_id: TypeId,
    type_name: &'static str,
    value: RwLock<Value>,
}

/// A reference-counted handle that retains the original type of its value.
///
/// Clones share both the value and its borrow state.
#[derive(Clone)]
pub struct RustHandle(Rc<Allocation>);

/// An error encountered while accessing a value through a Rust handle.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum HandleError {
    /// The value has already been taken.
    Moved,
    /// The requested type differs from the original type.
    TypeMismatch {
        /// The type requested by the caller.
        expected: &'static str,
        /// The type used to create the handle.
        actual: &'static str,
    },
    /// The required borrow could not be acquired.
    BorrowConflict,
}

impl fmt::Display for HandleError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Moved => f.write_str("Passed Rust value was moved elsewhere"),
            Self::TypeMismatch { expected, actual } => write!(
                f,
                "Rust handle has an incompatible type: expected `{expected}`, but the handle contains `{actual}`"
            ),
            Self::BorrowConflict => f.write_str("Rust value is already borrowed incompatibly"),
        }
    }
}

impl std::error::Error for HandleError {}

impl RustHandle {
    /// Creates a new handle that owns `value`.
    pub fn new<T: Any>(value: T) -> Self {
        Self(Rc::new(Allocation {
            type_id: TypeId::of::<T>(),
            type_name: type_name::<T>(),
            value: RwLock::new(Some(Box::new(value))),
        }))
    }

    pub(super) fn is<T: Any>(&self) -> bool {
        self.0.type_id == TypeId::of::<T>()
    }

    /// Returns the address of the allocation without changing the reference
    /// count. The caller must keep an owner alive while using the address.
    pub fn as_raw(&self) -> usize {
        Rc::as_ptr(&self.0) as usize
    }

    /// Consumes this handle, transferring one strong reference to the caller.
    ///
    /// Release the reference with [`drop_raw`](Self::drop_raw).
    pub fn into_raw(self) -> usize {
        Rc::into_raw(self.0) as usize
    }

    /// Creates a new strong reference without consuming the original one.
    ///
    /// # Safety
    ///
    /// `raw` must be the unmodified address obtained from [`Self::as_raw`]
    /// or [`Self::into_raw`] on this thread. At least one strong reference
    /// must remain live for the duration of the call.
    pub unsafe fn clone_from_raw(raw: usize) -> Self {
        let ptr = raw as *const Allocation;

        unsafe {
            Rc::increment_strong_count(ptr);
            Self(Rc::from_raw(ptr))
        }
    }

    /// Releases one strong reference, dropping the allocation if it was
    /// the last one.
    ///
    /// # Safety
    ///
    /// `raw` must come from [`Self::into_raw`] on this thread. Each such
    /// transfer may be released only once. An address borrowed with
    /// [`Self::as_raw`] does not transfer a reference.
    pub unsafe fn drop_raw(raw: usize) {
        unsafe {
            Rc::decrement_strong_count(raw as *const Allocation);
        }
    }

    /// Removes the value, returning an error if it is absent, has a
    /// different type or cannot be borrowed exclusively.
    pub fn take<T: Any>(&self) -> Result<T, HandleError> {
        let mut guard = self
            .0
            .value
            .try_write()
            .map_err(|_| HandleError::BorrowConflict)?;
        let value = guard.as_ref().ok_or(HandleError::Moved)?;

        if !value.is::<T>() {
            return Err(HandleError::TypeMismatch {
                expected: type_name::<T>(),
                actual: self.0.type_name,
            });
        }

        let Some(value) = guard.take() else {
            unreachable!()
        };
        let Ok(value) = value.downcast::<T>() else {
            unreachable!()
        };

        Ok(*value)
    }

    /// Borrows the value, returning an error if it is absent, has a
    /// different type or cannot be borrowed immutably.
    pub fn borrow<T: Any>(&self) -> Result<HandleRef<'_, T>, HandleError> {
        let guard = self
            .0
            .value
            .try_read()
            .map_err(|_| HandleError::BorrowConflict)?;
        let value = guard.as_ref().ok_or(HandleError::Moved)?;

        if !value.is::<T>() {
            return Err(HandleError::TypeMismatch {
                expected: type_name::<T>(),
                actual: self.0.type_name,
            });
        }

        Ok(HandleRef {
            guard,
            marker: PhantomData,
        })
    }

    /// Borrows the value mutably, returning an error if it is absent, has
    /// a different type or cannot be borrowed exclusively.
    pub fn borrow_mut<T: Any>(&self) -> Result<HandleMut<'_, T>, HandleError> {
        let guard = self
            .0
            .value
            .try_write()
            .map_err(|_| HandleError::BorrowConflict)?;
        let value = guard.as_ref().ok_or(HandleError::Moved)?;

        if !value.is::<T>() {
            return Err(HandleError::TypeMismatch {
                expected: type_name::<T>(),
                actual: self.0.type_name,
            });
        }

        Ok(HandleMut {
            guard,
            marker: PhantomData,
        })
    }
}

/// A guard for a shared borrow of a Rust value.
///
/// Returned by [`RsValueHandle::borrow`](crate::RsValueHandle::borrow).
/// The value cannot be taken or mutably borrowed until all shared
/// guards have been dropped.
pub struct HandleRef<'a, T> {
    guard: RwLockReadGuard<'a, Value>,
    marker: PhantomData<T>,
}

impl<T: Any> Deref for HandleRef<'_, T> {
    type Target = T;

    fn deref(&self) -> &T {
        let Some(value) = self.guard.as_ref().and_then(|value| value.downcast_ref()) else {
            unreachable!()
        };

        value
    }
}

/// A guard for an exclusive borrow of a Rust value.
///
/// Returned by [`RsValueHandle::borrow_mut`](crate::RsValueHandle::borrow_mut).
/// Dropping the guard ends the borrow.
pub struct HandleMut<'a, T> {
    guard: RwLockWriteGuard<'a, Value>,
    marker: PhantomData<T>,
}

impl<T: Any> Deref for HandleMut<'_, T> {
    type Target = T;

    fn deref(&self) -> &T {
        let Some(value) = self.guard.as_ref().and_then(|value| value.downcast_ref()) else {
            unreachable!()
        };

        value
    }
}

impl<T: Any> DerefMut for HandleMut<'_, T> {
    fn deref_mut(&mut self) -> &mut T {
        let Some(value) = self.guard.as_mut().and_then(|value| value.downcast_mut()) else {
            unreachable!()
        };

        value
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::cell::Cell;

    #[test]
    fn moves_owned_values_once() {
        let handle = RustHandle::new(vec![1_u32, 2]);
        let alias = handle.clone();

        assert_eq!(
            handle.take::<String>(),
            Err(HandleError::TypeMismatch {
                expected: type_name::<String>(),
                actual: type_name::<Vec<u32>>(),
            })
        );
        assert_eq!(handle.take::<Vec<u32>>(), Ok(vec![1, 2]));
        assert_eq!(alias.take::<Vec<u32>>(), Err(HandleError::Moved));
        assert!(matches!(
            alias.borrow::<Vec<u32>>(),
            Err(HandleError::Moved)
        ));
        assert!(matches!(
            alias.borrow_mut::<Vec<u32>>(),
            Err(HandleError::Moved)
        ));
    }

    #[test]
    fn enforces_borrows_without_blocking() {
        let handle = RustHandle::new(42_u32);
        let first = handle.borrow::<u32>().unwrap();
        let second = handle.borrow::<u32>().unwrap();

        assert_eq!(*first, 42);
        assert_eq!(*second, 42);
        assert_eq!(handle.take::<u32>(), Err(HandleError::BorrowConflict));
        assert!(matches!(
            handle.borrow_mut::<u32>(),
            Err(HandleError::BorrowConflict)
        ));
        drop((first, second));

        let mut mutable = handle.borrow_mut::<u32>().unwrap();
        *mutable = 43;
        assert!(matches!(
            handle.borrow::<u32>(),
            Err(HandleError::BorrowConflict)
        ));
        drop(mutable);
        assert_eq!(handle.take::<u32>(), Ok(43));
    }

    #[test]
    fn releases_raw_ownership_after_the_last_reference() {
        struct Tracked(Rc<Cell<u32>>);

        impl Drop for Tracked {
            fn drop(&mut self) {
                self.0.set(self.0.get() + 1);
            }
        }

        let drops = Rc::new(Cell::new(0));
        let raw = RustHandle::new(Tracked(drops.clone())).into_raw();
        let borrowed = unsafe { RustHandle::clone_from_raw(raw) };

        unsafe { RustHandle::drop_raw(raw) };
        assert_eq!(drops.get(), 0);
        drop(borrowed);
        assert_eq!(drops.get(), 1);

        let raw = RustHandle::new(Tracked(drops.clone())).into_raw();
        let moved = unsafe { RustHandle::clone_from_raw(raw) };
        drop(moved.take::<Tracked>().unwrap());
        assert_eq!(drops.get(), 2);
        drop(moved);
        unsafe { RustHandle::drop_raw(raw) };
        assert_eq!(drops.get(), 2);
    }
}
