use super::{
    Decoder, Encoder, Js, Layout, Map, Repr, Result, Set, Source, add, bridge::Borrowed,
    materialize,
};
use crate::{JsEnv, JsError, JsRef, buffer, js, utils, value::IntoValue};
use std::{
    any::TypeId,
    collections::{BTreeMap, BTreeSet, HashMap, HashSet},
    hash::{BuildHasher, Hash},
};

fn elements_size<'a, T: Js + 'a>(mut items: impl ExactSizeIterator<Item = &'a T>) -> Result<usize> {
    if let Some(size) = T::Repr::BYTE_SIZE {
        return items
            .len()
            .checked_mul(size)
            .ok_or_else(|| JsError::new("array too large"));
    }
    items.try_fold(0, |size, item| add(size, item.byte_size()?))
}

// Keep specialization off Js so rust-analyzer can normalize Js::Repr
// without having to select a concrete numeric implementation.
trait Sequence: Sized {
    fn size(&self) -> Result<usize>;
    fn write(self, out: &mut Encoder) -> Result<()>;
    fn read(value: &JsRef, len: usize) -> Result<Self>;
}

impl<T: Js> Sequence for Vec<T> {
    default fn size(&self) -> Result<usize> {
        add(
            4 + usize::from(cfg!(target_family = "wasm")),
            elements_size(self.iter())?,
        )
    }

    default fn write(self, out: &mut Encoder) -> Result<()> {
        if out.is_binary() {
            #[cfg(target_family = "wasm")]
            out.write(&[0])?;
            out.length(self.len())?;

            if T::Layout::COMPATIBLE {
                // SAFETY: A compatible layout excludes padding and guarantees wire field order.
                let bytes = unsafe {
                    std::slice::from_raw_parts(self.as_ptr().cast(), size_of_val(self.as_slice()))
                };
                return out.write(bytes);
            }
        }
        encode_elements(self, out)
    }

    default fn read(value: &JsRef, len: usize) -> Result<Self> {
        (0..len).map(|i| element(value, i)?.to()).collect()
    }
}

unsafe impl<T: Js> Js for Vec<T> {
    type Repr = Vec<T::Repr>;

    fn byte_size(&self) -> Result<usize> {
        self.size()
    }
    fn encode(self, out: &mut Encoder) -> Result<()> {
        self.write(out)
    }

    fn decode(input: &mut Decoder) -> Result<Self> {
        match &mut input.0 {
            Source::Bytes(bytes) => {
                let len = super::bridge::scalar::<u32>(bytes)? as usize;
                if T::Layout::COMPATIBLE
                    && let Some(size) = len.checked_mul(size_of::<T>())
                    && let Some(data) = bytes.split_off(..size)
                {
                    let mut items = Vec::<T>::with_capacity(len);
                    // SAFETY: The source may be unaligned, so copy bytes into aligned
                    // storage. A compatible layout makes every bit pattern a valid T.
                    unsafe {
                        items
                            .as_mut_ptr()
                            .cast::<u8>()
                            .copy_from_nonoverlapping(data.as_ptr(), data.len());
                        items.set_len(len);
                    }
                    return Ok(items);
                }

                (0..len).map(|_| T::decode(input)).collect()
            }
            Source::Value(value) => Self::read(value, length(value)?),
        }
    }
}

impl<T: Js, const N: usize> Sequence for [T; N] {
    fn size(&self) -> Result<usize> {
        elements_size(self.iter())
    }
    default fn write(self, out: &mut Encoder) -> Result<()> {
        encode_elements(self, out)
    }
    default fn read(value: &JsRef, _: usize) -> Result<Self> {
        std::array::try_from_fn(|i| element(value, i)?.to())
    }
}

unsafe impl<T: Js, const N: usize> Js for [T; N] {
    type Repr = [T::Repr; N];
    fn byte_size(&self) -> Result<usize> {
        self.size()
    }
    fn encode(self, out: &mut Encoder) -> Result<()> {
        self.write(out)
    }
    fn decode(input: &mut Decoder) -> Result<Self> {
        input.array(N)?;
        match &input.0 {
            Source::Bytes(_) => std::array::try_from_fn(|_| T::decode(input)),
            Source::Value(value) => Self::read(value, N),
        }
    }
}

fn encode_elements<T: Js>(items: impl IntoIterator<Item = T>, out: &mut Encoder) -> Result<()> {
    if out.is_binary() {
        for item in items {
            item.encode(out)?;
        }
        return Ok(());
    }

    out.array()?;
    for (i, item) in items.into_iter().enumerate() {
        if i >= u32::MAX as usize {
            return Err(JsError::new("array too long"));
        }
        out.put(i as u32, materialize(out.env, item)?)?;
    }
    Ok(())
}

#[cfg(not(target_family = "wasm"))]
fn read_numbers<T: Js + crate::JsBufferElement>(
    array: rustier_sys::abi::LocalValue<'_>,
    len: usize,
) -> Result<Vec<T>> {
    use super::primitives::FromLocal;

    if len > 16 {
        return utils::array::read_array(&crate::JsValue::from_local(array), 0..len as u32);
    }

    let mut items = Vec::with_capacity(len);
    for i in 0..len as u32 {
        let item = array.with_element(i, |item| {
            T::from_local(item).map_err(|error| {
                if T::KIND == buffer::JsBufferKind::F32 && item.as_f64().is_some() {
                    JsError::new("number outside f32 range")
                } else {
                    error
                }
            })
        })??;
        items.push(item);
    }
    Ok(items)
}

macro_rules! numeric_collections {
    ($($ty:ty => $kind:ident),+ $(,)?) => {$(
        impl IntoValue for Vec<$ty> {
            fn into_value(self, env: JsEnv) -> Result<JsRef> {
                utils::array::write_array(env, self)
            }
        }

        #[cfg(not(target_family = "wasm"))]
        impl super::primitives::FromLocal for Vec<$ty> {
            fn from_local(array: rustier_sys::abi::LocalValue<'_>) -> Result<Self> {
                if let Some(len) = array.array_length() {
                    return read_numbers(array, len as usize);
                }
                let owned: JsRef = array.own().into();
                owned.to()
            }
        }

        impl Sequence for Vec<$ty> {
            #[cfg(target_family = "wasm")]
            fn size(&self) -> Result<usize> { Ok(5 + size_of::<usize>()) }

            fn write(self, out: &mut Encoder) -> Result<()> {
                if out.is_binary() {
                    #[cfg(target_family = "wasm")]
                    {
                        out.write(&[buffer::JsBufferKind::$kind as u8 + 1])?;
                        return out.write_allocation(self.into());
                    }
                    #[cfg(not(target_family = "wasm"))]
                    {
                        out.length(self.len())?;
                        return encode_elements(self, out);
                    }
                }
                out.value(self.into_value(out.env)?)
            }

            fn read(value: &JsRef, len: usize) -> Result<Self> {
                #[cfg(not(target_family = "wasm"))]
                return value.with_value(|v| read_numbers(v.inner, len));
                #[cfg(target_family = "wasm")]
                return value.with_value(|v| utils::array::read_array(&v, 0..len as u32));
            }
        }

        impl<const N: usize> Sequence for [$ty; N] {
            fn write(self, out: &mut Encoder) -> Result<()> {
                if out.is_binary() {
                    if N <= 32 {
                        let bytes = self.map(<$ty>::to_le_bytes);
                        return out.write(bytes.as_flattened());
                    }
                    return encode_elements(self, out);
                }
                out.value(utils::array::write_array(out.env, self)?)
            }
            fn read(value: &JsRef, _: usize) -> Result<Self> {
                let items = <Vec<$ty> as Sequence>::read(value, N)?;
                Ok(items.try_into().unwrap_or_else(|_| unreachable!()))
            }
        }
    )+};
}

buffer::for_buffer_elements!(numeric_collections);

unsafe impl<T: Js> Js for Box<T> {
    type Repr = T::Repr;
    fn byte_size(&self) -> Result<usize> {
        (**self).byte_size()
    }
    fn encode(self, out: &mut Encoder) -> Result<()> {
        (*self).encode(out)
    }
    fn decode(input: &mut Decoder) -> Result<Self> {
        T::decode(input).map(Box::new)
    }
}

macro_rules! tuples {
    ([$($prev:ident:$old:tt,)*] $next:ident:$i:tt $(, $rest:ident:$n:tt)*) => {
        tuples!(@impl $($prev:$old,)* $next:$i);
        tuples!([$($prev:$old,)* $next:$i,] $($rest:$n),*);
    };
    ([$($prev:ident:$old:tt,)*]) => {};
    (@impl $($ty:ident:$idx:tt),+) => {
        unsafe impl<$($ty: Js),+> Js for ($($ty,)+) {
            type Repr = ($($ty::Repr,)+);
            fn byte_size(&self) -> Result<usize> {
                let mut size = 0;
                $(size = add(size, self.$idx.byte_size()?)?;)+
                Ok(size)
            }
            fn encode(self, out: &mut Encoder) -> Result<()> {
                out.array()?;
                $(out.field(stringify!($idx), self.$idx)?;)+
                Ok(())
            }
            fn decode(input: &mut Decoder) -> Result<Self> {
                input.array([$(stringify!($idx)),+].len())?;
                Ok(($(input.element::<$ty>($idx)?,)+))
            }
        }
    };
}
tuples!([] A:0, B:1, C:2, D:3, E:4, F:5, G:6, H:7, I:8, J:9, K:10, L:11);

macro_rules! collections {
    ($set:ident, $map:ident, $bounds:ident $(+ $extra:ident)? $(, $hasher:ident)?) => {
        unsafe impl<T: Js + $bounds $(+ $extra)?, $($hasher: BuildHasher + Default)?> Js for $set<T, $($hasher)?> {
            type Repr = Set<T::Repr>;

            fn byte_size(&self) -> Result<usize> {
                add(4, elements_size(self.iter())?)
            }

            fn encode(self, out: &mut Encoder) -> Result<()> {
                if out.is_binary() {
                    out.length(self.len())?;
                    return encode_elements(self, out);
                }
                encode_elements(self, out)?;
                out.wrap_set()
            }
            fn decode(input: &mut Decoder) -> Result<Self> {
                if let Source::Bytes(_) = input.0 {
                    return (0..u32::decode(input)?).map(|_| T::decode(input)).collect();
                }
                set_items(input.take()?)?.to::<Vec<T>>().map(|items| items.into_iter().collect())
            }
        }

        unsafe impl<K: Js + $bounds $(+ $extra)?, V: Js, $($hasher: BuildHasher + Default)?> Js for $map<K, V, $($hasher)?> {
            type Repr = Map<K::Repr, V::Repr>;

            fn byte_size(&self) -> Result<usize> {
                if let (Some(k), Some(v)) = (K::Repr::BYTE_SIZE, V::Repr::BYTE_SIZE) {
                    let size = add(k, v)?.checked_mul(self.len())
                        .ok_or_else(|| JsError::new("map too large"))?;
                    return add(4, size);
                }
                self.iter().try_fold(4, |size, (key, value)| {
                    add(add(size, key.byte_size()?)?, value.byte_size()?)
                })
            }

            fn encode(self, out: &mut Encoder) -> Result<()> {
                if out.is_binary() {
                    out.length(self.len())?;
                    for (key, value) in self {
                        key.encode(out)?;
                        value.encode(out)?;
                    }
                    return Ok(());
                }
                out.map(self)
            }
            fn decode(input: &mut Decoder) -> Result<Self> {
                if let Source::Bytes(_) = input.0 {
                    return (0..u32::decode(input)?)
                        .map(|_| Ok((K::decode(input)?, V::decode(input)?)))
                        .collect();
                }
                let entries = map_entries::<K>(input.take()?)?;
                entries.to::<Vec<(K, V)>>().map(|entries| entries.into_iter().collect())
            }
        }
    };
}

collections!(HashSet, HashMap, Eq + Hash, S);
collections!(BTreeSet, BTreeMap, Ord);

fn set_items(value: JsRef) -> Result<JsRef> {
    let env = value.env();
    js!(return Array.from(Set.prototype.values.call(@{value}))).at(env)
}

fn string_key<K: Js>() -> bool {
    let key = TypeId::of::<K::Repr>();
    key == TypeId::of::<String>() || key == TypeId::of::<char>()
}

fn map_entries<K: Js>(value: JsRef) -> Result<JsRef> {
    let env = value.env();
    if string_key::<K>() {
        js!(
            const obj = @{value};
            if (obj === null || typeof obj !== "object") throw new TypeError("expected a record");
            const proto = Object.getPrototypeOf(obj);
            if (proto !== null && Object.getPrototypeOf(proto) !== null) throw new TypeError("expected a record");
            return Object.entries(obj);
        ).at(env)
    } else {
        js!(return Array.from(Map.prototype.entries.call(@{value}))).at(env)
    }
}

impl Encoder<'_> {
    fn map<K: Js, V: Js>(&mut self, entries: impl IntoIterator<Item = (K, V)>) -> Result<()> {
        let record = string_key::<K>();
        if record {
            self.object()?;
        } else {
            self.value(js!(return new Map()).at(self.env)?)?;
        }
        for (key, value) in entries {
            let key = materialize(self.env, key)?;
            let value = materialize(self.env, value)?;
            if record {
                self.put(key, value)?;
            } else {
                let map = self.container()?;
                js!(Map.prototype.set.call(@{Borrowed(map)}, @{key}, @{value})).at(self.env)?;
            }
        }
        Ok(())
    }

    fn wrap_set(&mut self) -> Result<()> {
        let items = self.container()?;
        let value = js!(return new Set(@{Borrowed(items)})).at(self.env)?;
        self.value(value)
    }
}

impl Decoder<'_> {
    /// Checks that the input is an array of exactly `expected` elements.
    ///
    /// Read the elements in order with [`field`](Self::field), using
    /// `"0"`, `"1"`, and so on as keys.
    ///
    /// # Errors
    ///
    /// Returns an error if the value is not an array, reading its length
    /// fails, or the length differs from `expected`.
    pub fn array(&self, expected: usize) -> Result<()> {
        if let Source::Value(value) = &self.0 {
            let len = length(value)?;
            if len != expected {
                return Err(JsError::new(format!(
                    "expected array length {expected}, got {len}"
                )));
            }
        }
        Ok(())
    }

    fn element<T: Js>(&mut self, index: usize) -> Result<T> {
        match &self.0 {
            Source::Value(array) => element(array, index)?.to(),
            Source::Bytes(_) => T::decode(self),
        }
    }
}

fn length(value: &JsRef) -> Result<usize> {
    #[cfg(not(target_family = "wasm"))]
    if let Some(length) = rustier_sys::abi::LocalValue::with(value.as_ref(), |v| v.array_length()) {
        return Ok(length as usize);
    }

    // Proxies can pass Array.isArray without being native array handles.
    let len = js!(f64;
        const array = @{Borrowed(value)};
        if (!Array.isArray(array)) return -1;
        const n = array.length;
        return typeof n === "number" && (n >>> 0) === n ? n : -1;
    )
    .at(value.env())?;
    if len < 0.0 {
        return Err(JsError::new("expected an array"));
    }
    Ok(len as usize)
}

fn element(array: &JsRef, index: usize) -> Result<JsRef> {
    js!(return @{Borrowed(array)}[@{index as u32}]).at(array.env())
}
