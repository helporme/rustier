use super::{Decoder, Encoder, Js, Map, Repr, Result, Set, add, materialize};
use crate::{JsError, JsValue, buffer, js};
use std::{
    any::TypeId,
    collections::{BTreeMap, BTreeSet, HashMap, HashSet},
    hash::{BuildHasher, Hash},
};

fn elements_size<T: Js>(items: &[T]) -> Result<usize> {
    if let Some(size) = T::Repr::BYTE_SIZE {
        return items
            .len()
            .checked_mul(size)
            .ok_or_else(|| JsError::new("array too large"));
    }
    items
        .iter()
        .try_fold(0, |size, item| add(size, item.byte_size()?))
}

// Keep specialization off Js so rust-analyzer can normalize Js::Repr
// without having to select a concrete numeric implementation.
trait Sequence: Sized {
    fn size(&self) -> Result<usize>;
    fn write(self, out: &mut Encoder) -> Result<()>;
    fn read(value: &JsValue, len: usize) -> Result<Self>;
}

impl<T: Js> Sequence for Vec<T> {
    default fn size(&self) -> Result<usize> {
        add(
            4 + usize::from(cfg!(target_family = "wasm")),
            elements_size(self)?,
        )
    }

    default fn write(self, out: &mut Encoder) -> Result<()> {
        if out.is_binary() {
            #[cfg(target_family = "wasm")]
            out.write(&[0])?;
            out.length(self.len())?;
        }
        encode_elements(self, out)
    }

    default fn read(value: &JsValue, len: usize) -> Result<Self> {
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
        match input {
            Decoder::Bytes(_) => {
                let len = u32::decode(input)?;
                (0..len).map(|_| T::decode(input)).collect()
            }
            Decoder::Value(value) => Self::read(value, length(value)?),
        }
    }
}

impl<T: Js, const N: usize> Sequence for [T; N] {
    fn size(&self) -> Result<usize> {
        elements_size(self)
    }
    default fn write(self, out: &mut Encoder) -> Result<()> {
        encode_elements(self, out)
    }
    default fn read(value: &JsValue, _: usize) -> Result<Self> {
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
        match input {
            Decoder::Bytes(_) => std::array::try_from_fn(|_| T::decode(input)),
            Decoder::Value(value) => Self::read(value, N),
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

macro_rules! numeric_collections {
    ($($ty:ty => $kind:ident),+ $(,)?) => {$(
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
                out.value(buffer::write_array(out.env, self)?)
            }

            fn read(value: &JsValue, len: usize) -> Result<Self> {
                buffer::read_array(value, 0..len as u32)
            }
        }

        impl<const N: usize> Sequence for [$ty; N] {
            fn write(self, out: &mut Encoder) -> Result<()> {
                if out.is_binary() {
                    return encode_elements(self, out);
                }
                out.value(buffer::write_array(out.env, self)?)
            }
            fn read(value: &JsValue, _: usize) -> Result<Self> {
                let items = buffer::read_array::<$ty>(value, 0..N as u32)?;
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

            fn encode(self, out: &mut Encoder) -> Result<()> {
                encode_elements(self, out)?;
                out.wrap_set()
            }
            fn decode(input: &mut Decoder) -> Result<Self> {
                set_items(input.take()?)?.to::<Vec<T>>().map(|items| items.into_iter().collect())
            }
        }

        unsafe impl<K: Js + $bounds $(+ $extra)?, V: Js, $($hasher: BuildHasher + Default)?> Js for $map<K, V, $($hasher)?> {
            type Repr = Map<K::Repr, V::Repr>;

            fn encode(self, out: &mut Encoder) -> Result<()> {
                let mut entries = out.map::<K>()?;
                for (key, value) in self {
                    entries.insert(materialize(out.env, key)?, materialize(out.env, value)?)?;
                }
                out.value(entries.value)
            }
            fn decode(input: &mut Decoder) -> Result<Self> {
                let entries = map_entries::<K>(input.take()?)?;
                entries.to::<Vec<(K, V)>>().map(|entries| entries.into_iter().collect())
            }
        }
    };
}

collections!(HashSet, HashMap, Eq + Hash, S);
collections!(BTreeSet, BTreeMap, Ord);

fn set_items(value: JsValue) -> Result<JsValue> {
    let env = value.env();
    js!(return Array.from(Set.prototype.values.call(@{value}))).at(env)
}

fn string_key<K: Js>() -> bool {
    let key = TypeId::of::<K::Repr>();
    key == TypeId::of::<String>() || key == TypeId::of::<char>()
}

fn map_entries<K: Js>(value: JsValue) -> Result<JsValue> {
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

struct Entries {
    value: JsValue,
    record: bool,
}

impl Entries {
    fn insert(&mut self, key: JsValue, value: JsValue) -> Result<()> {
        if self.record {
            js!(Object.defineProperty(@{self.value.clone()}, @{key}, {
                __proto__: null, value: @{value}, writable: true, enumerable: true, configurable: true
            })).at(self.value.env())
        } else {
            js!(Map.prototype.set.call(@{self.value.clone()}, @{key}, @{value}))
                .at(self.value.env())
        }
    }
}

impl Encoder<'_> {
    fn wrap_set(&mut self) -> Result<()> {
        let items = self.container()?;
        let value = js!(return new Set(@{items.clone()})).at(self.env)?;
        self.value(value)
    }

    fn map<K: Js>(&self) -> Result<Entries> {
        let record = string_key::<K>();
        let value = if record {
            js!({}).at(self.env)?
        } else {
            js!(return new Map()).at(self.env)?
        };
        Ok(Entries { value, record })
    }
}

impl Decoder<'_> {
    #[doc(hidden)]
    pub fn array(&self, expected: usize) -> Result<()> {
        if let Self::Value(value) = self {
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
        match self {
            Self::Value(array) => element(array, index)?.to(),
            Self::Bytes(_) => T::decode(self),
        }
    }
}

fn length(value: &JsValue) -> Result<usize> {
    let len =
        js!(const array = @{value.clone()}; return Array.isArray(array) ? array.length : null)
            .at(value.env())?;
    len.as_u32()
        .map(|n| n as usize)
        .ok_or_else(|| JsError::new("expected an array"))
}

fn element(array: &JsValue, index: usize) -> Result<JsValue> {
    js!(return @{array.clone()}[@{index as u32}]).at(array.env())
}
