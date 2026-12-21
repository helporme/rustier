import { SvelteURL } from 'svelte/reactivity';
import { goto } from '$app/navigation';
import { resolve } from '$app/paths';
import { Compilation } from '#lib/playground/compilation';
import { createShareUrl, slugify, type SharedSource } from '#lib/playground/share';

export class SnippetActions {
	readonly compilation = new Compilation();
	copied = $state(false);
	opening = $state(false);
	message = $state('');
	#source: () => SharedSource;

	constructor(source: () => SharedSource) {
		this.#source = source;
	}

	resetMessage = () => {
		this.copied = false;
		this.message = '';
	};

	run = () => {
		this.message = '';
		const { typescript, rust } = this.#source();
		void this.compilation.run({ typescript, rust });
	};

	copy = async () => {
		const { initialFile, rust, typescript } = this.#source();
		try {
			await navigator.clipboard.writeText(
				initialFile === 'playground.rs' ? (rust ?? '') : typescript
			);
			this.copied = true;
			this.message = 'Code copied';
		} catch {
			this.copied = false;
			this.message = 'Could not copy the code.';
		}
	};

	openPlayground = async () => {
		this.opening = true;
		this.message = '';
		try {
			const source = this.#source();
			const url = await createShareUrl(
				new SvelteURL(resolve('/playground/[[slug]]', {}), location.href),
				source
			);
			await goto(
				resolve(`/playground/[[slug]]?${new SvelteURL(url).searchParams}`, {
					slug: slugify(source.title)
				})
			);
		} catch (error) {
			this.message = error instanceof Error ? error.message : 'Could not open the playground.';
		} finally {
			this.opening = false;
		}
	};
}
