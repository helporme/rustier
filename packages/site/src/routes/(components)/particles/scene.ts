import DustWorker from './particles.worker?worker';
import type { CompiledModule } from '../../../lib/playground/compilation/import-build';
import { rasterize } from './text';

type Frame = { ready: true } | { image: ImageData | null } | { error: string };
export type ParticleBuild = { compiled?: CompiledModule; args?: number[] };

export function mountScene(container: HTMLElement, report: (error: string) => void) {
	const canvas = container.querySelector('canvas')!;
	const text = container.querySelector<HTMLElement>('[data-type]')!;
	const ctx = canvas.getContext('2d')!;
	const reduced = window.matchMedia('(prefers-reduced-motion: reduce)');
	const pointer = { x: 0, y: 0, down: false, dt: 0 };
	let visible = false;
	let disposed = false;
	let active: Worker | undefined;
	let pending: { worker: Worker; build?: ParticleBuild; onReady?: () => void } | undefined;
	let build: ParticleBuild | undefined;
	let mask: ReturnType<typeof rasterize> | undefined;
	let busy = false;
	let frame = 0;
	let last = 0;
	let until = 0;
	let startup: ReturnType<typeof setTimeout>;
	let timeout: ReturnType<typeof setTimeout>;

	function present(image: ImageData | null) {
		if (image) ctx.putImageData(image, 0, 0);
		canvas.style.visibility = image ? 'visible' : 'hidden';
	}

	function stop() {
		clearTimeout(timeout);
		cancelAnimationFrame(frame);
		frame = 0;
		busy = false;
		active?.terminate();
		active = undefined;
		present(null);
	}

	function schedule() {
		if (!visible || !active || busy || frame) return;
		frame = requestAnimationFrame((now) => {
			frame = 0;
			pointer.dt = Math.min(1 / 30, Math.max(1 / 240, (now - last) / 1000));
			last = now;
			if (!pointer.down && now > until) pointer.x = -canvas.width;
			busy = true;
			active!.postMessage(pointer);
			if (build) {
				timeout = setTimeout(() => {
					stop();
					report('The animation stopped responding. Edit the code or reset the example.');
				}, 10_000);
			}
		});
	}

	function disturb(x: number, y: number, down: boolean) {
		pointer.x = x;
		pointer.y = y;
		pointer.down = down;
		until = performance.now() + 100;
		schedule();
	}

	// Try the new module and its first frame before retiring the working one.
	function start(next?: ParticleBuild, onReady?: () => void) {
		clearTimeout(startup);
		pending?.worker.terminate();
		const worker = new DustWorker({ name: 'rustier-particles' });
		pending = { worker, build: next, onReady };
		if (next) startup = setTimeout(() => fail('The example took too long to start.'), 10_000);
		function fail(message: string) {
			if (worker === active) stop();
			else if (worker === pending?.worker) {
				clearTimeout(startup);
				worker.terminate();
				pending = undefined;
			} else return;
			report(message);
		}
		worker.onerror = (event) => {
			event.preventDefault();
			fail(event.message || 'The animation failed to load.');
		};
		worker.onmessage = ({ data }: MessageEvent<Frame>) => {
			if (worker !== pending?.worker && worker !== active) return;
			if ('ready' in data) {
				worker.postMessage({ text: mask, ...next });
				return;
			}
			if ('error' in data) return fail(data.error);
			if (pending?.worker === worker) {
				clearTimeout(startup);
				stop();
				active = worker;
				pending = undefined;
				build = next;
				if (onReady) {
					onReady();
					if (visible && !reduced.matches) {
						const title = text.querySelector('h2')!.getBoundingClientRect();
						const rect = canvas.getBoundingClientRect();
						disturb(
							title.left + title.width / 2 - rect.left,
							title.top + title.height / 2 - rect.top,
							false
						);
					}
				}
				if (pointer.down || until) {
					until = performance.now() + 100;
					schedule();
				}
				return;
			}
			clearTimeout(timeout);
			busy = false;
			if (!visible) return;
			present(data.image);
			if (data.image || pointer.down || performance.now() < until) schedule();
			else until = 0;
		};
	}

	function layout() {
		if (disposed || !container.clientWidth || !container.clientHeight) return;
		// In-flight frames from the old layout must never paint over reflowed text.
		stop();
		pointer.down = false;
		until = 0;
		mask = rasterize(text, canvas);
		if (pending) start(pending.build, pending.onReady);
		else if (visible) start(build);
	}

	const resize = new ResizeObserver(layout);
	void document.fonts.ready.then(() => {
		if (disposed) return;
		resize.observe(canvas);
		resize.observe(text);
		resize.observe(text.parentElement!);
		document.fonts.addEventListener('loadingdone', layout);
	});

	function setVisible(next: boolean) {
		visible = next;
		if (visible && mask && !active && !pending) start(build);
		if (!visible) {
			pointer.down = false;
			until = 0;
			present(null);
		}
	}

	const visibility = new IntersectionObserver(
		([entry]) => setVisible(entry.intersectionRatio >= 0.01),
		{ threshold: 0.01 }
	);
	visibility.observe(container);

	function move(event: PointerEvent) {
		if (!visible || (event.target instanceof Element && event.target.closest('button, a'))) return;
		if (reduced.matches && !event.buttons) return;
		const rect = canvas.getBoundingClientRect();
		disturb(event.clientX - rect.left, event.clientY - rect.top, !!event.buttons);
	}
	function release() {
		pointer.down = false;
	}
	container.addEventListener('pointermove', move);
	container.addEventListener('pointerdown', move);
	container.addEventListener('pointerup', release);
	container.addEventListener('pointerleave', release);
	container.addEventListener('pointercancel', release);

	return {
		start,
		setEnabled(enabled: boolean) {
			if (enabled) visibility.observe(container);
			else {
				visibility.disconnect();
				setVisible(false);
				stop();
			}
		},
		dispose() {
			disposed = true;
			stop();
			clearTimeout(startup);
			pending?.worker.terminate();
			pending = undefined;
			visibility.disconnect();
			resize.disconnect();
			document.fonts.removeEventListener('loadingdone', layout);
			container.removeEventListener('pointermove', move);
			container.removeEventListener('pointerdown', move);
			container.removeEventListener('pointerup', release);
			container.removeEventListener('pointerleave', release);
			container.removeEventListener('pointercancel', release);
		}
	};
}
