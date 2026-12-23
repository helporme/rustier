<script lang="ts" module>
	import { Pause, Play } from '@lucide/svelte';
	import { Button } from '#lib/ui/components/button';
	import type { ParticleExample } from './particles/example.svelte';
	import ParticleSource from './particles/source.svelte';
</script>

<script lang="ts">
	let { desktop, example }: { desktop: boolean; example: ParticleExample } = $props();
</script>

<section
	id="how"
	data-lesson
	aria-labelledby="how-title"
	class="bg-paper max-lg:pb-12 lg:col-start-1 lg:row-start-3 lg:snap-start"
>
	<div
		class={[
			'relative flex items-center pt-12 pb-6 lg:min-h-dvh lg:py-16',
			example.enabled && 'touch-pan-y select-none'
		]}
		{@attach example.mount}
	>
		<canvas
			class="pointer-events-none absolute inset-y-0 h-full w-full lg:left-[calc(min(42vw,43rem)-50vw)] lg:w-[50vw]"
			aria-hidden="true"
		></canvas>
		<div class="@container mx-auto w-[calc(100%-3rem)] max-w-[34rem] lg:ml-0 lg:w-full">
			<div data-type>
				<h2 id="how-title" class="cover-heading">Why I need it?</h2>
				<div class="mt-6 space-y-4 text-intro text-pretty lg:max-w-[21em]">
					<p>The main reason is performance or access to existing Rust libraries.</p>
					<p>
						Heavy calculations, image processing, audio processing, parsing large files and other
						CPU-intensive operations are next to impossible efficently implement in JavaScript.
					</p>
					<p>
						Try moving your pointer over this text. Rust updates the 100,000 particles’ positions
						each frame and draws it on the canvas.
					</p>
				</div>
			</div>
			<div class="relative mt-6 flex flex-wrap items-center gap-3 max-[420px]:[&>*]:grow">
				<Button
					variant="ghost"
					onclick={example.toggle}
					class="cursor-pointer rounded-full border-print/30 bg-paper px-4 font-grotesk font-medium text-key hover:bg-editor-paper focus-visible:outline-print"
				>
					{#if example.enabled}
						<Pause class="size-4 fill-current" aria-hidden="true" />Disable particles
					{:else}
						<Play class="size-4 fill-current" aria-hidden="true" />Enable particles
					{/if}
				</Button>
			</div>
		</div>
	</div>
	{#if !desktop}
		<div
			class="terminal-screen mx-auto flex h-[clamp(20rem,86svh,40rem)] w-[calc(100%-3rem)] max-w-[34rem] flex-col cover-panel text-code lg:hidden"
			style:--text-code="var(--text-base)"
			style:--text-code--line-height="1.55"
		>
			<ParticleSource {example} />
		</div>
	{/if}
</section>
