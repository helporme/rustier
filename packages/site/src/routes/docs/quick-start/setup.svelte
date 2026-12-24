<script lang="ts" module>
	import InstallBlock from '../../(components)/install-block.svelte';
	import { bundlers } from '../../(components)/bundlers';
	import astro from '../../../../../../examples/astro/astro.config.mjs?raw';
	import nuxt from '../../../../../../examples/nuxt/nuxt.config.ts?raw';
	import solid from '../../../../../../examples/solid/vite.config.ts?raw';
	import solidStart from '../../../../../../examples/solidstart/vite.config.ts?raw';
	import svelteKit from '../../../../../../examples/sveltekit/vite.config.ts?raw';
	import library from '../../../../../../examples/library/tsdown.config.ts?raw';
	import cli from '../../../../../../examples/cli/tsdown.config.ts?raw';

	const configs = {
		vite: bundlers[0],
		astro: { file: 'astro.config.mjs', code: astro },
		nuxt: { file: 'nuxt.config.ts', code: nuxt },
		solid: { file: 'vite.config.ts', code: solid },
		solidstart: { file: 'vite.config.ts', code: solidStart },
		sveltekit: { file: 'vite.config.ts', code: svelteKit },
		library: { file: 'tsdown.config.ts', code: library },
		cli: { file: 'tsdown.config.ts', code: cli }
	};
</script>

<script lang="ts">
	let { project }: { project: keyof typeof configs } = $props();
	const config = $derived(configs[project]);
</script>

<InstallBlock />
<p>Add <code>rustier()</code> to your existing plugins. Keep your other project settings.</p>
<InstallBlock {config} />
