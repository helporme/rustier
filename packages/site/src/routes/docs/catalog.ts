import type { RouteId } from '$app/types';
import type { PageData } from '@mdsvex/plugin-page-data';
import type { TocData } from '@mdsvex/plugin-toc';

type DocRoute = Extract<RouteId, '/docs' | `/docs/${string}`>;
interface DocumentData {
	metadata?: { order?: number };
	plugin_data: { page: PageData; toc?: TocData };
}
const documents = import.meta.glob<DocumentData>('./**/+page.svx', { eager: true, query: '?data' });
export const category = 'Introduction';
export const articles = Object.entries(documents)
	.map(([file, { metadata, plugin_data }]) => {
		const route = ('/docs' + file.slice(1, -'/+page.svx'.length)) as DocRoute;
		const title = plugin_data.page.title;
		if (!title) throw new Error(`Missing document heading in ${file}`);
		return {
			route,
			title,
			description: plugin_data.page.excerpt,
			headings: plugin_data.toc?.headings ?? [],
			order: metadata?.order ?? 0
		};
	})
	.sort((a, b) => a.order - b.order);

export type Article = (typeof articles)[number];
export const quickStarts = articles.filter(({ route }) => route.startsWith('/docs/quick-start/'));
export const topics = articles.filter((article) => !quickStarts.includes(article));
