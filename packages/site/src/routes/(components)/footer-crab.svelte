<script lang="ts" module>
	import { Button } from '#lib/ui/components/button';
	import seagrass from '#lib/assets/seagrass.svg';
	import type { CrabGame } from './crab-game.svelte';
	import CrabSprite from './crab-sprite.svelte';
</script>

<script lang="ts">
	let { game }: { game: CrabGame } = $props();
	const hint = $props.id();
</script>

<svelte:window
	onresize={game.resize}
	onscroll={game.scroll}
	onblur={game.cancel}
	onkeydown={(event) => {
		if (event.key === 'Escape') game.cancel();
	}}
/>

<div class="relative w-fit">
	<h2 aria-label="FAQ" class="font-brand text-heading">
		<span {@attach game.attachLetter} class:text-rust={game.overF}>F</span>AQ
	</h2>
	<Button
		variant="ghost"
		size="icon"
		aria-label="Feed the crab with seagrass"
		aria-describedby={hint}
		title="Drag the seagrass to feed the crab"
		aria-disabled={!game.ready}
		class={[
			'absolute bottom-[78%] left-[15%] size-11 -translate-x-1/2 touch-none border-0 hover:bg-transparent active:bg-transparent sm:size-12',
			game.phase === 'held' ? 'cursor-grabbing' : 'cursor-grab',
			!game.ready && game.phase !== 'held' && 'pointer-events-none aria-disabled:opacity-100'
		]}
		onpointerdown={game.grab}
		onpointermove={game.move}
		onpointerup={game.release}
		onpointercancel={game.cancel}
		onlostpointercapture={game.cancel}
		onclick={game.offer}
	>
		{#if game.ready}
			<img
				src={seagrass}
				alt=""
				draggable="false"
				class="size-full motion-safe:transition-transform motion-safe:hover:-translate-y-1"
			/>
		{/if}
	</Button>
	<span class="sr-only" id={hint}
		>Drag or throw the seagrass, or activate to toss it. Return it to the F to put it back.</span
	>
	<span class="sr-only" role="status">
		{#if game.phase === 'eating'}
			A crab is eating the seagrass.
		{:else if game.phase === 'happy'}
			The crab loved it!
			{#if game.arrivalCount === 1}
				Another crab is joining the race.
			{:else if game.arrivalCount > 1}
				{game.arrivalCount} more crabs are joining the race.
			{/if}
		{:else if game.phase === 'sad'}
			The seagrass is back on the F. {game.crabs.length === 1
				? 'The crab looks sad.'
				: 'The crabs look sad.'}
		{/if}
	</span>
</div>

<div
	{@attach game.attachPerch}
	aria-hidden="true"
	data-crab={game.phase}
	class="pointer-events-none absolute bottom-0 left-4 z-10 aspect-[3/2] w-12 select-none sm:left-7 sm:w-18"
>
	{#each game.crabs as crab (crab.id)}
		{@const pose = game.pose(crab)}
		<div
			class:z-10={pose === 'sad' ? !crab.height : crab.height > 0}
			class={[
				'absolute bottom-0 left-1/2 w-full -translate-x-1/2 translate-y-[6.25%]',
				pose === 'happy' &&
					'motion-safe:transition-[width] motion-safe:duration-300 motion-safe:ease-out'
			]}
			style:width={crab.size ? `${2 * crab.radius}px` : undefined}
			style:transform={`translate(${crab.x}px, ${-crab.height}px)`}
		>
			<CrabSprite
				variant={crab.variant}
				phase={pose}
				running={crab.running}
				delay={(crab.id % 11) * 0.63}
			/>
			{#if crab.spark}
				<svg
					class="absolute -right-3 bottom-full w-6 fill-rust motion-reduce:hidden"
					viewBox="0 0 12 9"
					shape-rendering="crispEdges"
				>
					<path class="fill-java" d="M5 0h2v5H5z" />
					<path d="M0 3h2v2h2v3H2V6H0zM10 3h2v3h-2v2H8V5h2z" />
				</svg>
			{/if}
		</div>
	{/each}
	{#if game.phase === 'held' || game.phase === 'thrown'}
		<img
			src={seagrass}
			alt=""
			class="absolute bottom-0 left-1/2 size-10"
			style:transform={`translate(calc(${game.grassX}px - 50%), calc(50% - ${game.grassY}px))`}
		/>
	{/if}
</div>
