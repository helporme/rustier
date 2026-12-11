use super::{FromJs, Result, ToJs};
use crate::{JsCallError, JsEnv, JsTypedArray, JsTypedArrayElement, JsValue, js};
use std::{
    collections::{BTreeMap, BTreeSet, HashMap, HashSet},
    hash::{BuildHasher, Hash},
};

impl<T: ToJs> ToJs for Vec<T> {
    default fn to_js(self, env: JsEnv) -> Result<JsValue> {
        write_array(self, env)
    }
}

impl<T: FromJs> FromJs for Vec<T> {
    default fn from_js(value: JsValue) -> Result<Self> {
        (0..length(&value)?)
            .map(|i| T::from_js(element(&value, i)?))
            .collect()
    }
}

macro_rules! numeric_vec_conversions {
    ($($ty:ty),+ $(,)?) => {$(
        impl ToJs for Vec<$ty> {
            fn to_js(self, env: JsEnv) -> Result<JsValue> {
                write_numeric_vec(&self, env)
            }
        }

        impl FromJs for Vec<$ty> {
            fn from_js(value: JsValue) -> Result<Self> {
                read_numeric_vec(value)
            }
        }
    )+};
}

numeric_vec_conversions!(i8, u8, i16, u16, i32, u32, i64, u64, f32, f64);

impl<T: ToJs, const N: usize> ToJs for [T; N] {
    fn to_js(self, env: JsEnv) -> Result<JsValue> {
        write_array(self, env)
    }
}

impl<T: FromJs, const N: usize> FromJs for [T; N] {
    fn from_js(value: JsValue) -> Result<Self> {
        check_length(&value, N)?;
        let items: Vec<_> = (0..N)
            .map(|i| T::from_js(element(&value, i)?))
            .collect::<Result<_>>()?;
        Ok(items.try_into().unwrap_or_else(|_| unreachable!()))
    }
}

macro_rules! tuples {
    (@grow [$($seen:ident:$old:tt),*] $ty:ident:$idx:tt $(,$rest:ident:$next:tt)*) => {
        tuples!(@impl $($seen:$old,)* $ty:$idx);
        tuples!(@grow [$($seen:$old,)* $ty:$idx] $($rest:$next),*);
    };
    (@grow [$($seen:ident:$old:tt),*]) => {};
    (@impl $($ty:ident:$idx:tt),+) => {
        impl<$($ty: ToJs),+> ToJs for ($($ty,)+) {
            fn to_js(self, env: JsEnv) -> Result<JsValue> {
                let out = array(env)?;
                $(out.define_field(stringify!($idx), &self.$idx.to_js(env)?)?;)+
                Ok(out)
            }
        }

        impl<$($ty: FromJs),+> FromJs for ($($ty,)+) {
            fn from_js(value: JsValue) -> Result<Self> {
                check_length(&value, [$(stringify!($idx)),+].len())?;
                Ok(($($ty::from_js(element(&value, $idx)?)?,)+))
            }
        }
    };
}

tuples!(@grow [] A:0, B:1, C:2, D:3, E:4, F:5, G:6, H:7, I:8, J:9, K:10, L:11);

fn write_set<T: ToJs>(items: impl IntoIterator<Item = T>, env: JsEnv) -> Result<JsValue> {
    let items = write_array(items, env)?;
    js!(return new Set(@{items})).at(env)
}

fn read_set<T: FromJs, C: FromIterator<T>>(value: JsValue) -> Result<C> {
    let env = value.env();
    let items = js!(return Array.from(Set.prototype.values.call(@{value}))).at(env)?;
    (0..length(&items)?)
        .map(|i| T::from_js(element(&items, i)?))
        .collect()
}

impl<T: ToJs, S> ToJs for HashSet<T, S> {
    fn to_js(self, env: JsEnv) -> Result<JsValue> {
        write_set(self, env)
    }
}

impl<T: FromJs + Eq + Hash, S: BuildHasher + Default> FromJs for HashSet<T, S> {
    fn from_js(value: JsValue) -> Result<Self> {
        read_set(value)
    }
}

impl<T: ToJs> ToJs for BTreeSet<T> {
    fn to_js(self, env: JsEnv) -> Result<JsValue> {
        write_set(self, env)
    }
}

impl<T: FromJs + Ord> FromJs for BTreeSet<T> {
    fn from_js(value: JsValue) -> Result<Self> {
        read_set(value)
    }
}

impl<K: ToJs, V: ToJs, S> ToJs for HashMap<K, V, S> {
    default fn to_js(self, env: JsEnv) -> Result<JsValue> {
        write_map(self, env)
    }
}

impl<V: ToJs, S> ToJs for HashMap<String, V, S> {
    fn to_js(self, env: JsEnv) -> Result<JsValue> {
        write_record(self, env)
    }
}

impl<V: ToJs, S> ToJs for HashMap<&str, V, S> {
    fn to_js(self, env: JsEnv) -> Result<JsValue> {
        write_record(self, env)
    }
}

impl<K: FromJs + Eq + Hash, V: FromJs, S: BuildHasher + Default> FromJs for HashMap<K, V, S> {
    default fn from_js(value: JsValue) -> Result<Self> {
        read_map(value)
    }
}

impl<V: FromJs, S: BuildHasher + Default> FromJs for HashMap<String, V, S> {
    fn from_js(value: JsValue) -> Result<Self> {
        read_record(value)
    }
}

impl<K: ToJs, V: ToJs> ToJs for BTreeMap<K, V> {
    default fn to_js(self, env: JsEnv) -> Result<JsValue> {
        write_map(self, env)
    }
}

impl<V: ToJs> ToJs for BTreeMap<String, V> {
    fn to_js(self, env: JsEnv) -> Result<JsValue> {
        write_record(self, env)
    }
}

impl<V: ToJs> ToJs for BTreeMap<&str, V> {
    fn to_js(self, env: JsEnv) -> Result<JsValue> {
        write_record(self, env)
    }
}

impl<K: FromJs + Ord, V: FromJs> FromJs for BTreeMap<K, V> {
    default fn from_js(value: JsValue) -> Result<Self> {
        read_map(value)
    }
}

impl<V: FromJs> FromJs for BTreeMap<String, V> {
    fn from_js(value: JsValue) -> Result<Self> {
        read_record(value)
    }
}

#[doc(hidden)]
pub fn array(env: JsEnv) -> Result<JsValue> {
    js!(return []).at(env)
}

fn length(value: &JsValue) -> Result<usize> {
    let len = js!(return Array.isArray(@{value.clone()}) ? @{value.clone()}.length : null)
        .at(value.env())?;
    len.as_u32()
        .map(|n| n as usize)
        .ok_or_else(|| JsCallError::new("expected an array"))
}

#[doc(hidden)]
pub fn check_length(value: &JsValue, expected: usize) -> Result<()> {
    let len = length(value)?;
    if len != expected {
        return Err(JsCallError::new(format!(
            "expected array length {expected}, got {len}"
        )));
    }
    Ok(())
}

fn write_array<T: ToJs>(items: impl IntoIterator<Item = T>, env: JsEnv) -> Result<JsValue> {
    // Keep inherited setters out of the picture until the result is complete.
    let out = js!(return __rustier_set_prototype([], null)).at(env)?;
    for (index, item) in items.into_iter().enumerate() {
        if index >= u32::MAX as usize {
            return Err(JsCallError::new("array too long"));
        }
        out.set_array_index(index as u32, &item.to_js(env)?)?;
    }

    js!(return __rustier_set_prototype(@{out}, __rustier_array_prototype)).at(env)
}

fn element(array: &JsValue, index: usize) -> Result<JsValue> {
    array
        .own_field(&index.to_string())?
        .ok_or_else(|| JsCallError::new(format!("missing array element {index}")))
}

fn read_record<V: FromJs, C: FromIterator<(String, V)>>(value: JsValue) -> Result<C> {
    let env = value.env();
    let entries = js!(
        const obj = @{value};
        if (obj === null || typeof obj !== "object") throw new TypeError("expected a record");
        const proto = Object.getPrototypeOf(obj);
        if (proto !== null && Object.getPrototypeOf(proto) !== null) throw new TypeError("expected a record");
        return Object.entries(obj);
    ).at(env)?;

    read_entries(entries)
}

fn write_map<K: ToJs, V: ToJs>(
    items: impl IntoIterator<Item = (K, V)>,
    env: JsEnv,
) -> Result<JsValue> {
    let entries = write_array(items, env)?;
    js!(return new Map(@{entries})).at(env)
}

fn read_map<K: FromJs, V: FromJs, C: FromIterator<(K, V)>>(value: JsValue) -> Result<C> {
    let env = value.env();
    let entries = js!(return Array.from(Map.prototype.entries.call(@{value}))).at(env)?;
    read_entries(entries)
}

fn read_entries<K: FromJs, V: FromJs, C: FromIterator<(K, V)>>(entries: JsValue) -> Result<C> {
    (0..length(&entries)?)
        .map(|i| <(K, V)>::from_js(element(&entries, i)?))
        .collect()
}

fn write_record<K: AsRef<str>, V: ToJs>(
    entries: impl IntoIterator<Item = (K, V)>,
    env: JsEnv,
) -> Result<JsValue> {
    let object = env.new_object();
    for (key, value) in entries {
        object.define_field(key.as_ref(), &value.to_js(env)?)?;
    }
    Ok(object)
}

struct NumericBuffer<T: JsTypedArrayElement>(Option<JsTypedArray<T>>);

impl<T: JsTypedArrayElement> Drop for NumericBuffer<T> {
    fn drop(&mut self) {
        // The conversion keeps this buffer private; JavaScript only sees the result.
        let _ = unsafe { self.0.take().unwrap().free() };
    }
}

fn write_numeric_vec<T: JsTypedArrayElement>(values: &[T], env: JsEnv) -> Result<JsValue> {
    if values.is_empty() {
        return array(env);
    }

    let length = u32::try_from(values.len()).map_err(|_| JsCallError::new("array too long"))?;
    let mut buffer = NumericBuffer(Some(env.new_typed_array::<T>(values.len())?));
    let typed = buffer.0.as_mut().unwrap();
    // Nothing else can access the scratch allocation while it is being filled.
    unsafe { typed.as_mut_slice() }.copy_from_slice(values);
    let value = typed.to_js(env)?;

    // Fill a private array without invoking inherited setters or a user iterator.
    js!(
        const buffer = __rustier_current_typed_array(@{value}), length = @{length};
        const result = [];
        const prototype = Object.getPrototypeOf(result);
        Object.setPrototypeOf(result, null);
        result.length = length;
        for (let i = 0; i < length; i++) result[i] = buffer[i];
        Object.setPrototypeOf(result, prototype);
        return result;
    )
    .at(env)
}

fn read_numeric_vec<T: JsTypedArrayElement>(value: JsValue) -> Result<Vec<T>> {
    let length = length(&value)?;
    if length == 0 {
        return Ok(Vec::new());
    }

    // Bound the allocation even when a proxy reports a large length with missing elements.
    const CHUNK: usize = 4096;
    let env = value.env();
    let mut buffer = NumericBuffer(Some(env.new_typed_array::<T>(length.min(CHUNK))?));
    let typed = buffer.0.as_mut().unwrap();
    let js = typed.to_js(env)?;
    let mut result = Vec::new();
    for offset in (0..length).step_by(CHUNK) {
        let count = (length - offset).min(CHUNK);
        read_numeric_chunk::<T>(&value, &js, offset as u32, count as u32)?;
        // The JS call has finished, and the next iteration starts only after the borrow ends.
        result.extend_from_slice(&unsafe { typed.as_slice() }[..count]);
    }
    Ok(result)
}

fn read_numeric_chunk<T: JsTypedArrayElement>(
    array: &JsValue,
    buffer: &JsValue,
    offset: u32,
    count: u32,
) -> Result<()> {
    js!(
        const array = @{array.clone()}, buffer = @{buffer.clone()};
        let out = __rustier_current_typed_array(buffer);
        const offset = @{offset}, count = @{count}, kind = @{T::KIND as u32};
        const missing = Symbol();
        const read = __rustier_owned_field_reader(array);
        const min = [-128, 0, -32768, 0, -2147483648, 0][kind];
        const max = [127, 255, 32767, 65535, 2147483647, 4294967295][kind];
        const expected = ["i8", "u8", "i16", "u16", "i32", "u32", "i64", "u64", "f32", "f64"][kind];
        for (let i = 0; i < count; i++) {
            const index = offset + i;
            const n = read(array, index, missing);
            if (n === missing) throw new TypeError("missing array element " + index);

            if (kind === 6 || kind === 7) {
                if (typeof n !== "bigint" || (kind === 6 ? BigInt.asIntN(64, n) : BigInt.asUintN(64, n)) !== n) {
                    throw new TypeError("expected " + expected);
                }
            } else {
                if (typeof n !== "number" || (kind < 6 && (!Number.isInteger(n) || n < min || n > max))) {
                    throw new TypeError("expected " + expected);
                }
                if (kind === 8 && Number.isFinite(n) && !Number.isFinite(Math.fround(n))) {
                    throw new TypeError("number outside f32 range");
                }
            }
            if (out.length === 0) out = __rustier_current_typed_array(buffer);
            out[i] = n;
        }
    )
    .at(array.env())
}
