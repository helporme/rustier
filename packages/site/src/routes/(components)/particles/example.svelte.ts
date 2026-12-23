import { isHttpError } from '@sveltejs/kit';
import { build } from '#lib/playground/compilation';
import typescript from './particles.ts?raw';
import rust from './particles.rs?raw';
import { mountScene } from './scene';

const original = { 'particles.ts': typescript, 'particles.rs': rust };

export class ParticleExample {
	files = $state({ ...original });
	selected = $state<keyof typeof original>('particles.ts');
	enabled = $state(true);
	pending = $state(false);
	error = $state('');
	#scene?: ReturnType<typeof mountScene>;
	#revision = 0;

	mount = (container: HTMLElement) => {
		this.#scene = mountScene(container, (error) => {
			this.pending = false;
			this.error = error;
		});
		return () => {
			this.#revision++;
			this.#scene?.dispose();
			this.#scene = undefined;
		};
	};

	toggle = () => {
		this.enabled = !this.enabled;
		this.#scene?.setEnabled(this.enabled);
	};

	reset = () => {
		this.#revision++;
		this.files = { ...original };
		this.pending = false;
		this.error = '';
		this.#scene?.start();
	};

	build = async () => {
		if (this.pending) return;
		const revision = ++this.#revision;
		this.pending = true;
		this.error = '';
		try {
			const result = await build({
				typescript: this.files['particles.ts'],
				rust: this.files['particles.rs']
			});
			if (revision !== this.#revision) return;
			if (result.type === 'err') throw new Error(result.message);
			this.#scene?.start(result, () => {
				this.pending = false;
			});
		} catch (cause) {
			if (revision !== this.#revision) return;
			this.pending = false;
			this.error = isHttpError(cause)
				? cause.body.message
				: cause instanceof Error
					? cause.message
					: String(cause);
		}
	};
}
