use super::{
    FromJs, Result, ToJs,
    collections::{check_length, length},
};
use crate::{
    JsEnv, JsValue,
    sys::convert::{read_numbers, write_numbers},
};

macro_rules! numeric_collections {
    ($($ty:ty => $kind:ident),+ $(,)?) => {$(
        impl ToJs for Vec<$ty> {
            fn to_js(self, env: JsEnv) -> Result<JsValue> {
                write_numbers(self, env)
            }
        }

        impl<const N: usize> ToJs for [$ty; N] {
            fn to_js(self, env: JsEnv) -> Result<JsValue> {
                write_numbers(self, env)
            }
        }

        impl FromJs for Vec<$ty> {
            fn from_js(value: JsValue) -> Result<Self> {
                read_numbers(&value, length(&value)?)
            }
        }

        impl<const N: usize> FromJs for [$ty; N] {
            fn from_js(value: JsValue) -> Result<Self> {
                check_length(&value, N)?;
                let items = read_numbers::<$ty>(&value, N)?;
                Ok(items.try_into().unwrap_or_else(|_| unreachable!()))
            }
        }
    )+};
}

crate::buffer::for_buffer_elements!(numeric_collections);
