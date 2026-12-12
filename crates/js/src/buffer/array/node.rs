use super::CHUNK_BYTES;
pub(super) use super::common::write_numbers;
use crate::{JsBuffer, JsBufferElement, JsCallError, JsValue, js};

pub(super) fn read_numbers<T: JsBufferElement>(
    value: &JsValue,
    start: u32,
    len: usize,
) -> Result<Vec<T>, JsCallError> {
    let env = value.env();
    let mut items = Vec::new();

    // Reuse a private Node buffer for full chunks, then size the last view
    // exactly so indexing never reads past the original array length.
    while items.len() < len {
        let remaining = len - items.len();
        let count = remaining.min(CHUNK_BYTES / size_of::<T>());
        let mut buffer = JsBuffer::<T>::new(env, count)?;
        let view = buffer.as_value(env)?;
        let result: Result<(), JsCallError> = (0..remaining / count).try_for_each(|_| {
            js!(
                __rustier_buffer_types_by_kind[@{T::KIND as u32}].fromArray(
                    @{value.clone()}, @{start + items.len() as u32}, @{view.clone()}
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
