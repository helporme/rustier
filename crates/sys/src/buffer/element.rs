mod sealed {
    pub trait BufferElement {}
}

/// A Rust number that can be stored in a Rustier buffer.
pub trait JsBufferElement: sealed::BufferElement + Copy + Default {
    #[doc(hidden)]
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

/// Invokes a macro with the supported primitive types and their buffer kinds.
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

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
#[repr(u32)]
pub enum JsBufferKind {
    I8,
    U8,
    I16,
    U16,
    I32,
    U32,
    I64,
    U64,
    F32,
    F64,
}

impl JsBufferKind {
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

    pub fn item_size(self) -> usize {
        match self {
            Self::I8 | Self::U8 => 1,
            Self::I16 | Self::U16 => 2,
            Self::I32 | Self::U32 | Self::F32 => 4,
            Self::I64 | Self::U64 | Self::F64 => 8,
        }
    }
}
