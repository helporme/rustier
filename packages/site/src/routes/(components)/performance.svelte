<script lang="ts" module>
	import { ArrowUpRight, X } from '@lucide/svelte';
	import * as Popover from '#lib/ui/components/popover';
	import { highlight } from '#lib/ui/components/code-editor';
	import { benchmarkSource } from './benchmark-source';
	import { switchGroup, switchOption } from './cover-links';
	import { Button } from '#lib/ui/components/button';
	import { Logo, NodeIcon, WasmIcon } from '#lib/ui/components/icons';
	// Local marks from neon-bindings/website (letter-logo-alpha), napi-rs/website
	// (favicon) and the wasm-bindgen GitHub organization avatar.
	import neon from '#lib/assets/neon.png';
	import napi from '#lib/assets/napi.png';
	import bindgen from '#lib/assets/bindgen.png';

	const nanoseconds = new Intl.NumberFormat('en-US', {
		minimumFractionDigits: 1,
		maximumFractionDigits: 1
	});

	// RUSTIER_BENCH_EXTENDED=1 pnpm --filter rustier bench:showcase
	// Keep the runner's column order; compare only within the same target.
	const rows = [
		['small', 'Sum an array · 8 numbers', 311.4, 308.9, 333.3, 129.3, 328.9, 1489.3],
		['large', 'Sum an array · 1,024 numbers', 2333.8, 34394.9, 34047.6, 2755.3, 35229.9, 140586.8],
		['floats', 'Copy and sum Float64Array · 8 KiB', 887.3, 919.6, 930.2, 968.7, 824.8, 11185.8],
		[
			'block',
			'Copy and sum Float64Array · 512 KiB',
			51703.9,
			51714.3,
			51993.6,
			54596.8,
			50762.8,
			70081.5
		],
		['point', 'Convert one {x, y} object', 170.9, 130, 152.1, 78, 115.9, 741.5],
		[
			'points',
			'Convert an array of 4,096 {x, y} objects',
			76464.1,
			569274.3,
			558670.1,
			64457.3,
			453796.3,
			2142020.8
		],
		['ascii', 'Round trip ASCII · 4 KiB', 3766.1, 3895.3, 3666.3, 2937.6, 7972, 16877.4],
		['increment', 'Call JavaScript from Rust', 83.3, 76.8, 97.6, 24.2, 87.6, 619.4],
		['add', 'Add two numbers', 27.9, 32.7, 54.4, 9.4, 9.1, 435.4]
	] as const;
	const targets = [
		{
			name: 'Wasm',
			icon: WasmIcon,
			columns: [
				{ name: 'Rustier', icon: null, index: 4 },
				{ name: 'wasm-bindgen', icon: bindgen, index: 5 },
				{ name: 'napi-rs', icon: napi, index: 6 }
			]
		},
		{
			name: 'N-API',
			icon: NodeIcon,
			columns: [
				{ name: 'Rustier', icon: null, index: 1 },
				{ name: 'Neon', icon: neon, index: 2 },
				{ name: 'napi-rs', icon: napi, index: 3 }
			]
		}
	] as const;
</script>

<script lang="ts">
	let { reveal }: { reveal: number } = $props();
	let target = $state.raw<(typeof targets)[number]>(targets[0]);
</script>

{#snippet source(code: string, language: 'typescript' | 'rust')}
	<pre class="overflow-x-auto font-code text-sm leading-relaxed"><code
			>{#each highlight(code, language) as token (token.from)}<span class={token.className}
					>{token.text}</span
				>{/each}</code
		></pre>
{/snippet}

<section
	id="performance"
	aria-labelledby="performance-title"
	inert={reveal === 0}
	class="relative col-span-full row-start-5 flex min-h-dvh items-center justify-center py-10 lg:snap-start lg:py-0"
	style:opacity={reveal}
>
	<div
		class="results @container relative isolate w-[calc(100%-3rem)] max-w-[51rem] py-5 max-[360px]:w-[calc(100%-1.5rem)] lg:w-[68vw] lg:px-6"
		style:transform={reveal < 1
			? `perspective(1200px) rotateX(${(1 - reveal) * 14}deg) scale(${0.8 + reveal * 0.2})`
			: undefined}
	>
		<div class="flex flex-wrap items-center justify-between gap-3">
			<h2 id="performance-title" class="cover-heading">Performance</h2>
			<div role="group" aria-label="Benchmark target" class={[switchGroup, 'ml-auto']}>
				{#each targets as option (option.name)}
					<Button
						variant="ghost"
						aria-pressed={target === option}
						onclick={() => (target = option)}
						class={switchOption}
					>
						<option.icon class="size-5" />{option.name}
					</Button>
				{/each}
			</div>
		</div>
		<div class="mt-4 overflow-x-auto">
			<table
				class="w-full text-right text-sm tabular-nums max-[380px]:text-xs sm:table-fixed lg:text-[clamp(.875rem,1.8dvh,1.125rem)] max-sm:[&_:is(td,th)]:pl-1"
			>
				<caption class="sr-only"
					>{target.name} benchmarks. Bold marks the fastest median for each scenario.</caption
				>
				<thead class="sm:whitespace-nowrap [&_th]:font-medium">
					<tr>
						<th scope="col" class="sticky left-0 pb-2 text-left max-sm:bg-paper sm:w-2/5"
							>Scenario</th
						>
						{#each target.columns as column (column.name)}
							<th scope="col" class="pb-2 pl-3">
								<span
									class="inline-flex items-center gap-1.5 align-middle max-sm:flex-col max-sm:text-center"
								>
									{#if column.icon}
										<img
											alt=""
											src={column.icon}
											class={['size-4 rounded-sm', column.icon === neon && 'bg-key']}
										/>
									{:else}
										<Logo class="size-4 text-signal" aria-hidden="true" />
									{/if}
									{column.name}
								</span>
							</th>
						{/each}
					</tr>
				</thead>
				<tbody>
					{#each rows as [scenario, ...row] (scenario)}
						{@const values = target.columns.map((column) => row[column.index])}
						{@const fastest = Math.min(...values)}
						<tr class="hover:bg-print/5">
							<th
								scope="row"
								class="sticky left-0 min-w-24 py-2 pr-2 text-left font-normal max-sm:bg-paper lg:py-[clamp(.5rem,1.35dvh,.875rem)]"
								>{row[0]}</th
							>
							{#each values as value, i (target.columns[i].name)}
								{@const binding = target.columns[i].name}
								{@const label = `${binding} · ${target.name} · ${row[0]}`}
								<td
									class={[
										'pl-3 font-code',
										value === fastest ? 'font-bold text-black' : 'text-print/80'
									]}
								>
									{#key reveal === 0 ? null : target}
										<Popover.Root>
											<Popover.Trigger
												openOnHover
												openDelay={180}
												closeDelay={100}
												aria-label={`${nanoseconds.format(value)} ns · ${label} · Show code`}
												class="cursor-pointer rounded-sm py-1 underline decoration-print/30 decoration-dotted underline-offset-4 hover:decoration-signal focus-visible:outline-signal"
											>
												{nanoseconds.format(value)}
											</Popover.Trigger>
											<Popover.Content
												aria-label={label}
												side="top"
												align="end"
												collisionPadding={12}
												class="terminal-screen w-[33rem] max-w-[calc(100vw-1.5rem)] space-y-3 rounded-xl border-print/20 bg-paper font-grotesk text-key [color-scheme:light]"
											>
												{@const sample = benchmarkSource(scenario, binding)}
												<div
													class="sticky -top-4 z-10 -mx-4 -mt-4 flex items-start justify-between gap-3 bg-paper px-4 pt-4 pb-2"
												>
													<div>
														<strong>{binding} · {target.name}</strong>
														<p>{row[0]}</p>
													</div>
													<Popover.Close
														aria-label="Close benchmark code"
														class="cursor-pointer rounded-full p-1 hover:bg-print/10"
														><X class="size-4" /></Popover.Close
													>
												</div>
												{@render source(sample.input, 'typescript')}
												<div class="border-t border-print/15 pt-3">
													{@render source(
														sample.code,
														binding === 'Rustier' ? 'typescript' : 'rust'
													)}
												</div>
												{#if binding === 'Rustier' && (scenario === 'block' || scenario === 'floats')}
													<p class="text-sm text-print">
														This measures a copy from a JavaScript Float64Array, not a shared
														Rustier buffer.
													</p>
												{/if}
											</Popover.Content>
										</Popover.Root>
									{/key}
								</td>
							{/each}
						</tr>
					{/each}
				</tbody>
			</table>
		</div>
		<p class="mt-4 text-sm">
			Nanoseconds per call, including conversion and computation. Lower is better. Select a time to
			see the code.
		</p>
		<div class="mt-3 flex flex-wrap items-center justify-between gap-2 text-sm">
			<p>
				Apple M3 Pro · macOS arm64 · Node v24.14.0<br />Release builds · median of 25 batches{#if target.name === 'Wasm'}
					· napi-rs via WASI{/if}
			</p>
			<a
				href="https://github.com/helporme/rustier/tree/main/packages/rustier/tests/showcase"
				class="inline-flex items-center gap-1 font-medium hover:underline focus-visible:outline-print"
				>Benchmark source <ArrowUpRight class="size-4" aria-hidden="true" /></a
			>
		</div>
	</div>
</section>

<style>
	/* Feather only the paper, keeping the measurements and controls crisp. */
	@media (min-width: 64rem) {
		.results::before {
			content: '';
			position: absolute;
			inset: -2rem -4rem;
			z-index: -1;
			pointer-events: none;
			background: var(--color-paper);
			mask-image:
				linear-gradient(to right, transparent, black 9%, black 91%, transparent),
				linear-gradient(transparent, black 15%, black 93%, transparent);
			mask-composite: intersect;
		}
	}
</style>
