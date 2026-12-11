//@ platform: wasm, wasm64, node
//@ requires_resizable_wasm_memory
//@ run

import { bench } from 'vitest'
import { alloc, free } from 'rustier'

bench('allocate and free a 1 KiB Uint8Array', () => {
  const bytes = alloc('u8', 1024)
  free(bytes)
})
