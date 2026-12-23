mod sealed {
    pub trait BufferElement {}
}

/// A type that can be stored in a JavaScript typed array.
///
/// This trait is implemented for the signed and unsigned 8-, 16-, 32-
/// and 64-bit integers, `f32` and `f64`. It cannot be implemented for
/// other types. See [`JsBufferKind`] for the corresponding typed arrays.
pub trait JsBufferElement: sealed::BufferElement + Copy + Default + 'static {
    /// The element kind corresponding to this Rust type.
    const KIND: JsBufferKind;
}

macro_rules! buffer_elements {
    ($($ty:ty => $kind:ident),+ $(,)?) => {$(
        impl sealed::BufferElement for $ty {}
        impl JsBufferElement for $ty {
            const KIND: JsBufferKind = JsBufferKind::$kind;
        }
    )+};
}

/// Invokes a macro once with all pairs of element types and buffer kinds.
///
/// The argument must be a macro name. It receives a comma-separated list
/// of `type => Variant` pairs, including a trailing comma.
/// Import this macro with `use rustier::buffer::for_buffer_elements;`.
///
/// # Examples
///
/// ```
/// # use rustier_sys as rustier;
/// # use rustier_sys::for_buffer_elements;
/// use rustier::JsBufferKind;
///
/// macro_rules! check_sizes {
///     ($($ty:ty => $kind:ident,)+) => {
///         $(assert_eq!(size_of::<$ty>(), JsBufferKind::$kind.item_size());)+
///     };
/// }
///
/// for_buffer_elements!(check_sizes);
/// ```
#[macro_export]
macro_rules! for_buffer_elements {
    ($apply:ident) => {
        $apply!(
            i8 => I8, u8 => U8, i16 => I16, u16 => U16, i32 => I32, u32 => U32,
            i64 => I64, u64 => U64, f32 => F32, f64 => F64,
        );
    };
}
for_buffer_elements!(buffer_elements);

/// The element type of a Rustier buffer and its JavaScript typed array.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
#[repr(u32)]
pub enum JsBufferKind {
    /// `i8` elements in an `Int8Array`.
    I8,
    /// `u8` elements in a `Uint8Array`.
    U8,
    /// `i16` elements in an `Int16Array`.
    I16,
    /// `u16` elements in a `Uint16Array`.
    U16,
    /// `i32` elements in an `Int32Array`.
    I32,
    /// `u32` elements in a `Uint32Array`.
    U32,
    /// `i64` elements in a `BigInt64Array`.
    I64,
    /// `u64` elements in a `BigUint64Array`.
    U64,
    /// `f32` elements in a `Float32Array`.
    F32,
    /// `f64` elements in a `Float64Array`.
    F64,
}

impl JsBufferKind {
    /// Returns the kind with the given discriminant, or `None` if there
    /// is no such kind.
    ///
    /// # Examples
    ///
    /// ```
    /// # use rustier_sys as rustier;
    /// use rustier::JsBufferKind;
    ///
    /// let kind = JsBufferKind::U16;
    /// assert_eq!(JsBufferKind::from_raw(kind as u32), Some(kind));
    /// assert_eq!(JsBufferKind::from_raw(u32::MAX), None);
    /// ```
    pub fn from_raw(kind: u32) -> Option<Self> {
        [
            Self::I8,
            Self::U8,
            Self::I16,
            Self::U16,
            Self::I32,
            Self::U32,
            Self::I64,
            Self::U64,
            Self::F32,
            Self::F64,
        ]
        .get(kind as usize)
        .copied()
    }

    /// Returns the size of one element in bytes.
    ///
    /// # Examples
    ///
    /// ```
    /// # use rustier_sys as rustier;
    /// use rustier::JsBufferKind;
    ///
    /// assert_eq!(JsBufferKind::U8.item_size(), 1);
    /// assert_eq!(JsBufferKind::F64.item_size(), 8);
    /// ```
    pub fn item_size(self) -> usize {
        match self {
            Self::I8 | Self::U8 => 1,
            Self::I16 | Self::U16 => 2,
            Self::I32 | Self::U32 | Self::F32 => 4,
            Self::I64 | Self::U64 | Self::F64 => 8,
        }
    }
}
