use super::CHUNK_BYTES;
use crate::{Allocation, JsBufferElement, JsCallError, JsEnv, JsValue, js};

pub(super) fn write_numbers<T: JsBufferElement + 'static>(
    items: impl Into<Allocation<T>> + AsRef<[T]>,
    env: JsEnv,
) -> Result<JsValue, JsCallError> {
    match items.as_ref() {
        [a, b, c, d, e] => js!(return [@{*a}, @{*b}, @{*c}, @{*d}, @{*e}]).at(env),
        [a, b, c, d, e, f] => js!(return [@{*a}, @{*b}, @{*c}, @{*d}, @{*e}, @{*f}]).at(env),
        [a, b, c, d, e, f, g] => {
            js!(return [@{*a}, @{*b}, @{*c}, @{*d}, @{*e}, @{*f}, @{*g}]).at(env)
        }
        [a, b, c, d, e, f, g, h] => {
            js!(return [@{*a}, @{*b}, @{*c}, @{*d}, @{*e}, @{*f}, @{*g}, @{*h}]).at(env)
        }
        _ => super::common::write_numbers(items, env),
    }
}

pub(super) fn read_numbers<T: JsBufferElement>(
    value: &JsValue,
    base: u32,
    len: usize,
) -> Result<Vec<T>, JsCallError> {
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
                @{value.clone()}, @{base + start as u32}, @{offset as f64}, @{count as u32}
            )
        )
        .at(env)?;
    }
    Ok(items)
}
