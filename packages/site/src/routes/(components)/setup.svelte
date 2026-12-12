<script lang="ts" module>
	import manual from '#lib/assets/manual.svg';
	import playground from '#lib/assets/playground.svg';
	import { resolve } from '$app/paths';
	import * as Tabs from '#lib/ui/components/tabs';
	import { Button } from '#lib/ui/components/button';
	import CodeSample from './code-sample.svelte';
	const commands = [
		['npm', 'npm install --save-dev rustier'],
		['pnpm', 'pnpm add -D rustier'],
		['Yarn', 'yarn add -D rustier'],
		['Bun', 'bun add -d rustier']
	] as const;
	const configs = [
		[
			'Vite',
			'vite.config.ts',
			`import { defineConfig } from 'vite'
import rustier from 'rustier/vite'

export default defineConfig({
  plugins: [rustier()]
})`
		],
		[
			'tsdown',
			'tsdown.config.ts',
			`import { defineConfig } from 'tsdown'
import rustier from 'rustier/tsdown'

export default defineConfig({
  entry: ['src/index.ts'],
  format: 'esm',
  plugins: [rustier()]
})`
		]
	] as const;
</script>

<section id="start" class="border-y border-ink-outline bg-ink-surface-bright">
	<div class="mx-auto w-[90%] max-w-6xl py-16 lg:py-24">
		<h2 class="font-brand text-heading">Getting started</h2>
		<p class="mt-3 max-w-prose text-lg leading-relaxed text-on-rust-surface">
			Local builds use Cargo and nightly Rust with <code>rust-src</code>. For browser builds, add
			the <code class="wrap-anywhere">wasm32-unknown-unknown</code> target.
		</p>
		<div class="mt-9 grid min-w-0 grid-cols-1 gap-10 md:grid-cols-2 md:gap-8 lg:gap-16">
			{#each [commands, configs] as options, i (i)}
				<div class="min-w-0">
					<h3 class="mb-4 text-xl font-bold">
						{i === 0 ? '1. Install Rustier' : '2. Register the plugin'}
					</h3>
					<Tabs.Root value={options[0][0]}>
						<Tabs.List
							aria-label={i === 0 ? 'Package manager' : 'Bundler'}
							class="mb-4 w-fit max-w-full rounded-lg border border-ink-outline after:hidden"
						>
							{#each options as option (option[0])}
								<Tabs.Trigger
									value={option[0]}
									class="px-3 font-body font-bold last:border-r-0 sm:px-5">{option[0]}</Tabs.Trigger
								>
							{/each}
						</Tabs.List>
						{#each options as option (option[0])}
							<Tabs.Content value={option[0]} class="overflow-visible">
								<CodeSample
									title={option[2] ? option[1] : 'Terminal'}
									code={option[2] ?? option[1]}
									shell={!option[2]}
								/>
							</Tabs.Content>
						{/each}
					</Tabs.Root>
				</div>
			{/each}
		</div>
		<div class="mt-10 grid gap-3 sm:inline-grid sm:grid-cols-2 sm:gap-4">
			<Button href={resolve('/playground/[[slug]]', {})}
				><img src={playground} alt="" class="size-5 shrink-0" />Open the playground</Button
			>
			<Button href={resolve('/docs')} variant="outline"
				><img src={manual} alt="" class="h-5 w-6 shrink-0" />Read the docs</Button
			>
		</div>
	</div>
</section>
