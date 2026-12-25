use super::CHUNK_BYTES;
use crate::convert::bridge::Borrowed;
use crate::{Allocation, JsBuffer, JsBufferElement, JsEnv, JsError, JsRef, js};

pub fn write_numbers<T: JsBufferElement + crate::Js + 'static>(
    items: impl Into<Allocation<T>> + AsRef<[T]>,
    env: JsEnv,
) -> Result<JsRef, JsError> {
    // At small arities a literal is cheaper than registering a temporary view.
    match items.as_ref() {
        [] => return Ok(rustier_sys::abi::empty_array(env.into()).into()),
        [a] => return js!(return [@{*a}]).at(env),
        [a, b] => return js!(return [@{*a}, @{*b}]).at(env),
        [a, b, c] => return js!(return [@{*a}, @{*b}, @{*c}]).at(env),
        [a, b, c, d] => return js!(return [@{*a}, @{*b}, @{*c}, @{*d}]).at(env),
        values if values.len() > u32::MAX as usize => {
            return Err(JsError::new("array too long"));
        }
        _ => {}
    }

    let mut buffer = JsBuffer::from_allocation(env, items.into())?;
    let view = buffer.as_js(env)?;
    let result =
        js!(return __rustier_buffer_types_by_kind[@{T::KIND as u32}].toArray(@{view})).at(env);
    // The temporary view is no longer needed, even if copying threw.
    unsafe { buffer.free()? };
    result
}

pub fn read_numbers<T: JsBufferElement>(
    value: &crate::JsValue<'_>,
    start: u32,
    len: usize,
) -> Result<Vec<T>, JsError> {
    if let Some(items) = value.inner.copy_typed(start as usize, len) {
        return Ok(items);
    }
    let env = value.env();
    let mut items = Vec::new();

    // Reuse a private Node buffer for full chunks, then size the last view
    // exactly so indexing never reads past the original array length.
    while items.len() < len {
        let remaining = len - items.len();
        let count = remaining.min(CHUNK_BYTES / size_of::<T>());
        let mut buffer = JsBuffer::<T>::new(env, count)?;
        let view = buffer.as_js(env)?;
        let result: Result<(), JsError> = (0..remaining / count).try_for_each(|_| {
            js!(
                __rustier_buffer_types_by_kind[@{T::KIND as u32}].fromArray(
                    @{*value}, @{start + items.len() as u32}, @{Borrowed(&view)}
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
