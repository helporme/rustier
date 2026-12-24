<script lang="ts">
	import { ArrowLeft } from '@lucide/svelte';
	import { page } from '$app/state';
	import { resolve } from '$app/paths';
	import CoverHeader from './(components)/cover-header.svelte';
	import InspirationCredit from './(components)/inspiration-credit.svelte';
	import computer from '#lib/assets/terminal-front.webp';

	const message = $derived(
		page.error?.message === 'Not Found'
			? 'Page not found'
			: page.error?.message || 'Something went wrong'
	);
</script>

<svelte:head>
	<title>{page.status} · {message} · Rustier</title>
</svelte:head>

<div
	class="flex min-h-dvh flex-col overflow-clip bg-black font-grotesk text-[white] [color-scheme:dark]"
>
	<div class="h-toolbar [--color-key:white] [--color-print:white]">
		<CoverHeader />
	</div>
	<main class="isolate flex flex-1 flex-col items-center justify-center py-2 text-center">
		<h1
			class="-mb-[.17em] max-w-[94vw] font-display text-[min(15vw,20svh,14rem)] leading-[.92] font-semibold tracking-[-.03em] text-balance wrap-anywhere"
		>
			{message}
		</h1>
		<div class="relative w-[min(66vw,39svh,26rem)]">
			<div
				class="absolute -inset-x-[75%] -inset-y-[45%] -z-10 bg-radial from-paper/30 via-paper/10 to-transparent to-70%"
			></div>
			<img src={computer} alt="" width="820" height="1160" class="w-full" />
			<p
				class="absolute inset-x-0 top-[33%] -translate-y-1/2 font-code text-[min(12vw,7svh,5rem)] leading-none tracking-wider"
			>
				{page.status}
			</p>
		</div>
		<a href={resolve('/')} class="mt-6 inline-flex min-h-11 items-center gap-2 hover:text-signal">
			<ArrowLeft class="size-4" aria-hidden="true" /> Back to home
		</a>
	</main>
	<footer class="px-4 py-5 text-center text-sm text-paper/65">
		<InspirationCredit />
	</footer>
</div>
