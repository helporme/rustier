<script lang="ts" module>
	import { ArrowRight } from '@lucide/svelte';
	import { scrollY } from 'svelte/reactivity/window';
	import manual from '#lib/assets/manual.svg';
	import playground from '#lib/assets/playground.svg';
	import { resolve } from '$app/paths';
	import { GithubIcon, Logo } from '#lib/ui/components/icons';
	import { Button } from '#lib/ui/components/button';
	import { PlaygroundSnippet } from '#lib/ui/components/playground-snippet';
	import { examples } from './playground/(components)/examples/examples';
	import SiteHeader from './(components)/site-header.svelte';
	import Harbor from './(components)/harbor.svelte';
	import HowItWorks from './(components)/how-it-works.svelte';
	import UseCases from './(components)/use-cases.svelte';
	import Setup from './(components)/setup.svelte';
	import Questions from './(components)/questions.svelte';
</script>

<script lang="ts">
	const scrolled = $derived((scrollY.current ?? 0) > 0);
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
	class="bg-rust-surface text-on-ink-surface [--home-header:4.5rem] sm:[--home-header:5rem] [&>section]:scroll-mt-toolbar"
>
	<!-- Keep the header's space in the page constant as it shrinks. -->
	<div
		class={[
			'sticky top-0 z-30 bg-rust-surface motion-safe:transition-[height,margin-bottom] motion-safe:duration-200',
			scrolled
				? 'mb-[calc(var(--home-header)-var(--spacing-toolbar))] h-toolbar shadow-[0_1px_0_var(--color-ink-outline)]'
				: 'h-(--home-header)'
		]}
	>
		<SiteHeader prominent />
	</div>
	<div
		class="relative isolate flex min-h-[calc(100dvh-var(--home-header))] flex-col overflow-clip [--port:clamp(7.5rem,15.5svh,14rem)] md:[--port:clamp(9rem,24svh,16rem)] lg:[--port:clamp(9rem,26svh,18rem)]"
	>
		<div
			id="introduction"
			class="mx-auto grid w-[90%] max-w-6xl flex-1 items-center gap-6 pt-2 pb-[calc(var(--port)+0.5rem)] md:grid-cols-[0.93fr_1.07fr] md:gap-[4%] md:pt-5 md:pb-[calc(var(--port)+1.5rem)] lg:grid-cols-[1fr_1.06fr] lg:gap-[6%] lg:pt-10 lg:pb-[calc(var(--port)+3rem)]"
		>
			<div class="min-w-0 text-center md:text-left">
				<h1
					class="font-brand text-[clamp(4rem,17vw,5rem)] leading-[0.83] sm:max-md:text-[10.75vw] md:text-hero"
				>
					<span class="block text-rust sm:max-md:inline">Rustier</span> JavaScript
				</h1>
				<p
					class="mx-auto mt-4 max-w-[46ch] text-base leading-normal font-medium text-on-rust-surface sm:text-lg md:mx-0 lg:mt-7 lg:text-xl lg:leading-relaxed"
				>
					Write Rust inside JavaScript or TypeScript. Rustier compiles it as part of your Vite or
					tsdown build.
				</p>
				<div class="mt-4 inline-grid w-full max-w-[21rem] grid-cols-2 gap-3 lg:mt-8 lg:max-w-96">
					<Button href="#start" size="lg" class="px-1 max-lg:gap-1.5 max-lg:text-sm sm:px-2"
						>Getting started <ArrowRight class="size-4 shrink-0" aria-hidden="true" /></Button
					>
					<Button
						href={resolve('/playground/[[slug]]', {})}
						size="lg"
						variant="outline"
						class="px-1 max-lg:gap-1.5 max-lg:text-sm sm:px-2"
						><img src={playground} alt="" class="size-5 shrink-0" /> Playground</Button
					>
				</div>
			</div>
			<div
				class="mx-auto w-full max-w-xl min-w-0 rounded-lg shadow-sheet md:max-lg:[--text-code:0.875rem] md:max-lg:[--text-line-number--line-height:1.3125rem]"
			>
				<PlaygroundSnippet
					source={examples[0].typescript}
					filename="main.ts"
					transitionName="playground-source"
				/>
			</div>
		</div>
		<Harbor />
	</div>
	<HowItWorks />
	<UseCases />
	<Setup />
	<Questions />
	<footer class="border-t border-ink-outline">
		<div
			class="mx-auto flex w-[90%] max-w-6xl flex-wrap items-center gap-4 py-8 text-ui font-bold sm:gap-7"
		>
			<a
				href="#home"
				aria-label="Rustier home"
				class="mr-auto flex items-center gap-2 font-brand text-wordmark font-normal"
			>
				<Logo class="size-7" aria-hidden="true" />Rustier
			</a>
			<a class="flex items-center gap-2 hover:text-rust" href={resolve('/docs')}
				><img src={manual} alt="" class="h-5 w-6 shrink-0" />Docs</a
			>
			<a
				class="flex items-center gap-2 hover:text-rust"
				href="https://github.com/helporme/rustier"
				aria-label="GitHub"
				title="GitHub"
				><GithubIcon class="size-[1.125rem]" aria-hidden="true" /><span class="hidden sm:inline"
					>GitHub</span
				></a
			>
		</div>
	</footer>
</main>
