<script lang="ts" module>
	import { Pause, Play } from '@lucide/svelte';
	import { Button } from '#lib/ui/components/button';
	import type { ParticleExample } from './particles/example.svelte';
	import ParticleSource from './particles/source.svelte';

	const iconClass = 'mr-1 inline-block size-[1.05em] fill-current align-[-0.15em]';
</script>

<script lang="ts">
	let { desktop, example }: { desktop: boolean; example: ParticleExample } = $props();
</script>

<section
	id="how"
	data-lesson
	aria-labelledby="how-title"
	class="bg-paper lg:col-start-1 lg:row-start-3 lg:snap-start"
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
				<h2 id="how-title" class="cover-heading">Why use Rustier?</h2>
				<div class="mt-6 space-y-4 text-intro text-pretty lg:max-w-[21em]">
					<p>The main reason is performance or access to existing Rust libraries.</p>
					<p>
						Heavy calculations, image processing, audio processing, parsing large files, and other
						CPU-intensive operations can be difficult to implement efficiently in JavaScript.
					</p>
					<p>
						<span class="hidden lg:inline">
							<svg aria-hidden="true" viewBox="0 0 32 32" class={iconClass}>
								<path
									d="M5 3Q4.8 1.4 6.2 2.4L27 17Q28.3 18 26.6 18.2L18 19L23 27.5L18.6 30L13.6 21.3L7.8 27.5Q6.6 28.7 6.5 27Z"
								/>
							</svg>Move your pointer over this text.
						</span>
						<span class="lg:hidden">
							<svg aria-hidden="true" viewBox="0 0 32 32" class={iconClass}>
								<path
									d="M11 18V5C11 1 16 1 16 5V13Q19 11 21 14Q24 13 25 16C30 16 28 24 25 30H13L4 19C1 15 6 13 11 18Z"
								/>
							</svg>Touch this text with your finger.
						</span>
						Rust updates the 100,000 particles’ positions each frame and draws them on the canvas.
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
</section>
{#if !desktop}
	<div class="terminal-screen initial-editor max-lg:h-[clamp(20rem,86svh,40rem)] lg:row-start-3">
		<ParticleSource {example} />
	</div>
{/if}
