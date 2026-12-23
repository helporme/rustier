import { page_data } from '@mdsvex/plugin-page-data';
import { toc } from '@mdsvex/plugin-toc';
import { anchors } from '@mdsvex/plugin-anchors';
import { code_blocks } from '@mdsvex/plugin-code-blocks';
import { mdsvex } from 'mdsvex';
import tailwindcss from '@tailwindcss/vite';
import adapter from '@sveltejs/adapter-node';
import { sveltekit } from '@sveltejs/kit/vite';
import { fileURLToPath } from 'node:url';
import { defineConfig } from 'vite';
import rustier from 'rustier/vite';

const browser = {
	crates: {
		'rustier-site': { path: '.' },
		playground: { path: 'src/routes/(components)/particles' }
	}
};

export default defineConfig({
	envDir: fileURLToPath(new URL('../../', import.meta.url)),
	plugins: [
		mdsvex({
			heading_ids: true,
			components: new URL('./src/routes/docs/(components)/markdown.ts', import.meta.url),
			links: { base: { import: 'resolve', from: '$app/paths' } },
			plugins: [code_blocks(), anchors(), toc({ max_depth: 2 }), page_data()]
		}),
		tailwindcss(),
		sveltekit({
			extensions: ['.svelte', '.svx'],
			compilerOptions: {
				// Force runes mode for the project, except for libraries. Can be removed in svelte 6.
				runes: ({ filename }) =>
					filename.split(/[/\\]/).includes('node_modules') ? undefined : true,
				experimental: { async: true }
			},

			adapter: adapter(),
			experimental: { remoteFunctions: true }
		}),
		rustier({ browser })
	],
	ssr: {
		noExternal: [/.*/]
	},
	optimizeDeps: {
		include: ['typescript']
	},
	build: {
		cssTarget: ['chrome123', 'edge123', 'firefox120', 'safari17.5', 'ios17.5']
	},
	worker: {
		plugins: () => [rustier({ browser })],
		format: 'es'
	}
});
