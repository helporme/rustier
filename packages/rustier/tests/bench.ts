import { bench } from 'vitest'

// Keep input construction and validation outside the timed operation. Bound the
// short suite so every category can run on all three platforms during development.
export const timing = process.env.RUSTIER_BENCH_EXTENDED
  ? {}
  : { time: 60, warmupTime: 15, iterations: 16 }

export function conversion(name: string, input: unknown, write: () => void, read: () => void) {
  const globals = globalThis as typeof globalThis & { __rustierBenchInput?: unknown }
  bench(`Rust → JS / ${name}`, write, timing)
  bench(`JS → Rust / ${name}`, read, {
    ...timing,
    setup() { globals.__rustierBenchInput = input },
    teardown() { delete globals.__rustierBenchInput },
  })
}
