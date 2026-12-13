<script lang="ts" module>
	import crab from '#lib/assets/dock-crab.svg';
	import seagrass from '#lib/assets/seagrass.svg';
	import topHat from '#lib/assets/crab-top-hat.svg';
	import knife from '#lib/assets/crab-knife.svg';
	import shades from '#lib/assets/crab-shades.svg';
	import crown from '#lib/assets/crab-crown.svg';
	import flower from '#lib/assets/crab-flower.svg';
	import type { Crab } from './crab.svelte';
	import type { CrabPhase } from './crab-game.svelte';

	const accessories = { 'top-hat': topHat, knife, shades, crown, flower };
</script>

<script lang="ts">
	let {
		variant,
		phase,
		running,
		delay
	}: {
		variant: Crab['variant'];
		phase: CrabPhase | 'watching';
		running: boolean;
		delay: number;
	} = $props();
</script>

<div
	class="relative"
	class:running
	class:waiting={phase === 'idle'}
	style:animation-delay={phase === 'idle' ? `${delay}s` : undefined}
	class:eating={phase === 'eating'}
	class:happy={phase === 'happy'}
	class:sad={phase === 'sad'}
>
	<div class="sprite relative origin-bottom">
		<img src={crab} class="w-full" alt="" />
		{#if variant !== 'common'}
			<img src={accessories[variant]} class="absolute inset-x-0 bottom-0 w-full" alt="" />
		{/if}
	</div>
	{#if phase === 'returning'}
		<img src={seagrass} class="absolute -top-1/2 -right-[6%] w-[43%] rotate-12" alt="" />
	{:else if phase === 'eating'}
		<img
			src={seagrass}
			class="meal absolute bottom-[36%] left-[30%] w-[40%] origin-bottom"
			alt=""
		/>
	{:else if phase === 'happy' || phase === 'sad'}
		<svg
			class={[
				'absolute inset-x-0 mx-auto w-[26px] fill-rust',
				variant === 'common' || variant === 'shades' ? 'bottom-full' : 'bottom-[150%]'
			]}
			viewBox="0 0 13 10"
			shape-rendering="crispEdges"
		>
			{#if phase === 'happy'}
				<path d="M2 1h3v1h1v1h1V2h1V1h3v1h1v3h-1v1h-1v1H9v1H8v1H7v1H6V9H5V8H4V7H3V6H2V5H1V2h1z" />
			{:else}
				<path
					d="M1 1h3v1h1v1H4v2h2v1H5v3H4V8H3V7H2V6H1V5H0V2h1zM9 1h3v1h1v3h-1v1h-1v1h-1v1H9v1H8v1H7V7h1V4H6V3h2V2h1z"
				/>
			{/if}
			<path class="fill-on-ink" d="M2 2h2v1H3v1H2z" />
		</svg>
	{/if}
</div>

<style>
	@media (prefers-reduced-motion: no-preference) {
		.waiting {
			animation: reach 8s ease-out infinite;
		}
		.running {
			animation: scuttle 170ms ease-in-out infinite alternate;
		}
		.eating > .sprite {
			animation: chew 300ms ease-in-out 4;
		}
		.meal {
			animation: bites 1.2s steps(4) forwards;
		}
		.happy > .sprite {
			animation: celebrate 420ms ease-out 2;
		}
		.happy > svg {
			animation: heart 1.5s ease-out forwards;
		}
		.running.sad {
			animation: trudge 420ms ease-in-out infinite alternate;
		}
		.sad > svg {
			animation: droop 650ms ease-out both;
		}
	}
	@keyframes reach {
		0%,
		16%,
		27%,
		67%,
		73%,
		100% {
			transform: none;
		}
		19% {
			transform: translate(max(-8px, -8%), max(-20px, -48%));
			animation-timing-function: ease-in;
		}
		22% {
			transform: translateX(max(-7px, -10%));
		}
		24.5% {
			transform: translate(max(-8px, -8%), max(-14px, -32%));
			animation-timing-function: ease-in;
		}
		70% {
			transform: translate(max(-8px, -5%), max(-24px, -57%));
			animation-timing-function: ease-in;
		}
	}
	@keyframes celebrate {
		45% {
			transform: translateY(max(-18px, -18%)) rotate(5deg);
			animation-timing-function: ease-in;
		}
		85% {
			transform: scale(1.05, 0.9);
		}
	}
	@keyframes heart {
		from {
			transform: translateY(55%) scale(0);
		}
		18% {
			transform: translateY(-30%) scale(1.15);
		}
		75% {
			transform: translateY(-40%);
			opacity: 1;
		}
		to {
			transform: translateY(-65%);
			opacity: 0;
		}
	}
	@keyframes droop {
		from {
			transform: translateY(-10px);
		}
	}
	@keyframes trudge {
		to {
			transform: translateY(-2px);
		}
	}
	@keyframes scuttle {
		from {
			transform: rotate(-3deg);
		}
		to {
			transform: translateY(-2px) rotate(3deg);
		}
	}
	@keyframes chew {
		50% {
			transform: scale(1.05, 0.91);
		}
	}
	@keyframes bites {
		to {
			transform: scale(0);
		}
	}
</style>
