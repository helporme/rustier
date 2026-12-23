<script lang="ts" module>
	import { ArrowDownRight, ArrowUpRight } from '@lucide/svelte';
	import { resolve } from '$app/paths';
	import { Button } from '#lib/ui/components/button';
	import AddressSource from './address-source.svelte';
	import { linkClass, linkRow } from './cover-links';
</script>

<script lang="ts">
	let { address = $bindable(), desktop }: { address: string; desktop: boolean } = $props();
</script>

<section
	id="example"
	data-lesson
	aria-labelledby="example-title"
	class="flex flex-col justify-center max-lg:pb-12 lg:col-start-1 lg:row-start-2 lg:min-h-dvh lg:snap-start"
>
	<div
		class="@container mx-auto w-[calc(100%-3rem)] max-w-[34rem] pt-12 pb-6 lg:ml-0 lg:w-full lg:py-0"
	>
		<h2 id="example-title" class="cover-heading">What is Rustier?</h2>
		<div class="mt-5 space-y-5 text-intro text-pretty lg:leading-snug [&_code]:font-code">
			<p>Rustier is a JavaScript tool that allows you to call the Rust program from JavaScript.</p>
			<p>
				In contrast to other simillar tools, Rustier allows you to do so by <b
					>writing the Rust code alongside the JavaScript code</b
				>, without handwritten wrappers and complicated build scripts.
			</p>
			<p>
				Since Rustier integrates with the JavaScript build tools, it can analyze the Rust code at
				build time and generate the most efficent bindings possible across both boundaries, making
				it <b>extremely performant</b>.
			</p>
			<p>
				Look at the simple example of how Rustier works. Using <code>rs</code> template you can
				define inline Rust snippet and pass the values to it using <code>{'${...}'}</code>.
			</p>
		</div>
		<div class={[linkRow, 'mt-10']}>
			<Button
				variant="ghost"
				href={resolve('/docs/explanation/compilation')}
				class={[linkClass, 'bg-key text-paper hover:bg-key/85']}
			>
				More in docs <ArrowUpRight class="size-[1.25em]" aria-hidden="true" />
			</Button>
			<Button
				variant="ghost"
				href="#install"
				class={[linkClass, 'bg-signal text-key hover:bg-signal']}
			>
				Getting started <ArrowDownRight class="size-[1.25em]" aria-hidden="true" />
			</Button>
		</div>
	</div>
	{#if !desktop}
		<div
			class="terminal-screen mx-auto flex w-[calc(100%-3rem)] max-w-[34rem] flex-col cover-panel text-code lg:hidden"
			style:--text-code="var(--text-base)"
			style:--text-code--line-height="1.55"
		>
			<AddressSource bind:address />
		</div>
	{/if}
</section>
