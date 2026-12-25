import { isHttpError } from '@sveltejs/kit';
import { build } from '#lib/playground/compilation';
import type { CompiledModule } from '../../../lib/playground/compilation/import-build';
import typescript from './particles.ts?raw';
import rust from './particles.rs?raw';
import { mountScene } from './scene';

const original = { 'particles.ts': typescript, 'particles.rs': rust };

// Only substitute literal defaults in the shipped function. All other edits
// go through the TypeScript compiler, including changes inside an rs template.
function parameters(source: string) {
	const values: number[] = [];
	const template = source.replace(
		/\b(count|radius|force)\s*=\s*(-?(?:0|[1-9](?:_?\d)*)(?:\.\d+)?)(?=\s*[,)])/g,
		(_, name, literal) => {
			values.push(Number(literal.replaceAll('_', '')));
			return `${name} =`;
		}
	);
	return { template, values };
}

const defaults = parameters(typescript).template;

export class ParticleExample {
	files = $state({ ...original });
	selected = $state<keyof typeof original>('particles.ts');
	enabled = $state(true);
	pending = $state(false);
	error = $state('');
	#scene?: ReturnType<typeof mountScene>;
	#revision = 0;
	#lastBuild?: { typescript: string; rust: string; compiled: CompiledModule };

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
			const source = this.files['particles.ts'];
			const code = this.files['particles.rs'];
			const { template, values } = parameters(source);
			const args = template === defaults && values.length === 3 ? values : undefined;
			const entry = args ? typescript : source;
			let compiled: CompiledModule | undefined;
			if (entry !== typescript || code !== rust) {
				if (this.#lastBuild?.typescript === entry && this.#lastBuild.rust === code) {
					compiled = this.#lastBuild.compiled;
				} else {
					const result = await build({ typescript: entry, rust: code });
					if (revision !== this.#revision) return;
					if (result.type === 'err') throw new Error(result.message);
					compiled = result;
					this.#lastBuild = { typescript: entry, rust: code, compiled };
				}
			}
			this.#scene?.start({ compiled, args }, () => {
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
