#!/usr/bin/env node
import { rs } from 'rustier';

// Rust renders a frame; Node owns the terminal and the animation clock.
function torus(angle: number): string {
  return rs`
    let angle: f64 = ${angle};
    let (sin, cos) = angle.sin_cos();
    let mut pixels = [[b' '; 48]; 22];
    let mut depth = [[0.0; 48]; 22];
    for i in 0..96 {
      let (u, v) = (i as f64 * std::f64::consts::TAU / 96.0).sin_cos();
      for j in 0..48 {
        let (s, c) = (j as f64 * std::f64::consts::TAU / 48.0).sin_cos();
        let x = (2.0 + c) * v;
        let y = (2.0 + c) * u;
        let z = y * sin + s * cos;
        let scale = 1.0 / (6.0 - z);
        let col = (24.0 + 34.0 * scale * x) as usize;
        let row = (11.0 - 17.0 * scale * (y * cos - s * sin)) as usize;
        if scale > depth[row][col] {
          depth[row][col] = scale;
          let light = (c * u * sin + s * cos - c * v) / 2.0_f64.sqrt();
          pixels[row][col] = b".:-=+*#%@"[((light + 1.0) * 4.0) as usize];
        }
      }
    }
    pixels.iter().map(|line| String::from_utf8_lossy(line)).collect::<Vec<_>>().join("\n")
  `;
}

const greeting = rs`String::from("Hello, world!")`;
if (process.stdout.isTTY) {
  const start = Date.now();
  const draw = () => process.stdout.write(`\x1b[H${greeting}\n${torus(0.5 + (Date.now() - start) / 1000)}\n`);
  process.stdout.write('\x1b[2J');
  draw();
  setInterval(draw, 50);
} else {
  console.log(`${greeting}\n${torus(0.5)}`);
}
