use super::{
    FromJs, Result, ToJs,
    collections::{check_length, length},
};
use rustier_js::{JsEnv, JsValue, buffer};

macro_rules! numeric_collections {
    ($($ty:ty => $kind:ident),+ $(,)?) => {$(
        impl ToJs for Vec<$ty> {
            fn to_js(self, env: JsEnv) -> Result<JsValue> {
                buffer::write_array(env, self)
            }
        }

        impl<const N: usize> ToJs for [$ty; N] {
            fn to_js(self, env: JsEnv) -> Result<JsValue> {
                buffer::write_array(env, self)
            }
        }

        impl FromJs for Vec<$ty> {
            fn from_js(value: JsValue) -> Result<Self> {
                buffer::read_array(&value, 0..length(&value)? as u32)
            }
        }

        impl<const N: usize> FromJs for [$ty; N] {
            fn from_js(value: JsValue) -> Result<Self> {
                check_length(&value, N)?;
                let items = buffer::read_array::<$ty>(&value, 0..N as u32)?;
                Ok(items.try_into().unwrap_or_else(|_| unreachable!()))
            }
        }
    )+};
}

buffer::for_buffer_elements!(numeric_collections);
