<script lang="ts" module>
	import gull from '#lib/assets/gull.svg';
	import { cargo, columns, rows, type CargoBreak } from './game.svelte';
</script>

<script lang="ts">
	let { game }: { game: CargoBreak } = $props();
</script>

<div data-cargo class="relative mx-auto w-[min(82vw,65svh,41rem)] max-w-[90%] shrink-0">
	<svg
		class="block w-full overflow-visible"
		viewBox="0 0 {columns * 20} {rows * 16}"
		shape-rendering="crispEdges"
	>
		<defs>
			<g id="container">
				<path fill="var(--crate-edge)" d="M0 0h20v16H0z" />
				<path fill="var(--crate-face)" d="M1 1h18v13H1z" />
				<path fill="var(--crate-light)" d="M1 1h18v2H1zM1 3h1v10H1z" />
				<path fill="var(--crate-shadow)" d="M1 13h18v2H1zM18 3h1v10h-1z" />
				<path fill="var(--crate-glint)" d="M2 1h4v1H2zm14 0h2v1h-2z" />
			</g>
			<g id="ribs">
				<path fill="var(--crate-shadow)" d="M4 4h2v7H4zm5 0h2v7H9zm5 0h2v7h-2z" />
				<path fill="var(--crate-light)" d="M6 4h1v7H6zm5 0h1v7h-1zm5 0h1v7h-1z" />
			</g>
		</defs>
		{#each cargo as block, i (i)}
			<g
				transform="translate({block.x * 20} {block.y * 16})"
				class:rebuild={game.phase === 'returning' && !game.cleared.has(i)}
				class:gold={block.x >= 6 && block.x < 11}
			>
				{#if !game.cleared.has(i)}
					<use href="#container" />
					{#if block.mark === '#'}
						<use href="#ribs" />
					{:else if block.mark === 'J'}
						<path
							fill="var(--crate-label)"
							d="M7 4h2v7H4V8h2v1h1zM11 4h6v1h-5v2h5v4h-6v-1h4V8h-5V4z"
						/>
					{:else}
						<path
							fill="var(--crate-label)"
							fill-rule="evenodd"
							d="M3 4h6v4H7v1h1v1h1v1H7v-1H6V9H5v2H3zm2 1v2h2V5zM11 4h6v1h-5v2h5v4h-6v-1h4V8h-5V4z"
						/>
					{/if}
				{:else}
					<g class="burst motion-reduce:hidden">
						<path fill="var(--crate-face)" d="M2 1h3v3H2zM4 12h2v2H4zM15 9h3v3h-3z" />
						<path fill="var(--crate-light)" d="M10 3h2v2h-2zM16 1h2v2h-2zM9 10h2v3H9z" />
					</g>
				{/if}
			</g>
		{/each}
	</svg>
	{#if game.phase === 'ready'}
		<div
			class="absolute bottom-full left-[12%] aspect-square w-[10.5%] bg-size-[400%_100%]"
			style:background-image={`url("${gull}")`}
		></div>
		<svg
			class="absolute inset-0 size-full overflow-visible"
			viewBox="0 0 340 112"
			fill="var(--crate-light)"
			shape-rendering="crispEdges"
		>
			<path d="M-14 40h2v4h4v2h-4v4h-2v-4h-4v-2h4zm367 30h2v4h4v2h-4v4h-2v-4h-4v-2h4z" />
			<path
				class="fill-rust"
				d="M112 87h2v3h3v2h-3v3h-2v-3h-3v-2h3zM234 19h2v2h2v2h-2v2h-2v-2h-2v-2h2z"
			/>
		</svg>
	{/if}
</div>

<style>
	[data-cargo] {
		--crate-edge: var(--cargo-edge);
		--crate-face: var(--cargo-red);
		--crate-light: var(--cargo-copper);
		--crate-shadow: var(--cargo-rust);
		--crate-label: var(--color-on-ink);
		--crate-glint: var(--cargo-gold);
	}
	.gold {
		--crate-face: var(--cargo-gold);
		--crate-light: var(--cargo-yellow);
		--crate-shadow: var(--cargo-ochre);
		--crate-glint: var(--color-on-ink);
		--crate-label: var(--cargo-edge);
	}
	@media (prefers-reduced-motion: no-preference) {
		.rebuild {
			animation: land 330ms ease-in both;
		}
	}
	@keyframes land {
		from {
			translate: 0 -36px;
			opacity: 0;
		}
		40% {
			opacity: 1;
		}
		67%,
		100% {
			translate: 0 0;
		}
		82% {
			translate: 0 -3px;
		}
	}
	.burst {
		transform-origin: 10px 8px;
		animation: pop 320ms ease-out forwards;
	}
	@keyframes pop {
		to {
			transform: translateY(3px) scale(2.4);
			opacity: 0;
		}
	}
</style>
