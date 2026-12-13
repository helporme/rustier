<script lang="ts" module>
	import beachBall from '#lib/assets/beach-ball.svg';
	import Walker from './walker.svelte';
	const progress = (t: number, start: number, duration: number) =>
		Math.min(1, Math.max(0, (t - start) / duration));
	const droplets = [
		[-18, 8],
		[-11, 14],
		[-6, 7],
		[6, 11],
		[11, 15],
		[16, 6]
	];
</script>

<script lang="ts">
	let { time, reduced }: { time: number; reduced: boolean } = $props();

	// Positions are in the crane's 70 × 50 pixel grid. The beam sits on row 21.
	const t = $derived(reduced ? time * 2.5 : time);
	const approach = $derived(progress(t, 0.4, 0.92));
	const retreat = $derived(progress(t, 3.32, 0.95));
	// Pull back, spring off the beam and release the ball at the top of the hop.
	const swing = $derived(
		reduced
			? 0
			: -2 * progress(t, 1.42, 0.19) + 3.6 * progress(t, 1.61, 0.15) - 1.6 * progress(t, 1.82, 0.18)
	);
	const hop = $derived(reduced ? 0 : 3 * Math.sin(Math.PI * progress(t, 1.61, 0.3)));
	const flight = $derived(progress(t, 1.76, 1.04));
	const splash = $derived(progress(t, 2.8, 0.86));
	const x = $derived(reduced ? 59 : 24 + 35 * (approach - retreat));
	const ballX = $derived(x + 5.5 + swing * (1 - flight) + flight * 43);
	const ballY = $derived(5.5 - (flight > 0 ? 3 : hop) + 58 * flight - 152 * flight * (1 - flight));
</script>

<div class="absolute inset-0" aria-hidden="true">
	{#if t > 0.2 && t < 4.45}
		<div
			class="absolute w-[28.57%] -translate-x-1/2"
			style:bottom="{56.6 + hop * 2}%"
			style:left="{((x + swing) / 70) * 100}%"
			style:opacity={Math.min(progress(t, 0.2, 0.2), 1 - progress(t, 4.23, 0.22))}
		>
			<Walker
				walking={!reduced && ((approach > 0 && approach < 1) || (retreat > 0 && retreat < 1))}
			/>
		</div>
		{#if flight < 1}
			<img
				src={beachBall}
				alt=""
				class="absolute w-[11%] -translate-1/2"
				style:left="{(ballX / 70) * 100}%"
				style:top="{ballY * 2}%"
				style:rotate="{flight * 490}deg"
			/>
		{/if}
	{/if}
	{#if splash > 0 && splash < 1}
		<svg
			class="absolute inset-0 size-full overflow-visible"
			viewBox="0 0 70 50"
			shape-rendering="crispEdges"
			fill="var(--port-reflection)"
		>
			<g transform="translate(107.5 60.5)" opacity={1 - splash ** 2}>
				{#each droplets as [dx, dy] (dx)}
					<rect
						x={Math.round(dx * splash)}
						y={Math.round(-4 * dy * splash * (1 - splash))}
						width="2"
						height="2"
					/>
				{/each}
				<g transform="scale({0.3 + splash * 1.4} 1)">
					<path d="M-11 0h7v1h-7zM3 0h8v1H3zM-7 2H7v1H-7z" />
					<path fill="var(--port-foam)" d="M-6 -2H6v1H-6zM-13 1h2v1h-2zm24 0h2v1h-2z" />
				</g>
			</g>
		</svg>
	{/if}
</div>
