import { buffer, free, rs } from 'rustier'
import { initSync } from 'rustier/wasm'

class ToneProcessor extends AudioWorkletProcessor {
  constructor({ processorOptions }) {
    super()
    initSync(processorOptions.module)
    this.samples = buffer('f32', 128)
    this.phase = 0
    this.frequency = processorOptions.frequency
    this.port.onmessage = event => { this.frequency = event.data }
  }

  process(_, outputs) {
    const channel = outputs[0][0]
    if (channel.length !== this.samples.length) {
      free(this.samples)
      this.samples = buffer('f32', channel.length)
    }

    this.phase = rs`
      let value: JsValue = ${this.samples};
      let mut samples = value.to::<JsBuffer<f32>>().unwrap(); // TODO: support buffer casting directly
      let mut phase: f32 = ${this.phase};
      let step: f32 = ${this.frequency / sampleRate};
      for sample in unsafe { samples.as_mut_slice() } {
          *sample = 0.1 * (phase * std::f32::consts::TAU).sin();
          phase = (phase + step).fract();
      }
      phase
    `
    channel.set(this.samples)
    return true
  }
}

registerProcessor('tone', ToneProcessor)
