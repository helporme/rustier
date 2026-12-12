<script lang="ts" module>
	import terminal from '#lib/assets/terminal.svg';
	import cargo from '#lib/assets/cargo.svg';
	import crab from '#lib/assets/dock-crab.svg';

	const steps = [
		{
			icon: terminal,
			title: 'Write an expression',
			text: 'Import rs and put Rust inside a tagged template. Pass JavaScript values into the expression with ${…}.'
		},
		{
			icon: cargo,
			title: 'Build with Cargo',
			text: 'The plugin compiles the Rust and generates the bindings for WebAssembly or a native Node.js addon.'
		},
		{
			icon: crab,
			title: 'Call it from JavaScript',
			text: 'Pass a new sentence to the word counter on every call. The same compiled Rust handles each one.'
		}
	];
</script>

<section id="how" class="border-b border-ink-outline bg-ink-surface-bright">
	<div class="mx-auto w-[90%] max-w-6xl py-16 lg:py-24">
		<h2 class="font-brand text-heading">How it works</h2>
		<p class="mt-3 text-lg text-on-rust-surface">
			Rustier compiles the expression at build time. You supply the data at runtime.
		</p>
		<ol class="mt-10 grid gap-8 md:grid-cols-3 md:gap-12">
			{#each steps as step (step.title)}
				<li>
					<img src={step.icon} alt="" class="h-10" />
					<h3 class="mt-4 text-xl font-bold">{step.title}</h3>
					<p class="mt-2 leading-relaxed text-on-rust-surface">{step.text}</p>
				</li>
			{/each}
		</ol>
	</div>
</section>
