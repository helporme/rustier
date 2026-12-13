<script lang="ts" module>
	import { onDestroy } from 'svelte';
	import { Button } from '#lib/ui/components/button';
	import cargo from '#lib/assets/perched-gull.svg';
	import gull from '#lib/assets/gull.svg';
</script>

<script lang="ts">
	let flight = $state.raw<{ x: number; y: number; stolen: boolean } | null>(null);
	let mouse = false;
	let timer: ReturnType<typeof setTimeout>;

	function takeOff(event: MouseEvent) {
		if (flight) return;
		const perch = (event.currentTarget as HTMLElement).getBoundingClientRect();
		flight = {
			x: perch.left + perch.width / 2,
			y: perch.bottom,
			stolen: mouse && event.detail > 0
		};
		timer = setTimeout(land, 3000);
	}

	function land() {
		clearTimeout(timer);
		flight = null;
	}

	onDestroy(() => clearTimeout(timer));
</script>

<svelte:window
	onblur={land}
	onkeydown={(event) => {
		if (event.key === 'Escape') land();
	}}
/>

<div class="absolute bottom-full left-5 w-[84px] lg:w-[126px]" style:--gull={`url("${gull}")`}>
	<img src={cargo} alt="" draggable="false" class="w-full" />
	<Button
		variant="ghost"
		size="icon"
		aria-label="Make the seagull fly"
		aria-disabled={!!flight}
		class="group absolute bottom-[42.857%] left-[21.429%] size-11 -translate-x-1/2 cursor-pointer items-end border-0 hover:bg-transparent active:bg-transparent aria-disabled:pointer-events-none aria-disabled:opacity-100 lg:w-[54px]"
		onpointerdown={(event) => (mouse = event.pointerType === 'mouse')}
		onclick={takeOff}
	>
		<span
			class:away={!!flight}
			class="gull block size-9 shrink-0 motion-safe:transition-transform motion-safe:group-hover:-translate-y-0.5 lg:size-[54px]"
		></span>
	</Button>
	{#if flight}
		<div
			aria-hidden="true"
			class="pointer-events-none fixed inset-0 z-50 overflow-clip"
			data-stolen-cursor={flight.stolen || undefined}
		>
			<div
				class="flight absolute"
				style:left="{flight.x}px"
				style:top="{flight.y}px"
				style:--travel="calc(100vw - {flight.x}px + 64px)"
			>
				<div class="gull relative size-9 -translate-x-1/2 -translate-y-full lg:size-[54px]">
					{#if flight.stolen}
						<svg
							class="absolute top-[61%] left-[83.333%] w-1/2 origin-top-left"
							shape-rendering="crispEdges"
							viewBox="0 0 9 12"
						>
							<path
								class="fill-on-ink"
								d="M0 0h2v1h1v1h1v1h1v1h1v1h1v1h1v1h1v1H6v1h1v2H5v1H4v-2H3V9H2v1H1v1H0z"
							/>
							<path class="fill-ink" d="M1 2h1v1h1v1h1v1h1v1h1v1H4v1h1v1h1v1H5v1H4V9H3V7H2v1H1z" />
						</svg>
					{/if}
				</div>
			</div>
		</div>
	{/if}
</div>

<style>
	/* Removing the flight (including on navigation) restores every native cursor. */
	:global(html:has([data-stolen-cursor])),
	:global(html:has([data-stolen-cursor]) *) {
		cursor: none !important;
	}
	.gull {
		background: var(--gull) left top / 400% 100% no-repeat;
	}
	.away {
		opacity: 0;
	}
	@media (prefers-reduced-motion: no-preference) {
		.away {
			animation: land 400ms ease-out 2.6s forwards;
		}
	}
	@keyframes land {
		from {
			transform: translate(-36px, -32px);
		}
		40% {
			opacity: 1;
		}
		78% {
			transform: translateY(2px);
		}
		to {
			opacity: 1;
			transform: none;
		}
	}
	.flight {
		animation:
			depart 1.7s ease-in-out forwards,
			cross 1.7s ease-in forwards;
	}
	.flight .gull {
		animation: flap 360ms steps(1) infinite;
	}
	.flight svg {
		animation: swing 360ms ease-in-out infinite alternate;
	}
	@keyframes cross {
		0%,
		6% {
			translate: 0;
		}
		to {
			translate: var(--travel);
		}
	}
	@keyframes depart {
		0% {
			transform: none;
		}
		6% {
			transform: translateY(3px);
		}
		28% {
			transform: translateY(-55px);
		}
		51% {
			transform: translateY(-84px);
		}
		68% {
			transform: translateY(-76px);
		}
		100% {
			transform: translateY(-21vh);
		}
	}
	@keyframes flap {
		0%,
		100% {
			background-position: 33.333% 0;
		}
		25%,
		75% {
			background-position: 66.667% 0;
		}
		50% {
			background-position: 100% 0;
		}
	}
	@keyframes swing {
		from {
			transform: rotate(4deg);
		}
		to {
			transform: rotate(23deg);
		}
	}
	@media (prefers-reduced-motion: reduce) {
		.flight,
		.flight .gull,
		.flight svg {
			animation: none;
		}
		.flight {
			animation: fade 300ms ease-out forwards;
		}
	}
	@keyframes fade {
		to {
			opacity: 0;
		}
	}
</style>
