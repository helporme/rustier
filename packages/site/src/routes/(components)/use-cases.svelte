<script lang="ts" module>
	import { ArrowRight } from '@lucide/svelte';
	import { resolve } from '$app/paths';
	import * as Tabs from '#lib/ui/components/tabs';
	import gull from '#lib/assets/perched-gull.svg';
	import CodeSample from './code-sample.svelte';

	const cases = [
		{
			id: 'crate',
			title: 'Reuse a crate',
			heading: 'Parse a version with semver',
			text: 'Add semver to the plugin’s Cargo dependencies, then use its Rust API directly. A version like 1.2.3 gives you 1n. Invalid input throws at the JavaScript call site.',
			link: 'Add a Cargo dependency',
			route: '/docs/how-to/use-a-crate',
			file: 'versions.ts',
			code: `import { rs } from 'rustier'

export function majorVersion(input: string) {
  return rs\`
    let input: String = \${input};
    Ok(semver::Version::parse(&input)?.major)
  \`
}`
		},
		{
			id: 'state',
			title: 'Keep state',
			heading: 'Update a Rust collection',
			text: 'Hold a vector in JavaScript and borrow it from Rust. Push a value through a mutable reference, then read the updated length without copying the collection back and forth.',
			link: 'Try the collection tutorial',
			route: '/docs/tutorials/keep-a-collection',
			file: 'collection.ts',
			code: `import { rs } from 'rustier'

const values = rs\`vec![1u32, 2, 3]\`
rs\`let v: &mut Vec<u32> = \${values}; v.push(4);\`
const length = rs\`
  let v: &Vec<u32> = \${values};
  v.len() as u32
\`
console.log(length) // 4`
		},
		{
			id: 'library',
			title: 'Ship a library',
			heading: 'Expose a TypeScript function',
			text: 'Build a native addon with tsdown and publish the resulting files with your package. Consumers import a familiar function without installing a Rust toolchain.',
			link: 'Build a Node.js library',
			route: '/docs/how-to/build-a-library',
			file: 'index.ts',
			code: `import { rs } from 'rustier'

export function square(value: number): number {
  return rs\`
    let value: f64 = \${value};
    value * value
  \`
}`
		}
	] as const;
</script>

<section id="uses" class="mx-auto w-[90%] max-w-6xl py-16 lg:py-24">
	<h2 class="mb-7 font-brand text-heading">Where Rust fits</h2>
	<Tabs.Root value="crate">
		<Tabs.List
			aria-label="Use cases"
			class="mb-7 w-fit max-w-full rounded-lg border border-ink-outline after:hidden"
		>
			{#each cases as item (item.id)}
				<Tabs.Trigger
					value={item.id}
					class="min-w-0 shrink px-2 font-body text-sm font-bold last:border-r-0 max-sm:text-xs sm:px-5"
					>{item.title}</Tabs.Trigger
				>
			{/each}
		</Tabs.List>
		{#each cases as item (item.id)}
			<Tabs.Content value={item.id} class="overflow-visible">
				<div class="grid items-center gap-8 lg:grid-cols-[1fr_1.15fr] lg:gap-20">
					<div>
						<h3 class="text-2xl font-bold tracking-tight sm:text-3xl">{item.heading}</h3>
						<p class="mt-4 max-w-prose text-lg leading-relaxed text-on-rust-surface">{item.text}</p>
						<a
							href={resolve(item.route)}
							class="mt-6 inline-flex items-center gap-2 font-bold text-rust hover:underline"
							>{item.link}<ArrowRight aria-hidden="true" class="size-4" /></a
						>
					</div>
					<div class="relative mt-5 min-w-0 lg:mt-0">
						<img
							src={gull}
							alt=""
							class="pointer-events-none absolute bottom-full left-5 h-[42px] lg:h-[63px]"
						/>
						<CodeSample title={item.file} code={item.code} />
					</div>
				</div>
			</Tabs.Content>
		{/each}
	</Tabs.Root>
</section>
