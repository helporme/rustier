<script lang="ts" module>
	import { Plus } from '@lucide/svelte';
	import { CrabGame } from './crab-game.svelte';
	import FooterCrab from './footer-crab.svelte';
	const questions = [
		[
			'Do my users need Rust installed?',
			'Only the machine compiling the expressions needs Rust. Ship the generated JavaScript with its Wasm file or the matching native binary.'
		],
		[
			'Can I use a local crate?',
			'Yes. Set the dependency’s path to the folder containing its Cargo.toml, relative to your project root. Local crates are available in your own build. The hosted playground uses a fixed set of dependencies.'
		],
		[
			'Can I pass different values on each call?',
			'Yes. The expressions compile ahead of time, while interpolated values come from JavaScript on each call. Changing the Rust source requires a rebuild.'
		]
	];
</script>

<script lang="ts">
	const game = new CrabGame();
</script>

<section id="faq" class="overflow-x-clip" class:select-none={game.phase === 'held'}>
	<div
		style:--crab-space="{game.clearance}px"
		class="relative mx-auto grid w-[90%] max-w-6xl items-start gap-8 pt-20 pb-[max(6rem,var(--crab-space))] motion-safe:transition-[padding-bottom] motion-safe:duration-300 motion-safe:ease-out sm:pb-[max(7rem,var(--crab-space))] md:grid-cols-[1fr_2fr] lg:pt-24"
	>
		<FooterCrab {game} />
		<div>
			{#each questions as [question, answer] (question)}
				<details class="group border-b border-ink-outline">
					<summary
						class="flex cursor-pointer list-none items-center justify-between gap-6 py-5 text-lg font-bold hover:text-rust"
						>{question}<Plus
							aria-hidden="true"
							class="size-5 shrink-0 group-open:rotate-45"
						/></summary
					>
					<p class="max-w-prose pb-6 leading-relaxed text-on-rust-surface">{answer}</p>
				</details>
			{/each}
		</div>
	</div>
</section>
