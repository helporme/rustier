import type { BuildInput } from '#lib/playground/compilation';
import type { PlaygroundFile } from '#lib/playground/share';

export type Draft = BuildInput & { selectedFile: PlaygroundFile };

const prefix = 'rustier.draft:';
const multiFile = 'rustier:files:';

function decode(value?: string | null): Draft | undefined {
	if (value == null) return;
	if (value.startsWith(multiFile)) {
		try {
			const draft = JSON.parse(value.slice(multiFile.length));
			if (
				typeof draft?.typescript === 'string' &&
				typeof draft.rust === 'string' &&
				(draft.selectedFile === 'index.ts' || draft.selectedFile === 'playground.rs')
			)
				return draft;
		} catch {
			// Earlier drafts are raw TypeScript, which may also start with the marker.
		}
	}
	return { typescript: value, selectedFile: 'index.ts' };
}

// A draft is separate from the saved version. Never replace a recovery copy written
// by another tab since this editor opened it.
export class Drafts {
	#memory = new Map<string, string>();
	#last = new Map<string, string | null>();

	read(id: string) {
		try {
			const value = localStorage.getItem(prefix + id);
			if (!this.#memory.has(id)) this.#last.set(id, value);
			return decode(this.#memory.get(id) ?? value);
		} catch {
			return decode(this.#memory.get(id));
		}
	}

	blanks() {
		const ids = new Set(this.#memory.keys());
		try {
			for (const key of Object.keys(localStorage)) {
				if (key.startsWith(prefix + 'blank:')) ids.add(key.slice(prefix.length));
			}
		} catch {
			// In private browsing, the in-memory drafts are still available.
		}
		return Array.from(ids)
			.filter((id) => id.startsWith('blank:'))
			.map((id) => {
				const draft = this.read(id);
				return {
					id: id.slice('blank:'.length),
					title:
						(draft?.typescript.trim() || draft?.rust?.trim())?.split('\n', 1)[0].slice(0, 60) ||
						'Untitled'
				};
			});
	}

	write(id: string, draft: Draft | null, stale = false) {
		const value =
			draft === null
				? null
				: draft.rust === undefined
					? draft.typescript
					: multiFile + JSON.stringify(draft);
		if (value === null) this.#memory.delete(id);
		else this.#memory.set(id, value);
		if (stale) return 'This snippet changed in another tab. Save a copy before leaving.';
		if (value === this.#last.get(id)) return '';
		const key = prefix + id;
		try {
			const current = localStorage.getItem(key);
			if (current !== this.#last.get(id) && current !== value) {
				return 'Another tab changed this draft. Save a copy before leaving.';
			}
			if (value === null) localStorage.removeItem(key);
			else localStorage.setItem(key, value);
			this.#last.set(id, value);
			return '';
		} catch {
			return 'Draft recovery unavailable. Copy your code before leaving.';
		}
	}
}
