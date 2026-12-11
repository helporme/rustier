import { error } from '@sveltejs/kit';
import type { LayoutLoad } from './$types';
import { articles } from './catalog';

export const load: LayoutLoad = ({ route }) => {
	const index = articles.findIndex((article) => article.route === route.id);
	if (index === -1) error(404, 'Documentation page not found');
	return { article: articles[index], previous: articles[index - 1], next: articles[index + 1] };
};
