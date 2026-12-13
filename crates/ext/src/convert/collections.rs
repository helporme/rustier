use super::{FromJs, Result, ToJs, derive::put};
use rustier_js::{JsCallError, JsEnv, JsValue, js};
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

#[doc(hidden)]
pub fn object(env: JsEnv) -> Result<JsValue> {
    js!({}).at(env)
}

pub(super) fn length(value: &JsValue) -> Result<usize> {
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
    let object = object(env)?;
    for (key, value) in entries {
        put(&object, key.as_ref(), value.to_js(env)?)?;
    }
    Ok(object)
}
