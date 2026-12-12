use super::{FromJs, Result, ToJs, put};
#[cfg(not(target_family = "wasm"))]
use crate::JsBuffer;
use crate::{JsBufferElement, JsCallError, JsEnv, JsValue, ToJsBuffer, js};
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

impl<T: ToJs, const N: usize> ToJs for [T; N] {
    default fn to_js(self, env: JsEnv) -> Result<JsValue> {
        write_array(self, env)
    }
}

impl<T: FromJs, const N: usize> FromJs for [T; N] {
    default fn from_js(value: JsValue) -> Result<Self> {
        check_length(&value, N)?;
        let items: Vec<_> = (0..N)
            .map(|i| T::from_js(element(&value, i)?))
            .collect::<Result<_>>()?;
        Ok(items.try_into().unwrap_or_else(|_| unreachable!()))
    }
}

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

crate::js::for_buffer_elements!(numeric_collections);

fn write_numbers<T: JsBufferElement + 'static>(
    items: impl ToJsBuffer<T> + AsRef<[T]>,
    env: JsEnv,
) -> Result<JsValue> {
    // At small arities a literal is cheaper than registering a temporary view.
    match items.as_ref() {
        [] => return array(env),
        [a] => return js!(return [@{*a}]).at(env),
        [a, b] => return js!(return [@{*a}, @{*b}]).at(env),
        [a, b, c] => return js!(return [@{*a}, @{*b}, @{*c}]).at(env),
        [a, b, c, d] => return js!(return [@{*a}, @{*b}, @{*c}, @{*d}]).at(env),
        [a, b, c, d, e] if cfg!(target_family = "wasm") => {
            return js!(return [@{*a}, @{*b}, @{*c}, @{*d}, @{*e}]).at(env);
        }
        [a, b, c, d, e, f] if cfg!(target_family = "wasm") => {
            return js!(return [@{*a}, @{*b}, @{*c}, @{*d}, @{*e}, @{*f}]).at(env);
        }
        [a, b, c, d, e, f, g] if cfg!(target_family = "wasm") => {
            return js!(return [@{*a}, @{*b}, @{*c}, @{*d}, @{*e}, @{*f}, @{*g}]).at(env);
        }
        [a, b, c, d, e, f, g, h] if cfg!(target_family = "wasm") => {
            return js!(return [@{*a}, @{*b}, @{*c}, @{*d}, @{*e}, @{*f}, @{*g}, @{*h}]).at(env);
        }
        values if values.len() > u32::MAX as usize => {
            return Err(JsCallError::new("array too long"));
        }
        _ => {}
    }

    let mut buffer = items.try_to_js_buffer(env)?;
    let view = (&mut buffer).to_js(env)?;
    let result =
        js!(return __rustier_buffer_types_by_kind[@{T::KIND as u32}].toArray(@{view})).at(env);
    // The temporary view is no longer needed, even if copying threw.
    unsafe { buffer.free()? };
    result
}

// Bound the initial allocation even for huge sparse arrays.
const CHUNK_BYTES: usize = 64 * 1024;

#[cfg(target_family = "wasm")]
fn read_numbers<T: JsBufferElement>(value: &JsValue, len: usize) -> Result<Vec<T>> {
    let env = value.env();
    let mut items = Vec::<T>::new();

    while items.len() < len {
        let start = items.len();
        let count = (len - start).min(CHUNK_BYTES / size_of::<T>());
        items
            .try_reserve(count)
            .map_err(|_| JsCallError::new("could not allocate vector"))?;

        // Wasm can write directly into the initialized destination. The view
        // exists only during this call, before any subsequent Vec growth.
        items.resize(start + count, T::default());
        let offset = items.as_mut_ptr().wrapping_add(start).expose_provenance();
        js!(
            __rustier_buffer_types_by_kind[@{T::KIND as u32}].fromArray(
                @{value.clone()}, @{start as u32}, @{offset as f64}, @{count as u32}
            )
        )
        .at(env)?;
    }
    Ok(items)
}

#[cfg(not(target_family = "wasm"))]
fn read_numbers<T: JsBufferElement>(value: &JsValue, len: usize) -> Result<Vec<T>> {
    let env = value.env();
    let mut items = Vec::new();

    // Reuse a private Node buffer for full chunks, then size the last view
    // exactly so indexing never reads past the original array length.
    while items.len() < len {
        let remaining = len - items.len();
        let count = remaining.min(CHUNK_BYTES / size_of::<T>());
        let mut buffer = JsBuffer::<T>::new(env, count)?;
        let view = (&mut buffer).to_js(env)?;
        let result: Result<()> = (0..remaining / count).try_for_each(|_| {
            js!(
                __rustier_buffer_types_by_kind[@{T::KIND as u32}].fromArray(
                    @{value.clone()}, @{items.len() as u32}, @{view.clone()}
                )
            )
            .at(env)?;
            // Only the synchronous conversion above has access to this view.
            items.extend_from_slice(unsafe { buffer.as_slice() });
            Ok(())
        });
        unsafe { buffer.free()? };
        result?;
    }
    Ok(items)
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
                $(put(&out, stringify!($idx), self.$idx.to_js(env)?)?;)+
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
    let out = array(env)?;
    for (index, item) in items.into_iter().enumerate() {
        if index >= u32::MAX as usize {
            return Err(JsCallError::new("array too long"));
        }
        put(&out, &index.to_string(), item.to_js(env)?)?;
    }

    Ok(out)
}

fn element(array: &JsValue, index: usize) -> Result<JsValue> {
    js!(return @{array.clone()}[@{index as u32}]).at(array.env())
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
    let object = JsValue::object(env);
    for (key, value) in entries {
        put(&object, key.as_ref(), value.to_js(env)?)?;
    }
    Ok(object)
}
