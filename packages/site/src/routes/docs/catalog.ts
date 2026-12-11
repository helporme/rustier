import type { RouteId } from '$app/types';
import type { PageData } from '@mdsvex/plugin-page-data';
import type { TocData } from '@mdsvex/plugin-toc';

type DocRoute = Extract<RouteId, '/docs' | `/docs/${string}`>;
interface DocumentData {
	metadata?: { order?: number };
	plugin_data: { page: PageData; toc?: TocData };
}
const documents = import.meta.glob<DocumentData>('./**/+page.svx', { eager: true, query: '?data' });
const pages = Object.entries(documents)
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

function landing(route: DocRoute) {
	const page = pages.find((item) => item.route === route);
	if (!page) throw new Error(`Missing documentation landing page: ${route}`);
	return page;
}

export const home = landing('/docs');
export const sections = (
	['/docs/tutorials', '/docs/how-to', '/docs/reference', '/docs/explanation'] as const
).map((route) => ({
	overview: landing(route),
	pages: pages.filter((item) => item.route.startsWith(`${route}/`))
}));
export const articles = [home, ...sections.flatMap(({ overview, pages }) => [overview, ...pages])];

export type Article = (typeof articles)[number];
