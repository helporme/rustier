<script lang="ts">
	import crab from '#lib/assets/dock-crab.svg';
	import { page } from '$app/state';
	import { resolve } from '$app/paths';
	import { Button } from '#lib/ui/components/button';
	import CargoBreak from './(components)/cargo-break/cargo-break.svelte';
	import SiteHeader from './(components)/site-header.svelte';

	const missing = $derived(page.status === 404);
	const title = $derived(missing ? 'Page not found' : 'Something went wrong');
</script>

<svelte:head>
	<title>{title} · Rustier</title>
</svelte:head>

{#if missing}
	<CargoBreak />
{:else}
	<div class="flex min-h-dvh flex-col bg-rust-surface text-on-ink-surface">
		<SiteHeader />
		<main class="mx-auto w-full max-w-screen-md px-6 py-18">
			<img src={crab} alt="" class="mb-6 h-12" />
			<p class="font-code text-lg text-on-rust-surface">Error {page.status}</p>
			<h1 class="mt-3 font-brand text-5xl leading-none tracking-tight">{title}</h1>
			<p class="mt-5 max-w-prose text-lg leading-relaxed">
				Rustier couldn’t load this page. Try again or choose a link below.
			</p>
			<div class="mt-7 flex flex-wrap gap-3">
				<Button href={resolve('/')} size="lg">Back to home</Button>
				<Button href={resolve('/docs')} size="lg" variant="outline">Read the docs</Button>
			</div>
		</main>
	</div>
{/if}
