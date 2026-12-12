import { examples } from './examples/examples';
import { Compilation } from '#lib/playground/compilation';
import { Analyzer } from '#lib/playground/analysis';
import { Terminal } from './terminal/terminal.svelte';
import { onMount, untrack } from 'svelte';
import { sharedId, type SharedSnippet, type SharedSource } from '#lib/playground/share';
import { newId, SavedSnippets, type LocalSnippet } from './snippets/saved-snippets.svelte';
import { Drafts, type Draft } from './snippets/drafts';

type Selection = {
	example: string;
	shared: SharedSnippet | null;
	local?: string | null;
	blank?: string | null;
};

function original(selection: Selection) {
	const example = examples.find((item) => item.id === selection.example);
	return (
		selection.shared?.source ?? {
			title: example?.name ?? 'Untitled',
			typescript: example?.typescript ?? ''
		}
	);
}

function identity({ shared, example, local, blank }: Selection) {
	return shared
		? sharedId(shared.code)
		: local
			? `local:${local}`
			: blank
				? `blank:${blank}`
				: example;
}

export class Playground {
	saved = new SavedSnippets();
	drafts = new Drafts();
	#ready = $state(false);
	#base = $state.raw<SharedSource>({ title: '', typescript: '' });
	local = $state.raw<LocalSnippet>();
	stale = $derived(!!this.local && this.saved.find(this.local.id)?.updated !== this.local.updated);
	selected = $state('');
	source = $state<Draft>({ typescript: '', selectedFile: 'index.ts' });
	dirty = $derived(
		this.source.typescript !== this.#base.typescript || this.source.rust !== this.#base.rust
	);
	title = $derived(this.#base.title);
	snapshot = $derived({
		title: this.title,
		typescript: this.source.typescript,
		rust: this.source.rust,
		initialFile: this.source.selectedFile
	});
	draftError = $state('');
	notice = $state('');
	removed = $state.raw<LocalSnippet>();
	saving = $state(false);
	compilation = new Compilation();
	analyzer = new Analyzer(() => this.source);
	terminal = new Terminal();
	outputTab = $state('results');

	constructor(
		getSelection: () => Selection,
		private openLocal: (id: string) => Promise<void>
	) {
		this.restore(getSelection());
		onMount(() => {
			this.#ready = true;
		});
		$effect(() => {
			if (!this.#ready) return;
			const selection = getSelection();
			untrack(() => this.restore(selection));
		});
		$effect(() => {
			if (!this.#ready) return;
			const id = this.selected;
			const value = this.dirty ? { ...this.source } : null;
			const stale = this.stale;
			untrack(() => {
				this.draftError = this.drafts.write(id, value, stale);
			});
		});
		$effect(() => {
			if (!this.notice) return;
			const timeout = setTimeout(() => this.notify(''), this.removed ? 8000 : 2000);
			return () => clearTimeout(timeout);
		});
	}

	private restore(selection: Selection) {
		if (this.#ready && this.selected !== identity(selection)) this.saved.error = '';
		this.selected = identity(selection);
		this.local = selection.local ? this.saved.find(selection.local) : undefined;
		this.#base = this.local ?? original(selection);
		const draft = this.#ready ? this.drafts.read(this.selected) : null;
		if (draft) this.source = draft;
		else this.revert();
		if (draft != null && this.dirty && !this.removed) this.notify('Draft restored');
	}

	revert() {
		const { typescript, rust, initialFile } = this.#base;
		this.source = { typescript, rust, selectedFile: initialFile ?? 'index.ts' };
	}

	notify(message: string, removed?: LocalSnippet) {
		this.notice = message;
		this.removed = removed;
	}

	async save(source: SharedSource, target?: LocalSnippet | 'duplicate') {
		if (this.saving) return false;
		this.saving = true;
		const before = target === 'duplicate' ? undefined : target;
		const selected = this.selected;
		const next = {
			title: source.title.trim(),
			typescript: source.typescript,
			rust: source.rust,
			initialFile: source.initialFile,
			id: before?.id ?? newId(),
			updated: Math.max(Date.now(), (before?.updated ?? 0) + 1)
		};
		try {
			if (!(await this.saved.change(before, next))) return false;
			if (selected === this.selected) {
				if (before && before.id === this.local?.id) {
					this.local = this.#base = next;
				} else if (!before) {
					if (
						!target &&
						this.source.typescript === next.typescript &&
						this.source.rust === next.rust
					) {
						this.drafts.write(selected, null, this.stale);
					}
					await this.openLocal(next.id);
				}
			}
			if (!before || before.title !== next.title) this.notify('Saved');
			return true;
		} finally {
			this.saving = false;
		}
	}

	async remove(item: LocalSnippet) {
		if (!(await this.saved.change(item, undefined))) return;
		if (this.local?.id === item.id) this.local = undefined;
		this.notify('Snippet removed', item);
	}

	async undo() {
		const item = this.removed;
		if (!item || !(await this.saved.change(undefined, item))) return;
		if (this.selected === `local:${item.id}`) this.local = this.#base = item;
		this.notify('Snippet restored');
	}

	addRustFile = () => {
		this.source.rust = '';
		this.source.selectedFile = 'playground.rs';
	};

	run = () => {
		this.terminal.show();
		this.outputTab = 'results';
		return this.compilation.run(this.source);
	};
}
