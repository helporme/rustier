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
	class="flex flex-col justify-center lg:col-start-1 lg:row-start-2 lg:min-h-dvh lg:snap-start"
>
	<div
		class="@container mx-auto w-[calc(100%-3rem)] max-w-[34rem] pt-12 pb-6 lg:ml-0 lg:w-full lg:py-0"
	>
		<h2 id="example-title" class="cover-heading whitespace-nowrap">What is Rustier?</h2>
		<div class="mt-5 space-y-5 text-intro text-pretty lg:leading-snug [&_code]:font-code">
			<p>Rustier is a tool that lets you call Rust code directly from JavaScript.</p>
			<p>
				Unlike other tools, Rustier lets you <b>write Rust directly alongside JavaScript</b>
				without writing wrappers or complex build scripts.
			</p>
			<p>
				Because Rustier integrates with JavaScript build tools, it can analyze your Rust code at
				build time and generate optimized bindings between Rust and JavaScript, making it
				<b>extremely performant</b>.
			</p>
			<p>
				Here’s a simple example of how Rustier works. Use the <code>rs</code> template to write
				inline Rust and pass JavaScript values with <code>{'${...}'}</code>.
			</p>
		</div>
		<div class={[linkRow, 'mt-10']}>
			<Button
				variant="ghost"
				href={resolve('/docs')}
				class={[linkClass, 'bg-key text-paper hover:bg-key/85']}
			>
				More in docs <ArrowUpRight class="size-[1.25em]" aria-hidden="true" />
			</Button>
			<Button
				variant="ghost"
				href="#install"
				class={[linkClass, 'bg-signal text-key hover:bg-signal']}
			>
				Quick start <ArrowDownRight class="size-[1.25em]" aria-hidden="true" />
			</Button>
		</div>
	</div>
</section>
{#if !desktop}
	<div class="terminal-screen initial-editor lg:row-start-2">
		<AddressSource bind:address />
	</div>
{/if}
