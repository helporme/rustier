#[cfg(not(target_family = "wasm"))]
use super::Destination;
use super::{Decoder, Encoder, Js, Repr, Result};
use crate::{JsError, JsValue, JsValueType};
use rustier_sys::JsValue as SysValue;

impl Encoder<'_> {
    #[inline]
    fn number(&mut self, value: f64) -> Result<()> {
        #[cfg(not(target_family = "wasm"))]
        if let Destination::Local(scope, slot) = &mut self.destination {
            **slot = scope.number(value);
            return Ok(());
        }
        self.value(SysValue::number(self.env.into(), value).into())
    }

    fn boolean(&mut self, value: bool) -> Result<()> {
        #[cfg(not(target_family = "wasm"))]
        if let Destination::Local(scope, slot) = &mut self.destination {
            **slot = scope.boolean(value);
            return Ok(());
        }
        self.value(SysValue::boolean(self.env.into(), value).into())
    }

    fn undefined(&mut self) -> Result<()> {
        #[cfg(not(target_family = "wasm"))]
        if let Destination::Local(scope, slot) = &mut self.destination {
            **slot = scope.undefined();
            return Ok(());
        }
        self.value(SysValue::undefined(self.env.into()).into())
    }
}

macro_rules! numbers {
    ($($ty:ty => $read:expr),+ $(,)?) => {$(
        unsafe impl Js for $ty {
            type Repr = Self;

            #[inline]
            fn encode(self, out: &mut Encoder) -> Result<()> {
                if out.is_binary() {
                    out.write(&self.to_le_bytes())
                } else {
                    out.number(self.into())
                }
            }

            #[inline]
            fn decode(input: &mut Decoder) -> Result<Self> {
                match input {
                    Decoder::Value(value) => ($read)(value)
                        .ok_or_else(|| JsError::new(concat!("expected ", stringify!($ty)))),
                    Decoder::Bytes(bytes) => {
                        let (raw, rest) = bytes.split_first_chunk::<{size_of::<Self>()}>()
                            .ok_or_else(|| JsError::new("truncated number"))?;
                        *bytes = rest;
                        Ok(Self::from_le_bytes(*raw))
                    }
                }
            }
        }
    )+};
}

numbers! {
    u8 => |v: &JsValue| v.as_u16()?.try_into().ok(),
    u16 => JsValue::as_u16, u32 => JsValue::as_u32,
    i8 => |v: &JsValue| v.as_i16()?.try_into().ok(),
    i16 => JsValue::as_i16, i32 => JsValue::as_i32,
    f32 => |v: &JsValue| {
        let n = v.as_f64()?;
        (!n.is_finite() || (n as f32).is_finite()).then_some(n as f32)
    },
    f64 => JsValue::as_f64,
}

macro_rules! bigints {
    ($($ty:ty => $write:ident, $read:ident);+ $(;)?) => {$(
        unsafe impl Js for $ty {
            type Repr = Self;
            fn encode(self, out: &mut Encoder) -> Result<()> {
                if out.is_binary() {
                    return out.write(&self.to_le_bytes());
                }
                out.value(SysValue::$write(out.env.into(), self as _).into())
            }
            fn decode(input: &mut Decoder) -> Result<Self> {
                if let Decoder::Bytes(bytes) = input {
                    let raw = bytes.split_off(..size_of::<Self>())
                        .ok_or_else(|| JsError::new("truncated bigint"))?;
                    return Ok(Self::from_le_bytes(raw.try_into().unwrap()));
                }
                input.take()?.$read().and_then(|n| n.try_into().ok())
                    .ok_or_else(|| JsError::new(concat!("expected ", stringify!($ty))))
            }
        }
    )+};
}

bigints! {
    i64 => i64, as_i64; u64 => u64, as_u64;
    i128 => i128, as_i128; u128 => u128, as_u128;
    isize => i64, as_i64; usize => u64, as_usize;
}

unsafe impl Js for () {
    type Repr = Self;
    fn encode(self, out: &mut Encoder) -> Result<()> {
        if out.is_binary() {
            Ok(())
        } else {
            out.undefined()
        }
    }
    fn decode(input: &mut Decoder) -> Result<()> {
        if let Decoder::Value(value) = input
            && !matches!(value.type_of(), JsValueType::Undefined | JsValueType::Null)
        {
            return Err(JsError::new("expected null or undefined"));
        }
        Ok(())
    }
}

unsafe impl Js for bool {
    type Repr = Self;
    fn encode(self, out: &mut Encoder) -> Result<()> {
        if out.is_binary() {
            out.write(&[u8::from(self)])
        } else {
            out.boolean(self)
        }
    }
    fn decode(input: &mut Decoder) -> Result<Self> {
        match input {
            Decoder::Bytes(_) => Ok(u8::decode(input)? != 0),
            Decoder::Value(value) => value.as_bool().ok_or_else(|| JsError::new("expected bool")),
        }
    }
}

unsafe impl Js for String {
    type Repr = Self;
    #[inline]
    fn byte_size(&self) -> Result<usize> {
        Self::BYTE_SIZE.map_or_else(|| super::add(4, self.len()), Ok)
    }
    #[inline]
    fn encode(self, out: &mut Encoder) -> Result<()> {
        #[cfg(target_family = "wasm")]
        if out.is_binary() {
            return out.write_allocation(self.into_bytes().into());
        }
        out.string(&self)
    }
    fn decode(input: &mut Decoder) -> Result<Self> {
        match input {
            Decoder::Value(value) => value
                .to_string()
                .ok_or_else(|| JsError::new("expected String")),
            Decoder::Bytes(bytes) => {
                let len = super::bridge::scalar::<u32>(bytes)? as usize;
                let raw = bytes
                    .split_off(..len)
                    .ok_or_else(|| JsError::new("truncated string"))?;
                String::from_utf8(raw.to_vec()).map_err(|_| JsError::new("invalid UTF-8 string"))
            }
        }
    }
}

unsafe impl Js for char {
    type Repr = Self;
    fn encode(self, out: &mut Encoder) -> Result<()> {
        if out.is_binary() {
            (self as u32).encode(out)
        } else {
            out.string(self.encode_utf8(&mut [0; 4]))
        }
    }
    fn decode(input: &mut Decoder) -> Result<Self> {
        match input {
            Decoder::Bytes(_) => {
                char::from_u32(u32::decode(input)?).ok_or_else(|| JsError::new("expected char"))
            }
            Decoder::Value(_) => String::decode(input)?
                .parse()
                .map_err(|_| JsError::new("expected char")),
        }
    }
}
