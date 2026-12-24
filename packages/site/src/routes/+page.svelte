<script lang="ts" module>
	import { ArrowDownRight, ArrowUpRight, BookOpen, SquareTerminal } from '@lucide/svelte';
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
	import Documentation from './(components)/documentation.svelte';
	import { phase } from './(components)/projection';

	const pluginLinkClass =
		'inline-flex items-center gap-1 align-bottom underline decoration-signal decoration-2 underline-offset-4 hover:decoration-current focus-visible:outline-print';
</script>

<script lang="ts">
	const desktop = new MediaQuery('(min-width: 64rem)');
	const example = new ParticleExample();
	let address = $state(addressSource);
	let active = $state(0);
	let positioned = $state(false);
	const sticky = $derived(desktop.current && positioned);
	let hardwareVisible = $state(false);
	let performanceActive = $state(false);
	const navLinkClass = $derived([
		'rounded-full border-0 px-2 font-grotesk font-medium hover:bg-transparent hover:text-signal focus-visible:text-signal active:text-signal sm:px-4',
		desktop.current && performanceActive && 'bg-paper/65 backdrop-blur-md hover:bg-paper/65'
	]);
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
		let target = 0;
		let current = 0;
		let last = 0;
		let dirty = false;
		function measure() {
			const height = window.innerHeight;
			const center = height / 2;
			active = sections.filter((section) => section.getBoundingClientRect().top <= center).length;
			const bounds = performanceSection.getBoundingClientRect();
			hardwareVisible = bounds.bottom > 0;
			performanceActive = bounds.top <= center && bounds.bottom > center;
			const entering = (top: number) => Math.max(0, Math.min(1, 1 - top / height));
			const position = entering(first.getBoundingClientRect().top) + entering(bounds.top);
			target = prefersReducedMotion.current ? Math.round(position) : position;
		}
		function update(now: number) {
			frame = 0;
			if (dirty) {
				measure();
				dirty = false;
			}
			// Follow gradual scrolling closely, but give a sudden full-section
			// jump at least 300ms of travel. Ease out near the target.
			const elapsed = Math.max(0, Math.min(now - last, 50));
			last = now;
			const step = (target - current) * (1 - Math.exp(-elapsed / 45));
			const limit = elapsed / 300;
			current += Math.max(-limit, Math.min(limit, step));
			if (prefersReducedMotion.current || Math.abs(target - current) < 0.001) {
				current = target;
			} else {
				frame = requestAnimationFrame(update);
			}
			progress = current;
		}
		function schedule() {
			dirty = true;
			if (frame) return;
			last = performance.now();
			frame = requestAnimationFrame(update);
		}
		const observer = new ResizeObserver(schedule);
		observer.observe(node);
		window.addEventListener('scroll', schedule, { passive: true });
		window.addEventListener('resize', schedule);
		measure();
		progress = current = target;
		positioned = true;
		return () => {
			positioned = false;
			observer.disconnect();
			window.removeEventListener('scroll', schedule);
			window.removeEventListener('resize', schedule);
			cancelAnimationFrame(frame);
		};
	}
</script>

<svelte:head>
	<title>Rustier JavaScript</title>
	<link
		rel="preload"
		href="/fonts/eb-garamond-latin-600-normal.woff2"
		as="font"
		type="font/woff2"
		crossorigin="anonymous"
	/>
	<link
		rel="preload"
		href="/fonts/iosevka-latin-400-normal.woff2"
		as="font"
		type="font/woff2"
		crossorigin="anonymous"
	/>
	<meta
		name="description"
		content="Write Rust directly in JavaScript. Build WebAssembly with Vite or a native Node.js addon with tsdown. Try an expression in the Rustier playground."
	/>
</svelte:head>

<main
	id="home"
	class="relative overflow-clip bg-paper font-grotesk text-print [color-scheme:light] selection:bg-signal selection:text-key"
>
	<CoverHeader>
		{#snippet navigation()}
			<nav
				aria-label="Main navigation"
				class="pointer-events-auto ml-auto flex items-center sm:mr-3 sm:gap-1"
			>
				<Button href={resolve('/docs')} variant="ghost" class={navLinkClass}>
					<BookOpen class="size-4" aria-hidden="true" />Docs
				</Button>
				<Button href={resolve('/playground/[[slug]]', {})} variant="ghost" class={navLinkClass}>
					<SquareTerminal class="size-4" aria-hidden="true" />Playground
				</Button>
			</nav>
		{/snippet}
	</CoverHeader>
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
				<h1 class="cover-title">
					<span class="block">Rustier</span> JavaScript
				</h1>
				<div class="cover-copy">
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
		<!-- Until the scroll position is known, each section owns its editor.
		     A URL fragment isn't available to the server. -->
		<FirstExample bind:address desktop={sticky} />
		<HowItWorks {example} desktop={sticky} />
		<Install desktop={sticky}>
			{#snippet children(config)}
				<div
					class={[
						'col-start-2 row-start-1 hidden h-dvh w-full items-center lg:flex',
						positioned && 'sticky top-0 row-span-5'
					]}
				>
					<Terminal
						{example}
						bind:address
						particles={active === 2}
						config={active === 3 ? config : undefined}
						progress={desktop.current ? Math.min(1, progress) * (1 - phase(finale, 0, 0.28)) : 0}
						{burst}
						{hardwareVisible}
						center={phase(finale, 0, 0.64)}
						desktop={desktop.current}
					/>
				</div>
			{/snippet}
		</Install>
		<Performance reveal={sticky ? phase(finale, 0.59, 0.92) : 1} />
	</div>
	<Documentation />
</main>
