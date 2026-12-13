<script lang="ts" module>
	import crab from '#lib/assets/dock-crab.svg';
</script>

<script lang="ts">
	let { walking }: { walking: boolean } = $props();
</script>

<div class="relative" class:walking>
	<img class="block w-full" src={crab} alt="" />
	<svg
		class="absolute inset-0 hidden w-full fill-(--crab-legs)"
		viewBox="0 0 24 16"
		shape-rendering="crispEdges"
		aria-hidden="true"
	>
		<path d="M4 10h3v2H4zm13 0h3v2h-3z" />
		<path class="feet" d="M2 11h4v2H3v2H1v-3h1zM16 11h3v2h-1v2h-2z" />
		<path class="feet opposite" d="M5 11h3v4H6v-2H5zM18 11h4v1h1v3h-2v-2h-3z" />
	</svg>
</div>

<style>
	/* Keep the 24 × 16 shell and animate two diagonally opposed pairs of feet. */
	@media (prefers-reduced-motion: no-preference) {
		.walking img {
			clip-path: polygon(
				0 0,
				100% 0,
				100% 68.75%,
				66.667% 68.75%,
				66.667% 81.25%,
				33.333% 81.25%,
				33.333% 68.75%,
				0 68.75%
			);
			animation: bob 140ms steps(1) infinite;
		}
		.walking svg {
			display: block;
		}
		.feet {
			animation: step 280ms steps(1) infinite;
		}
		.opposite {
			animation-delay: -140ms;
		}
	}
	@keyframes step {
		0% {
			transform: translate(-1px, 0);
		}
		25% {
			transform: translate(0, -1px);
		}
		50% {
			transform: translate(1px, 0);
		}
		75% {
			transform: translate(0, 0);
		}
	}
	@keyframes bob {
		50% {
			transform: translateY(-4%);
		}
	}
</style>
