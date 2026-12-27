//@ platform: wasm, wasm64, node
//@ no_diagnostics
//@ run

// RUSTIER_BENCH_ALLOCATIONS=1 vitest bench --run
// This module replaces the bridge allocator, so never link it into latency runs.
import { bench } from 'vitest'
import { rs } from 'rustier'
import { timing } from '../../bench'

const probe = (kind, stringCount, handleCount, input) => rs`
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
  let strings: u32 = ${stringCount};
  let handles: u32 = ${handleCount};
  let strings = vec![String::from("hello"); strings as usize];
  let handles = vec![js!({})?; handles as usize];
  let input: JsValue = ${input};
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
    5 => js!(@{strings}),
    6 => js!(@{handles}),
    7 => js!(@{strings}; @{handles}),
    8 => js!(@{text.as_str()}),
    9 => input.to::<u32>().map(drop),
    10 => input.to::<String>().map(drop),
    11 => input.to::<Vec<u32>>().map(drop),
    12 => input.to::<Point>().map(drop),
    13 => input.to::<Vec<Vec<u32>>>().map(drop),
    14 => input.to::<Option<String>>().map(drop),
    15 => js!(@{[1u32; 15]}),
    16 => js!(@{[1u32; 16]}),
    17 => js!(@{[1u32; 17]}),
    63 => js!(@{[1u32; 63]}),
    64 => js!(@{[1u32; 64]}),
    65 => js!(@{[1u32; 65]}),
    _ => unreachable!(),
  }?;

  let calls = CALLS.load(Relaxed) as u32;
  let bytes = TOTAL.load(Relaxed) as u32;
  let peak = PEAK.load(Relaxed).saturating_sub(live) as u32;
  js!(return { calls: @{calls}, bytes: @{bytes}, peak: @{peak} })
`

function measure(name, kind, input, strings = 0, handles = 0) {
  const run = () => probe(kind, strings, handles, input)
  const { calls, bytes, peak } = run()
  bench(`${name}: ${calls} Rust allocations, ${bytes} B total, ${peak} B peak above fixture`,
    run, timing)
}

measure('Control', 0)
measure('Three u32s', 1)
measure('Vec<u32>', 2)
measure('Vec<Point>', 3)
measure('String', 4)
measure('Borrowed str', 8)
for (const n of [0, 1, 3, 4, 5, 8, 16]) {
  measure(`${n} strings`, 5, undefined, n)
  measure(`${n} handles`, 6, undefined, 0, n)
}
for (const [s, h] of [[2, 2], [4, 4], [4, 5], [5, 4], [5, 5]]) {
  measure(`${s} strings + ${h} handles`, 7, undefined, s, h)
}
for (const n of [15, 16, 17, 63, 64, 65]) measure(`${n} expanded u32s`, n)
measure('Decode u32', 9, 42)
measure('Decode String', 10, '🌱'.repeat(4096))
measure('Decode ASCII', 10, 'x'.repeat(16384))
measure('Decode BMP', 10, '中'.repeat(4096))
measure('Decode Vec<u32>', 11, Array(4096).fill(42))
measure('Decode Point', 12, { x: 1, y: 2 })
for (const n of [0, 4, 1024, 4096]) {
  measure(`Decode ${n} nested vectors`, 13, Array.from({ length: n }, () => [1, 2, 3]))
}
measure('Decode None', 14, undefined)
measure('Decode Some', 14, 'hello')
