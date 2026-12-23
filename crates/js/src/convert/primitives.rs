#[cfg(not(target_family = "wasm"))]
use super::Destination;
use super::{Decoder, Encoder, Js, Layout, Repr, Result, Source};
use crate::{JsError, JsValueType, value::exact_integer};
use rustier_sys::JsValue as SysValue;
#[cfg(not(target_family = "wasm"))]
use rustier_sys::abi::LocalValue;

#[cfg(not(target_family = "wasm"))]
pub(super) trait FromLocal: Sized {
    fn from_local(value: LocalValue<'_>) -> Result<Self>;
}

#[cfg(not(target_family = "wasm"))]
impl<T: Js> FromLocal for T {
    default fn from_local(value: LocalValue<'_>) -> Result<Self> {
        T::decode(&mut Decoder::value(value.own().into()))
    }
}

macro_rules! primitive {
    ($out:ident, $ctor:ident($($arg:expr),*)) => {{
        #[cfg(not(target_family = "wasm"))]
        if let Destination::Local(scope, slot) = &mut $out.destination {
            **slot = scope.$ctor($($arg),*);
            return Ok(());
        }
        $out.value(SysValue::$ctor($out.env.into(), $($arg),*).into())
    }};
}

macro_rules! numbers {
    ($kind:literal; $($ty:ty => $write:ident, $read:ident, $convert:expr);+ $(;)?) => {$(
        #[cfg(not(target_family = "wasm"))]
        impl FromLocal for $ty {
            #[inline]
            fn from_local(value: LocalValue<'_>) -> Result<Self> {
                value.$read().and_then($convert)
                    .ok_or_else(|| JsError::new(concat!("expected ", stringify!($ty))))
            }
        }

        unsafe impl Layout<Self> for $ty {
            const COMPATIBLE: bool = cfg!(target_endian = "little");
        }

        unsafe impl Js for $ty {
            type Repr = Self;
            type Layout = Self;

            #[inline(always)]
            fn encode(self, out: &mut Encoder) -> Result<()> {
                if out.is_binary() {
                    return out.write(&self.to_le_bytes());
                }
                primitive!(out, $write(self as _))
            }

            #[inline(always)]
            fn decode(input: &mut Decoder) -> Result<Self> {
                match &mut input.0 {
                    Source::Value(value) => value.$read().and_then($convert)
                        .ok_or_else(|| JsError::new(concat!("expected ", stringify!($ty)))),
                    Source::Bytes(bytes) => {
                        let (raw, rest) = bytes.split_first_chunk::<{size_of::<Self>()}>()
                            .ok_or_else(|| JsError::new(concat!("truncated ", $kind)))?;
                        *bytes = rest;
                        Ok(Self::from_le_bytes(*raw))
                    }
                }
            }
        }
    )+};
}

numbers! {
    "number";
    i8 => number, as_f64, exact_integer!(i8);
    i16 => number, as_f64, exact_integer!(i16);
    i32 => number, as_f64, exact_integer!(i32);
    u8 => number, as_f64, exact_integer!(u8);
    u16 => number, as_f64, exact_integer!(u16);
    u32 => number, as_f64, exact_integer!(u32);
    f32 => number, as_f64, |n| (!n.is_finite() || (n as f32).is_finite()).then_some(n as f32);
    f64 => number, as_f64, Some;
}
numbers! {
    "bigint";
    i64 => i64, as_i64, Some;
    u64 => u64, as_u64, Some;
    i128 => i128, as_i128, Some;
    u128 => u128, as_u128, Some;
    isize => i64, as_i64, |n| n.try_into().ok();
    usize => u64, as_u64, |n| n.try_into().ok();
}

#[cfg(not(target_family = "wasm"))]
impl FromLocal for bool {
    fn from_local(value: LocalValue<'_>) -> Result<Self> {
        value.as_bool().ok_or_else(|| JsError::new("expected bool"))
    }
}

#[cfg(not(target_family = "wasm"))]
impl FromLocal for String {
    fn from_local(value: LocalValue<'_>) -> Result<Self> {
        value
            .string()
            .ok_or_else(|| JsError::new("expected String"))
    }
}

unsafe impl Js for () {
    type Repr = Self;
    #[inline]
    fn encode(self, out: &mut Encoder) -> Result<()> {
        if out.is_binary() {
            Ok(())
        } else {
            primitive!(out, undefined())
        }
    }
    #[inline]
    fn decode(input: &mut Decoder) -> Result<()> {
        if let Source::Value(value) = &input.0
            && !matches!(value.type_of(), JsValueType::Undefined | JsValueType::Null)
        {
            return Err(JsError::new("expected null or undefined"));
        }
        Ok(())
    }
}

unsafe impl Js for bool {
    type Repr = Self;
    #[inline]
    fn encode(self, out: &mut Encoder) -> Result<()> {
        if out.is_binary() {
            out.write(&[u8::from(self)])
        } else {
            primitive!(out, boolean(self))
        }
    }
    #[inline]
    fn decode(input: &mut Decoder) -> Result<Self> {
        match &input.0 {
            Source::Bytes(_) => Ok(u8::decode(input)? != 0),
            Source::Value(value) => value.as_bool().ok_or_else(|| JsError::new("expected bool")),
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
        match &mut input.0 {
            Source::Value(value) => value
                .to_string()
                .ok_or_else(|| JsError::new("expected String")),
            Source::Bytes(bytes) => {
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
        match input.0 {
            Source::Bytes(_) => {
                char::from_u32(u32::decode(input)?).ok_or_else(|| JsError::new("expected char"))
            }
            Source::Value(_) => String::decode(input)?
                .parse()
                .map_err(|_| JsError::new("expected char")),
        }
    }
}
