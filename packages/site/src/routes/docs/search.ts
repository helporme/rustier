import MiniSearch from 'minisearch';
import type { DocumentText } from 'mdsvex';
import { articles, type Article } from './catalog';

interface Topic {
	id: string;
	route: Article['route'];
	fragment?: string;
	title: string;
	context?: string;
}

// This module (including the plain text) is loaded only when the palette is opened.
const documents = import.meta.glob<DocumentText>('./**/+page.svx', {
	query: '?text',
	import: 'default',
	eager: true
});
const topics = new Map<string, Topic>();
const index = new MiniSearch({
	fields: ['title', 'body'],
	searchOptions: {
		boost: { title: 5 },
		prefix: true,
		fuzzy: (term) => (term.length > 3 ? 0.2 : false)
	}
});
const pages = articles.map(({ route, title }) => {
	const page = { id: route, route, title };
	const document = documents[`.${route.slice('/docs'.length)}/+page.svx`];
	for (const section of document.sections) {
		const topic: Topic =
			section.depth > 1 && section.id
				? {
						id: `${route}#${section.id}`,
						route,
						fragment: `#${section.id}`,
						title: section.heading,
						context: title
					}
				: page;
		if (!section.depth) continue;
		topics.set(topic.id, topic);
		index.add({ id: topic.id, title: topic.title, body: section.text });
	}
	return page;
});

export function search(query: string): Topic[] {
	const term = query.trim();
	return term ? index.search(term).map((hit) => topics.get(hit.id)!) : pages;
}
