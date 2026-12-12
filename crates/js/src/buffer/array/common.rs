use crate::{Allocation, JsBuffer, JsBufferElement, JsCallError, JsEnv, JsValue, js};

pub(super) fn write_numbers<T: JsBufferElement + 'static>(
    items: impl Into<Allocation<T>> + AsRef<[T]>,
    env: JsEnv,
) -> Result<JsValue, JsCallError> {
    // At small arities a literal is cheaper than registering a temporary view.
    match items.as_ref() {
        [] => return js!(return []).at(env),
        [a] => return js!(return [@{*a}]).at(env),
        [a, b] => return js!(return [@{*a}, @{*b}]).at(env),
        [a, b, c] => return js!(return [@{*a}, @{*b}, @{*c}]).at(env),
        [a, b, c, d] => return js!(return [@{*a}, @{*b}, @{*c}, @{*d}]).at(env),
        values if values.len() > u32::MAX as usize => {
            return Err(JsCallError::new("array too long"));
        }
        _ => {}
    }

    let mut buffer = JsBuffer::from_allocation(env, items.into())?;
    let view = buffer.as_value(env)?;
    let result =
        js!(return __rustier_buffer_types_by_kind[@{T::KIND as u32}].toArray(@{view})).at(env);
    // The temporary view is no longer needed, even if copying threw.
    unsafe { buffer.free()? };
    result
}
