use std::ptr::NonNull;

#[cfg(not(target_family = "wasm"))]
mod node;
#[cfg(not(target_family = "wasm"))]
pub use napi_sys;
#[cfg(target_family = "wasm")]
pub mod wasm;

#[cfg(not(target_family = "wasm"))]
pub use node::{JsBufferHandle, JsEnvHandle, JsValueHandle, NodeFunction};
#[cfg(target_family = "wasm")]
pub use wasm::{JsBufferHandle, JsEnvHandle, JsValueHandle};

#[derive(Debug)]
pub enum TransportError {
    Static(&'static str),
    Dynamic(String),
}

impl AsRef<str> for TransportError {
    fn as_ref(&self) -> &str {
        match self {
            Self::Static(message) => message,
            Self::Dynamic(message) => message,
        }
    }
}

#[derive(Debug)]
pub enum JsHandleError {
    Message(&'static str),
    Exception(JsValueHandle),
}

impl From<JsValueHandle> for JsHandleError {
    fn from(value: JsValueHandle) -> Self {
        Self::Exception(value)
    }
}

#[derive(Debug, Clone, Copy, Eq, PartialEq, Hash)]
#[repr(u32)]
pub enum JsValueType {
    String = 0,
    Number = 1,
    Bigint = 2,
    Boolean = 3,
    Symbol = 4,
    Undefined = 5,
    Null = 6,
    Object = 7,
    Function = 8,
}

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

    fn byte_len(self, len: usize) -> Result<usize, JsHandleError> {
        len.checked_mul(self.item_size())
            .filter(|&bytes| bytes <= isize::MAX as usize)
            .ok_or(JsHandleError::Message("buffer too long"))
    }
}

#[derive(Clone, Copy, Debug)]
struct BufferData {
    data: NonNull<u8>,
    byte_len: usize,
    kind: JsBufferKind,
}

impl BufferData {
    fn new(data: *mut u8, byte_len: usize, kind: JsBufferKind) -> Option<Self> {
        if byte_len > isize::MAX as usize {
            return None;
        }
        let data = if byte_len == 0 {
            NonNull::<u64>::dangling().cast()
        } else if data.addr() % kind.item_size() == 0 {
            NonNull::new(data)?
        } else {
            return None;
        };

        Some(Self {
            data,
            byte_len,
            kind,
        })
    }
}

impl JsValueHandle {
    pub fn as_u128(&self) -> Option<u128> {
        let (negative, magnitude) = self.bigint_parts()?;
        (!negative).then_some(magnitude)
    }

    pub fn as_i128(&self) -> Option<i128> {
        let (negative, magnitude) = self.bigint_parts()?;
        if negative && magnitude == i128::MIN.unsigned_abs() {
            return Some(i128::MIN);
        }
        let value = i128::try_from(magnitude).ok()?;
        Some(if negative { -value } else { value })
    }
}
