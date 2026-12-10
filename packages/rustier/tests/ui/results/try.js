//@ transformed
//@ abi_target

import { rs } from 'rustier';

export const run = text => rs`
    let text: String = ${text};
    let value = text.parse::<u32>()?;
    Ok(value)
`;
