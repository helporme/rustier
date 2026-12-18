use super::CHUNK_BYTES;
use crate::convert::bridge::Borrowed;
use crate::{Allocation, JsBufferElement, JsEnv, JsError, JsValue, js};

pub fn write_numbers<T: JsBufferElement + crate::Js + 'static>(
    items: impl Into<Allocation<T>> + AsRef<[T]>,
    env: JsEnv,
) -> Result<JsValue, JsError> {
    let items = items.as_ref();
    if items.is_empty() {
        return js!(return []).at(env);
    }
    let len = u32::try_from(items.len()).map_err(|_| JsError::new("array too long"))?;
    let ptr = items.as_ptr().expose_provenance() as f64;
    js!(
        const type = __rustier_buffer_types_by_kind[@{T::KIND as u32}];
        return type.toArray(new type.constructor(__rustier_current_buffer(), @{ptr}, @{len}))
    )
    .at(env)
}

pub fn read_numbers<T: JsBufferElement>(
    value: &JsValue,
    base: u32,
    len: usize,
) -> Result<Vec<T>, JsError> {
    let env = value.env();
    let mut items = Vec::<T>::new();

    while items.len() < len {
        let start = items.len();
        let count = (len - start).min(CHUNK_BYTES / size_of::<T>());
        items
            .try_reserve(count)
            .map_err(|_| JsError::new("could not allocate vector"))?;

        // Wasm can write directly into the initialized destination. The view
        // exists only during this call, before any subsequent Vec growth.
        items.resize(start + count, T::default());
        let offset = items.as_mut_ptr().wrapping_add(start).expose_provenance();
        js!(
            __rustier_buffer_types_by_kind[@{T::KIND as u32}].fromArray(
                @{Borrowed(value)}, @{base + start as u32}, @{offset as f64}, @{count as u32}
            )
        )
        .at(env)?;
    }
    Ok(items)
}
