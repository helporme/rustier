import { createDust, type Pointer, type TextMask } from './particles';
import { importBuild } from '../../../lib/playground/compilation/import-build';
import type { ParticleBuild } from './scene';
import { EXECUTION_CONSOLE } from '../../../lib/playground/compilation/execution-protocol';

type Start = { text: TextMask } & ParticleBuild;

// Each build gets its own worker, including its Rust state and pixel buffer.
self.onmessage = async ({ data }: MessageEvent<Start>) => {
	Object.assign(globalThis, { [EXECUTION_CONSOLE]: console });
	try {
		const factory = data.compiled ? (await importBuild(data.compiled)).createDust : createDust;
		if (typeof factory !== 'function') throw new Error('Export a createDust(text) function.');
		const step = factory(data.text, ...(data.args ?? []));
		const { width, height } = data.text;
		let image: ImageData | null = null;
		const paint = (pixels: Uint8Array) => {
			image = new ImageData(new Uint8ClampedArray(pixels), width, height);
		};
		const draw = (pointer: Pointer) => {
			const moving = step(pointer, paint);
			if (!moving) image = null;
			self.postMessage({ image }, { transfer: image ? [image.data.buffer] : [] });
			image = null;
		};
		self.onmessage = ({ data }: MessageEvent<Pointer>) => draw(data);
		draw({ x: -width, y: -height, down: false, dt: 0 });
	} catch (cause) {
		self.postMessage({ error: cause instanceof Error ? cause.message : String(cause) });
	}
};

// The Rustier runtime instantiates Wasm with top-level await.
self.postMessage({ ready: true });
