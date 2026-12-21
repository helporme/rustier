<script lang="ts" module>
	const values = [
		['boolean', 'bool'],
		['string', 'String, char'],
		['number', 'i8, i16, i32, u8, u16, u32, f32, f64'],
		['bigint', 'i64, u64, i128, u128, isize, usize'],
		['Array', 'Vec<T>, [T; N], tuples'],
		['TypedArray', 'JsBuffer<T>'],
		['Object, Map', 'HashMap, BTreeMap'],
		['Set', 'HashSet, BTreeSet'],
		['null, undefined', '(), None in Option<T>'],
		['Any JS value', 'JsValue']
	];
	import { ArrowUpRight } from '@lucide/svelte';
	import { Button } from '#lib/ui/components/button';
	import ExampleConsole from './example-console.svelte';
	import ExampleTabs from './example-tabs.svelte';
	import type { ExampleGroup } from './lessons.svelte';
</script>

<script lang="ts">
	let {
		index,
		title,
		showValues = false,
		group,
		description,
		desktop
	}: {
		index: number;
		title: string;
		showValues?: boolean;
		group: ExampleGroup;
		description: string;
		desktop: boolean;
	} = $props();
	const lesson = $derived(group.lesson);
	const actions = $derived(lesson.actions);
</script>

<section
	data-lesson
	id={index === 1 ? 'how' : showValues ? 'values' : lesson.filename}
	aria-labelledby="example-{index}"
	class="flex snap-start flex-col justify-center {showValues
		? 'py-12'
		: 'py-16'} max-lg:border-t max-lg:border-print/15 lg:min-h-dvh"
>
	<h2
		id="example-{index}"
		class="font-display text-[clamp(3.1rem,6.45vw,7rem)] leading-[.94] font-semibold tracking-[-.035em] text-balance"
	>
		{title}
	</h2>
	<p class="mt-6 max-w-[21em] text-intro text-pretty whitespace-pre-line">
		{#each description.split('`') as part, i (i)}{#if i % 2}<code class="font-code text-[.93em]"
					>{part}</code
				>{:else}{part}{/if}{/each}
	</p>
	{#if showValues}
		<table class="mt-6 w-full text-left text-sm lg:text-[.9375rem]">
			<caption class="pb-2 text-left font-semibold">Built-in conversions</caption>
			<thead
				><tr
					><th class="pr-4 pb-2 font-medium">JavaScript</th><th class="pb-2 font-medium">Rust</th
					></tr
				></thead
			>
			<tbody
				>{#each values as [js, rust] (js)}
					<tr class="border-t border-print/15 font-code"
						><td class="py-0.5 pr-4">{js}</td><td class="py-0.5">{rust}</td></tr
					>
				{/each}</tbody
			>
		</table>
	{/if}
	{#if desktop}
		<Button
			variant="ghost"
			class="mt-6 cursor-pointer self-start rounded-full border-0 p-0 text-action font-medium tracking-tight hover:bg-transparent hover:underline"
			onclick={actions.openPlayground}>Playground <ArrowUpRight class="size-5" /></Button
		>
	{:else}
		<ExampleTabs {group}><ExampleConsole {lesson} /></ExampleTabs>
	{/if}
</section>
