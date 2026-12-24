import { error } from '@sveltejs/kit';
import type { LayoutLoad } from './$types';
import { articles } from './catalog';

export const load: LayoutLoad = async ({ route, url }) => {
	const index = articles.findIndex((article) => article.route === route.id);
	if (index === -1) error(404, 'Documentation page not found');
	const query = url.searchParams.get('q')?.trim();
	return {
		article: articles[index],
		previous: articles[index - 1],
		next: articles[index + 1],
		query,
		results: query ? (await import('./search')).search(query) : []
	};
};
