import { examples } from './examples/examples';
import { SvelteURL } from 'svelte/reactivity';
import { Compilation, type BuildInput } from '#lib/playground/compilation';
import { Analyzer } from '#lib/playground/analysis';
import { Terminal } from './terminal/terminal.svelte';
import { untrack } from 'svelte';
import {
	createShareUrl,
	sharedId,
	type PlaygroundFile,
	type SharedSnippet
} from '#lib/playground/share';
import { SavedSnippets } from './snippets/saved-snippets.svelte';

export type PlaygroundSelection = {
	example: string;
	shared: SharedSnippet | null;
};

export class Playground {
	#selection = '';
	#shared: SharedSnippet | null = null;
	saved = new SavedSnippets();
	saving = $state(false);
	saveError = $state('');
	copied = $state(false);

	selected = $state<string>(examples[0].id);
	drafts = $state<Record<string, BuildInput & { selectedFile: PlaygroundFile }>>(
		Object.fromEntries(
			examples.map((example) => [
				example.id,
				{ typescript: example.typescript, selectedFile: 'index.ts' }
			])
		)
	);

	compilation = new Compilation();
	analyzer = new Analyzer(() => this.source);
	terminal = new Terminal();
	outputTab = $state('results');

	constructor(getSelection: () => PlaygroundSelection) {
		this.restore(getSelection());
		$effect(() => {
			const selection = getSelection();
			untrack(() => this.restore(selection));
		});
		$effect(() => {
			if (!this.copied) return;
			const timeout = setTimeout(() => (this.copied = false), 2000);
			return () => clearTimeout(timeout);
		});
	}

	private restore({ example, shared }: PlaygroundSelection) {
		const id = shared ? sharedId(shared.code) : example;
		if (id === this.#selection) return;
		this.#selection = id;
		this.#shared = shared;
		if (shared) {
			if (!this.drafts[id]) {
				this.drafts[id] = {
					typescript: shared.source.typescript,
					rust: shared.source.rust,
					selectedFile: shared.source.initialFile ?? 'index.ts'
				};
			}
			this.saved.remember(shared);
		}
		this.selected = id;
	}

	get title() {
		return (
			examples.find((example) => example.id === this.selected)?.name ??
			this.saved.entries.find((entry) => sharedId(entry.code) === this.selected)?.source.title ??
			this.#shared?.source.title ??
			'Shared snippet'
		);
	}

	save = async (url: URL, title: string, copy: boolean) => {
		if (this.saving) return null;
		this.saving = true;
		this.saveError = '';
		this.copied = false;
		try {
			const source = {
				title: title.trim(),
				typescript: this.source.typescript,
				rust: this.source.rust,
				initialFile: this.source.selectedFile
			};
			const link = createShareUrl(url, source).then((href) => {
				const code = new SvelteURL(href).searchParams.get('code')!;
				if (!this.saved.remember({ code, source })) throw new Error(this.saved.error);
				return href;
			});
			if (copy) {
				if (!navigator.clipboard?.write || typeof ClipboardItem === 'undefined') {
					await link;
					throw new Error(
						'Copying links requires clipboard access on HTTPS. The snippet was saved.'
					);
				}
				// Start writing before awaiting compression to retain Safari's user activation.
				const text = link.then((href) => new Blob([href], { type: 'text/plain' }));
				await Promise.all([
					text,
					navigator.clipboard.write([new ClipboardItem({ 'text/plain': text })])
				]);
				this.copied = true;
			} else {
				await link;
			}
			return await link;
		} catch (error) {
			this.saveError =
				error instanceof Error && error.name === 'Error'
					? error.message
					: 'Could not copy the link. Check clipboard permissions and try again.';
			return null;
		} finally {
			this.saving = false;
		}
	};

	addRustFile = () => {
		this.source.rust = '';
		this.source.selectedFile = 'playground.rs';
	};

	run = () => {
		this.outputTab = 'results';
		this.terminal.show();
		return this.compilation.run(this.source);
	};

	get source() {
		return this.drafts[this.selected];
	}
}
