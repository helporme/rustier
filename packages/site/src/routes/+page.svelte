<script lang="ts" module>
	import { ArrowDownRight, ArrowUpRight } from '@lucide/svelte';
	import { resolve } from '$app/paths';
	import { ViteIcon, TsdownIcon } from '#lib/ui/components/icons';
	import { Button } from '#lib/ui/components/button';
	import { MediaQuery } from 'svelte/reactivity';
	import { prefersReducedMotion } from 'svelte/motion';
	import CoverHeader from './(components)/cover-header.svelte';
	import { linkClass, linkRow } from './(components)/cover-links';
	import FirstExample from './(components)/first-example.svelte';
	import { addressSource } from './(components)/address-source.svelte';
	import Install from './(components)/install.svelte';
	import HowItWorks from './(components)/how-it-works.svelte';
	import { ParticleExample } from './(components)/particles/example.svelte';
	import Terminal from './(components)/terminal.svelte';
	import Performance from './(components)/performance.svelte';
	import { phase } from './(components)/projection';

	const pluginLinkClass =
		'inline-flex items-center gap-1 align-bottom underline decoration-signal decoration-2 underline-offset-4 hover:decoration-current focus-visible:outline-print';
</script>

<script lang="ts">
	const desktop = new MediaQuery('(min-width: 64rem)');
	const example = new ParticleExample();
	let address = $state(addressSource);
	let active = $state(0);
	let progress = $state(0);
	const finale = $derived(desktop.current ? Math.max(0, progress - 1) : 0);
	// Open the cabinet in transit, while the editor is folding back into the glass.
	const burst = $derived(Math.min(1, finale / 0.9));
	function observe(node: HTMLElement) {
		if (!desktop.current) return;
		const sections = Array.from(node.querySelectorAll('[data-lesson]'));
		const first = sections[0];
		const performanceSection = node.querySelector('#performance')!;
		let frame = 0;
		function update() {
			frame = 0;
			const height = window.innerHeight;
			const center = height / 2;
			active = sections.filter((section) => section.getBoundingClientRect().top <= center).length;
			const entering = (section: Element) =>
				Math.max(0, Math.min(1, 1 - section.getBoundingClientRect().top / height));
			const position = entering(first) + entering(performanceSection);
			progress = prefersReducedMotion.current ? Math.round(position) : position;
		}
		function schedule() {
			if (!frame) frame = requestAnimationFrame(update);
		}
		const observer = new ResizeObserver(schedule);
		observer.observe(node);
		window.addEventListener('scroll', schedule, { passive: true });
		window.addEventListener('resize', schedule);
		update();
		return () => {
			observer.disconnect();
			window.removeEventListener('scroll', schedule);
			window.removeEventListener('resize', schedule);
			cancelAnimationFrame(frame);
		};
	}
</script>

<svelte:head>
	<title>Rustier JavaScript</title>
	<meta
		name="description"
		content="Write Rust directly in JavaScript. Build WebAssembly with Vite or a native Node.js addon with tsdown. Try an expression in the Rustier playground."
	/>
</svelte:head>

<main
	id="home"
	class="relative overflow-clip bg-paper font-grotesk text-print [color-scheme:light] selection:bg-signal selection:text-key"
>
	<CoverHeader />
	<div
		class="mx-auto flex max-w-[86rem] flex-col lg:grid lg:w-[84%] lg:grid-cols-[43%_54%] lg:gap-x-[3%]"
		{@attach observe}
	>
		<div
			id="introduction"
			class="mx-auto flex w-full max-w-[37rem] flex-col gap-8 px-6 pt-6 pb-12 lg:contents"
		>
			<div
				class="flex w-full min-w-0 flex-col items-start lg:col-start-1 lg:row-start-1 lg:min-h-dvh lg:max-w-[34rem] lg:snap-start lg:justify-center lg:py-12"
			>
				<h1
					class="font-display text-cover font-semibold tracking-[-0.03em] max-lg:text-[min(19vw,5.5rem)]"
				>
					<span class="block">Rustier</span> JavaScript
				</h1>
				<div
					class="mt-7 space-y-3 text-intro text-pretty lg:mt-9 lg:max-w-[clamp(19em,31vw,20em)] lg:text-wrap"
				>
					<p>
						Rustier is a build-time tool that lets you write Rust code alongside JavaScript, giving
						you access to any Rust crate and <span class="lg:whitespace-nowrap"
							>exceptional performance.</span
						>
					</p>
					<p>
						Use it as a <a href="https://vite.dev/" class={pluginLinkClass}><ViteIcon />Vite</a> or
						<a href="https://tsdown.dev/" class={pluginLinkClass}><TsdownIcon />tsdown</a> plugin, targeting
						WASM or native Node.js addons.
					</p>
				</div>
				<div class={[linkRow, 'mt-6 lg:mt-9']}>
					<Button
						href={resolve('/docs')}
						variant="ghost"
						class={[linkClass, 'bg-key text-paper hover:bg-key/85']}
					>
						Getting started <ArrowDownRight class="size-[1.25em]" aria-hidden="true" />
					</Button>
					<Button
						href={resolve('/playground/[[slug]]', {})}
						variant="ghost"
						class={[linkClass, 'bg-signal text-key hover:bg-signal']}
					>
						Playground <ArrowUpRight class="size-[1.25em]" aria-hidden="true" />
					</Button>
				</div>
			</div>
		</div>
		<FirstExample bind:address desktop={desktop.current} />
		<HowItWorks {example} desktop={desktop.current} />
		<Install desktop={desktop.current}>
			{#snippet children(config)}
				<div
					class="sticky top-0 col-start-2 row-span-5 row-start-1 hidden h-dvh w-full items-center lg:flex"
				>
					<Terminal
						{example}
						bind:address
						particles={active === 2}
						config={active === 3 ? config : undefined}
						progress={desktop.current ? Math.min(1, progress) * (1 - phase(finale, 0, 0.28)) : 0}
						{burst}
						center={phase(finale, 0, 0.64)}
						desktop={desktop.current}
					/>
				</div>
			{/snippet}
		</Install>
		<Performance reveal={desktop.current ? phase(finale, 0.59, 0.92) : 1} />
	</div>
</main>
