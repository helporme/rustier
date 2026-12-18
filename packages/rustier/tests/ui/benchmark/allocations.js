//@ platform: wasm, wasm64, node
//@ no_diagnostics
//@ run

// RUSTIER_BENCH_ALLOCATIONS=1 vitest bench --run
// This module replaces the bridge allocator, so never link it into latency runs.
import { bench } from 'vitest'
import { rs } from 'rustier'
import { timing } from '../../bench'

const probe = kind => rs`
  use std::alloc::{GlobalAlloc, Layout, System};
  use std::sync::atomic::{AtomicUsize, Ordering::Relaxed};

  static CALLS: AtomicUsize = AtomicUsize::new(0);
  static TOTAL: AtomicUsize = AtomicUsize::new(0);
  static LIVE: AtomicUsize = AtomicUsize::new(0);
  static PEAK: AtomicUsize = AtomicUsize::new(0);

  struct Counter;
  #[global_allocator]
  static ALLOCATOR: Counter = Counter;

  // SAFETY: Both operations delegate unchanged to System. Updating the
  // counters never allocates and cannot unwind.
  unsafe impl GlobalAlloc for Counter {
    unsafe fn alloc(&self, layout: Layout) -> *mut u8 {
      let ptr = unsafe { System.alloc(layout) };
      if !ptr.is_null() {
        CALLS.fetch_add(1, Relaxed);
        TOTAL.fetch_add(layout.size(), Relaxed);
        let old = LIVE.fetch_add(layout.size(), Relaxed);
        PEAK.fetch_max(old.wrapping_add(layout.size()), Relaxed);
      }
      ptr
    }

    unsafe fn dealloc(&self, ptr: *mut u8, layout: Layout) {
      LIVE.fetch_sub(layout.size(), Relaxed);
      unsafe { System.dealloc(ptr, layout) }
    }
  }

  #[derive(Js, Clone)]
  struct Point { x: f64, y: f64 }

  let kind: u8 = ${kind};
  let values = vec![42u32; 4096];
  let points = vec![Point { x: 1., y: 2. }; 4096];
  let text = "🌱".repeat(4096);
  let strings = vec![String::from("hello"); if kind == 6 { 5 } else { 4 }];
  let handles = vec![js!({})?; if kind == 8 { 5 } else { 4 }];
  let live = LIVE.load(Relaxed);
  PEAK.store(live, Relaxed);
  CALLS.store(0, Relaxed);
  TOTAL.store(0, Relaxed);

  match kind {
    0 => js!(),
    1 => js!(@{1u32}; @{2u32}; @{3u32}),
    2 => js!(@{values}),
    3 => js!(@{points}),
    4 => js!(@{text}),
    5 | 6 => js!(@{strings}),
    7 | 8 => js!(@{handles}),
    _ => js!(@{strings}; @{handles}),
  }?;

  let calls = CALLS.load(Relaxed) as u32;
  let bytes = TOTAL.load(Relaxed) as u32;
  let peak = PEAK.load(Relaxed).saturating_sub(live) as u32;
  js!(return { calls: @{calls}, bytes: @{bytes}, peak: @{peak} })
`

const cases = [
  'Control', 'Three u32s', 'Vec<u32>', 'Vec<Point>', 'String',
  '4 strings', '5 strings', '4 handles', '5 handles', '4 strings + 4 handles',
]
for (const [kind, name] of cases.entries()) {
  const { calls, bytes, peak } = probe(kind)
  bench(`${name}: ${calls} Rust allocations, ${bytes} B total, ${peak} B peak above fixture`,
    () => probe(kind), timing)
}
