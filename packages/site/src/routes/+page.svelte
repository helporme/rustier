<script lang="ts" module>
	import { ArrowDownRight, ArrowUpRight } from '@lucide/svelte';
	import { resolve } from '$app/paths';
	import { ViteIcon, TsdownIcon } from '#lib/ui/components/icons';
	import { Button } from '#lib/ui/components/button';
	import { MediaQuery } from 'svelte/reactivity';
	import { prefersReducedMotion } from 'svelte/motion';
	import { createExamples, createIntro } from './(components)/lessons.svelte';
	import CoverHeader from './(components)/cover-header.svelte';
	import Install from './(components)/install.svelte';
	import SimpleUsage from './(components)/simple-usage.svelte';
	import Terminal from './(components)/terminal.svelte';

	const pluginLinkClass =
		'inline-flex items-center gap-1 align-bottom underline decoration-signal decoration-2 underline-offset-4 hover:decoration-current focus-visible:outline-print';
	const linkClass =
		'h-12 justify-between gap-2 rounded-full border-0 px-2 min-[350px]:px-3 sm:px-4 max-[376px]:text-sm max-[376px]:gap-1 sm:max-md:landscape:px-3 sm:max-md:landscape:text-sm font-grotesk text-action font-medium tracking-[-0.04em] hover:brightness-110 active:brightness-90 focus-visible:outline-print lg:h-14 lg:px-6';
</script>

<script lang="ts">
	const desktop = new MediaQuery('(min-width: 64rem)');
	const intro = createIntro();
	const examples = createExamples();
	let active = $state(0);
	let progress = $state(0);
	const installing = $derived(desktop.current && active > examples.length);
	function observe(node: HTMLElement) {
		if (!desktop.current) return;
		const sections = Array.from(node.querySelectorAll('[data-lesson]'));
		const first = sections[0];
		let frame = 0;
		let tween = 0;
		let target = 0;
		let last = 0;
		let position = 0;
		// Smooth coarse wheel steps without taking control of page scrolling.
		function advance(now: number) {
			const elapsed = Math.max(0, now - last);
			last = now;
			const delta = target - position;
			const distance = Math.min(elapsed / 360, Math.abs(delta) * (1 - Math.exp(-elapsed / 48)));
			position = Math.abs(delta) < 0.001 ? target : position + Math.sign(delta) * distance;
			progress = position;
			tween = position === target ? 0 : requestAnimationFrame(advance);
		}
		let initial = true;
		function update() {
			frame = 0;
			const center = window.innerHeight / 2;
			active = sections.filter((section) => section.getBoundingClientRect().top <= center).length;
			const bounds = first.getBoundingClientRect();
			const t = Math.max(0, Math.min(1, 1 - bounds.top / window.innerHeight));
			target = t * t * (3 - 2 * t);
			if (initial || prefersReducedMotion.current) {
				initial = false;
				progress = position = target;
			} else if (!tween && target !== position) {
				last = performance.now();
				tween = requestAnimationFrame(advance);
			}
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
			cancelAnimationFrame(tween);
		};
	}
</script>

<svelte:head>
	<title>Rustier JavaScript</title>
	<meta
		name="description"
		content="Write Rust in JavaScript and TypeScript. Build WebAssembly with Vite or a native Node.js addon with tsdown. Try an expression in the Rustier playground."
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
			class="contents lg:col-start-1 lg:row-start-1 lg:flex lg:min-h-dvh lg:snap-start lg:items-center lg:py-12"
		>
			<div
				class="mx-auto flex w-full max-w-[34rem] min-w-0 flex-col items-center px-10 text-center max-[360px]:px-7 max-lg:pb-16 lg:ml-0 lg:items-start lg:px-0 lg:text-left"
			>
				<h1
					class="font-display text-cover font-semibold tracking-[-0.03em] max-md:text-[clamp(3rem,min(18.5vw,8.5svh),5.5rem)] max-md:leading-[0.88]"
				>
					<span class="block">Rustier</span> JavaScript
				</h1>
				<div
					class="mt-7 max-w-[21em] space-y-3 text-intro tracking-[-0.012em] text-balance lg:mt-9 lg:max-w-[clamp(19em,31vw,20em)] lg:tracking-normal lg:text-wrap sm:max-lg:landscape:mt-4 sm:max-lg:landscape:space-y-2 sm:max-lg:landscape:text-base/snug"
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
				<div
					class="mt-4 inline-grid w-full max-w-[23em] grid-cols-2 gap-3 text-action sm:mt-5 lg:mt-9 sm:max-md:landscape:mt-3"
				>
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
		<div
			class="mx-auto w-[calc(100%-5rem)] max-w-[34rem] lg:col-start-1 lg:row-start-2 lg:ml-0 lg:w-full"
		>
			{#each examples as example, i (example.title)}
				<SimpleUsage {...example} index={i + 1} desktop={desktop.current} />
			{/each}
		</div>
		<div
			class:invisible={installing}
			class="order-first mt-5 mb-5 snap-start lg:sticky lg:top-0 lg:col-start-2 lg:row-span-3 lg:row-start-1 lg:m-0 lg:flex lg:h-dvh lg:snap-align-none lg:items-center"
		>
			<Terminal
				group={desktop.current ? examples[active - 1]?.group : undefined}
				lesson={(desktop.current && examples[active - 1]?.group.lesson) || intro}
				progress={desktop.current
					? prefersReducedMotion.current
						? Number(active > 0)
						: progress
					: 0}
				desktop={desktop.current && !prefersReducedMotion.current}
			/>
		</div>
		<Install active={installing} />
	</div>
</main>
