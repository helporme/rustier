function missingPlugin(): never {
  throw new Error('rustier/wasm requires the Rustier plugin with manual Wasm loading')
}

export const wasmUrl: string = missingPlugin()
export const initSync: (module: WebAssembly.Module) => void = missingPlugin
