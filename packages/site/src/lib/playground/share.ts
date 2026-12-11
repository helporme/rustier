import type { BuildInput } from './compilation/schema';

export const MAX_SHARE_URL_LENGTH = 8_000;
const MAX_SOURCE_BYTES = 256 * 1024;
export const MAX_TITLE_LENGTH = 100;

export type PlaygroundFile = 'index.ts' | 'playground.rs';

export type SharedSource = BuildInput & {
	title: string;
	initialFile?: PlaygroundFile;
};

export type SharedSnippet = {
	code: string;
	source: SharedSource;
};

export function sharedId(code: string) {
	return `shared:${code}`;
}

export function slugify(title: string) {
	return (
		title
			.normalize('NFKD')
			.replace(/\p{M}/gu, '')
			.toLowerCase()
			.replace(/[^a-z0-9]+/g, '-')
			.replace(/^-|-$/g, '') || 'shared-snippet'
	);
}

export function isSharedSource(source: unknown): source is SharedSource {
	return (
		typeof source === 'object' &&
		source !== null &&
		'title' in source &&
		typeof source.title === 'string' &&
		source.title.trim().length > 0 &&
		source.title.length <= MAX_TITLE_LENGTH &&
		'typescript' in source &&
		typeof source.typescript === 'string' &&
		(!('rust' in source) || source.rust === undefined || typeof source.rust === 'string') &&
		(!('initialFile' in source) ||
			source.initialFile === undefined ||
			source.initialFile === 'index.ts' ||
			(source.initialFile === 'playground.rs' &&
				'rust' in source &&
				typeof source.rust === 'string')) &&
		new TextEncoder().encode(JSON.stringify(source)).length <= MAX_SOURCE_BYTES
	);
}

async function readLimited(stream: ReadableStream<Uint8Array>, limit: number) {
	const reader = stream.getReader();
	const chunks: Uint8Array[] = [];
	let length = 0;
	try {
		while (true) {
			const { done, value } = await reader.read();
			if (done) break;
			length += value.length;
			if (length > limit) throw new Error('Shared code is too large.');
			chunks.push(value);
		}
	} finally {
		await reader.cancel();
		reader.releaseLock();
	}
	const bytes = new Uint8Array(length);
	let offset = 0;
	for (const chunk of chunks) {
		bytes.set(chunk, offset);
		offset += chunk.length;
	}
	return bytes;
}

export async function createShareUrl(playgroundUrl: URL, source: SharedSource) {
	const bytes = new TextEncoder().encode(JSON.stringify(source));
	if (bytes.length > MAX_SOURCE_BYTES) throw new Error('Shared code is too large.');
	if (!isSharedSource(source)) throw new Error('Enter a title of up to 100 characters.');
	const compressed = await readLimited(
		new Blob([bytes]).stream().pipeThrough(new CompressionStream('gzip')),
		MAX_SHARE_URL_LENGTH
	);
	const encoded = btoa(String.fromCharCode(...compressed))
		.replaceAll('+', '-')
		.replaceAll('/', '_')
		.replace(/=+$/, '');
	const url = new URL(playgroundUrl);
	url.pathname = `${url.pathname.replace(/\/$/, '')}/${slugify(source.title)}`;
	url.searchParams.delete('inspect');
	url.searchParams.set('code', `v2.${encoded}`);
	if (url.href.length > MAX_SHARE_URL_LENGTH) {
		throw new Error('Share link exceeds the 8 KB limit. Try shortening the code.');
	}
	return url.href;
}

export async function decodeSharedSource(code: string): Promise<SharedSource> {
	if (code.startsWith('v1.')) {
		throw new Error(
			'This snippet uses the original Rustier API. Create a new inline TypeScript snippet.'
		);
	}
	if (code.length > MAX_SHARE_URL_LENGTH || !/^v2\.[A-Za-z0-9_-]+$/.test(code)) {
		throw new Error('Invalid share link.');
	}
	const bytes = Uint8Array.from(
		atob(code.slice(3).replaceAll('-', '+').replaceAll('_', '/')),
		(character) => character.charCodeAt(0)
	);
	const decoded = await readLimited(
		new Blob([bytes]).stream().pipeThrough(new DecompressionStream('gzip')),
		MAX_SOURCE_BYTES
	);
	const source = JSON.parse(new TextDecoder('utf-8', { fatal: true }).decode(decoded));
	if (!isSharedSource(source)) {
		throw new Error('Invalid shared code.');
	}
	const { title, typescript, rust, initialFile } = source;
	return { title, typescript, rust, initialFile };
}
