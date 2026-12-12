import type { PageLoad } from './$types';
import { error } from '@sveltejs/kit';
import { decodeSharedSource } from '#lib/playground/share';
import { examples } from '../(components)/examples/examples';

export const load: PageLoad = async ({ url, params }) => {
	const code = url.searchParams.get('code');
	if (code === null) {
		const local = url.searchParams.get('local');
		const blank = url.searchParams.get('blank');
		if (local || blank) {
			return { selection: { example: '', shared: null, local, blank }, shareError: '' };
		}
		const example = params.slug
			? examples.find((example) => example.id === params.slug)
			: examples[0];
		if (!example) error(404, 'Example not found');
		return { selection: { example: example.id, shared: null }, shareError: '' };
	}
	try {
		const source = await decodeSharedSource(code);
		return {
			selection: { example: examples[0].id, shared: { code, source } },
			shareError: ''
		};
	} catch {
		return {
			selection: { example: examples[0].id, shared: null },
			shareError: code.startsWith('v1.')
				? 'This snippet uses the original Rustier API. Create a new inline TypeScript snippet.'
				: 'Could not open this share link. It may be invalid or too large.'
		};
	}
};
