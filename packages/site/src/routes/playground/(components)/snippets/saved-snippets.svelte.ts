import { onMount } from 'svelte';
import { isSharedSource, type SharedSource } from '#lib/playground/share';

const library = 'rustier.snippets.v3';
const legacy = 'rustier.shared-snippets.v2';

export type LocalSnippet = SharedSource & { id: string; updated: number };

export function newId() {
	// Unlike randomUUID, getRandomValues is also available on HTTP previews.
	return Array.from(crypto.getRandomValues(new Uint8Array(16)), (byte) =>
		byte.toString(16).padStart(2, '0')
	).join('');
}

function readLibrary(): LocalSnippet[] {
	const stored = localStorage.getItem(library);
	if (stored !== null) {
		const entries = JSON.parse(stored);
		if (
			!Array.isArray(entries) ||
			!entries.every(
				(item) =>
					typeof item?.id === 'string' &&
					typeof item.title === 'string' &&
					typeof item.typescript === 'string' &&
					(item.rust === undefined || typeof item.rust === 'string') &&
					(item.initialFile === undefined ||
						item.initialFile === 'index.ts' ||
						(item.initialFile === 'playground.rs' && typeof item.rust === 'string')) &&
					Number.isFinite(item.updated)
			)
		)
			throw new Error('Invalid library');
		return entries;
	}

	const previous = JSON.parse(localStorage.getItem(legacy) ?? '[]');
	if (!Array.isArray(previous) || !previous.every((item) => isSharedSource(item?.source))) {
		throw new Error('Invalid legacy library');
	}
	// The old list was newest first, but had no timestamps.
	const entries = previous.map(({ source }) => ({
		...source,
		id: newId(),
		updated: 0
	}));
	if (entries.length) {
		localStorage.setItem(library, JSON.stringify(entries));
		localStorage.removeItem(legacy);
	}
	return entries;
}

export class SavedSnippets {
	entries = $state.raw<LocalSnippet[]>([]);
	error = $state('');

	constructor() {
		onMount(() => {
			const refresh = (event?: StorageEvent) => {
				if (event?.key && event.key !== library) return;
				try {
					this.entries = readLibrary();
					this.error = '';
				} catch {
					this.error = 'Could not load My snippets. Check browser storage.';
				}
			};
			refresh();
			window.addEventListener('storage', refresh);
			return () => window.removeEventListener('storage', refresh);
		});
	}

	find(id: string) {
		return this.entries.find((item) => item.id === id);
	}

	// Compare against the version the user opened, not the latest list from a storage event.
	async change(before: LocalSnippet | undefined, after: LocalSnippet | undefined) {
		const id = before?.id ?? after?.id;
		if (!id) return false;
		const commit = () => {
			const entries = readLibrary();
			const current = entries.find((item) => item.id === id);
			if (current?.updated !== before?.updated) {
				this.entries = entries;
				this.error = 'This snippet changed in another tab. Save as a copy to keep your edits.';
				return false;
			}
			const next = entries.filter((item) => item.id !== id);
			if (after) {
				next.push(after);
				next.sort((a, b) => b.updated - a.updated);
			}
			localStorage.setItem(library, JSON.stringify(next));
			this.entries = next;
			this.error = '';
			return true;
		};
		try {
			return navigator.locks ? await navigator.locks.request(library, commit) : commit();
		} catch {
			this.error = 'Could not save changes. Browser storage may be full or unavailable.';
			return false;
		}
	}
}
