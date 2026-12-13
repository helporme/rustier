<script lang="ts" module>
	import type { Snippet } from 'svelte';
	import ship from '#lib/assets/cargo-ship.svg';
	import crane from '#lib/assets/port-crane.svg';
	import HarborWater from './harbor-water.svelte';
</script>

<script lang="ts">
	let { pier = false, onCrane }: { pier?: boolean; onCrane?: Snippet } = $props();
</script>

{#snippet dockCrane(position: string, visitor?: Snippet)}
	<div class={['absolute bottom-0 aspect-[7/5]', position]}>
		<img src={crane} alt="" class="h-full dark:brightness-70 dark:hue-rotate-[-28deg]" />
		<svg class="absolute top-full w-full" viewBox="0 0 70 14" fill="var(--port-quay)">
			<path
				opacity=".6"
				d="M8 0h26v1H8zM10 1h6v1h-6zm17 0h5v1h-5zM8 3h7v1H8zm18 0h8v1h-8zM13 5h6v1h-6zm11 0h5v1h-5z"
			/>
			<g opacity=".56">
				<path
					class="shimmer"
					d="M12 2h3v1h-3zm16 0h3v1h-3zM10 6h7v1h-7zm13 1h8v1h-8zM12 9h15v1H12zm4 2h8v1h-8z"
				/>
			</g>
		</svg>
		{@render visitor?.()}
	</div>
{/snippet}

<div
	aria-hidden="true"
	class="night-sky pointer-events-none absolute inset-0 -z-10 hidden dark:block"
>
	<svg class="starlight w-full" fill="var(--port-reflection)">
		<defs>
			<pattern id="harbor-stars" patternUnits="userSpaceOnUse" width="526" height="307">
				<path
					opacity=".32"
					d="M22 18h2v2h-2zM118 86h2v2h-2zM208 52h3v3h-3zM265 171h2v2h-2zM492 67h2v2h-2zM91 245h3v3h-3zM41 152h2v2h-2zM161 179h2v2h-2zM305 270h2v2h-2zM452 212h3v3h-3zM383 105h2v2h-2zM491 280h2v2h-2zM354 34h2v2h-2z"
				/>
				<path
					opacity=".62"
					d="M63 84h2v2h-2zM146 39h2v2h-2zM219 121h2v2h-2zM409 162h2v2h-2zM16 209h2v2h-2zM116 278h2v2h-2zM313 59h2v2h-2zM497 124h2v2h-2zM368 244h2v2h-2zM198 229h2v2h-2z"
				/>
			</pattern>
			<radialGradient id="harbor-halo">
				<stop stop-color="var(--port-reflection)" stop-opacity=".75" />
				<stop offset=".3" stop-color="var(--port-reflection)" stop-opacity=".18" />
				<stop offset="1" stop-color="var(--port-reflection)" stop-opacity="0" />
			</radialGradient>
			<path id="harbor-spark" d="M-1 -4h2v3h3v2H1v3h-2V1h-3v-2h3z" />
		</defs>
		<rect width="100%" height="100%" fill="url(#harbor-stars)" />
		{#each [[4, 25], [2, 67], [23, 7], [47, 33], [58, 12], [76, 4], [97, 47], [94, 85], [69, 92], [41, 88], [16, 95]] as [x, y], i (x)}
			<g class:twinkle={i % 3 !== 1} style:--period="{4 + (x % 5)}s" style:--offset="{-i * 1.37}s">
				{#if i % 3 !== 1}
					<circle cx="{x}%" cy="{y}%" r="15" fill="url(#harbor-halo)" />
				{/if}
				<use href="#harbor-spark" x="{x}%" y="{y}%" />
			</g>
		{/each}
	</svg>
</div>

<div
	aria-hidden="true"
	class:pier
	class="harbor pointer-events-none absolute inset-x-0 bottom-0 -z-10 h-(--port) select-none"
>
	<div class="sky absolute inset-x-0 bottom-0 h-[160%] dark:hidden"></div>
	<div class="scene">
		<svg class="absolute inset-0 size-full" viewBox="0 0 480 80" preserveAspectRatio="none">
			<path
				class="dark:hidden"
				transform="translate(0 -4)"
				fill="var(--port-clouds)"
				d="M170 58V49H171V46H172V44H174V42H176V40H178V39H181V38H190V39H193V40H195V42H197V44H199V46H200V49H201V64H170Z"
			/>
			<g class="hidden dark:block" fill="var(--port-reflection)">
				<path
					transform={pier ? 'translate(0 11)' : undefined}
					d="M183 9h6v1h-3v2h-2v2h-1v6h1v2h2v2h3v1h6v-1h2v2h-2v2h-3v1h-9v-1h-3v-2h-2v-3h-1v-8h1v-2h2v-2h3z"
				/>
				{#each Array(48).keys() as i (i)}
					<rect
						x={(i * 73 + 11) % 479}
						y={2 + ((i * 23 + i * i) % 37)}
						width="1"
						height="1"
						opacity={0.3 + (i % 4) * 0.15}
					/>
				{/each}
			</g>
		</svg>
		<svg
			class="stars absolute top-0 hidden h-1/2 w-full dark:block"
			viewBox="0 0 480 40"
			preserveAspectRatio="none"
			fill="var(--port-reflection)"
		>
			{#each [[38, 12], [114, 22], [156, 8], [199, 14], [249, 27], [294, 6], [361, 14], [440, 9]] as [x, y], i (x)}
				<g
					transform={`translate(${x} ${y})`}
					class:twinkle={i % 2 === 0}
					style:--period="{4 + (x % 5)}s"
					style:--offset="{-i * 0.87 - 2}s"
				>
					{#if i % 2 === 0}
						<circle cx=".5" cy=".5" r="8" fill="url(#harbor-halo)" />
					{/if}
					<path d="M0 -2h1v2h2v1H1v2H0V1h-2V0h2z" />
				</g>
			{/each}
		</svg>
		<svg
			class="meteor absolute top-[3%] left-[68%] hidden h-[10%] w-[5%] opacity-0 dark:block"
			viewBox="0 0 24 8"
			preserveAspectRatio="none"
			fill="var(--port-reflection)"
		>
			<path d="M0 6h3v2H0zM3 5h4v1H3z" />
			<path opacity=".6" d="M7 4h3v1H7zm3-1h4v1h-4z" />
			<path opacity=".3" d="M14 2h3v1h-3zm3-1h3v1h-3zm4-1h2v1h-2z" />
		</svg>
		<svg
			class="clouds absolute top-[18.75%] h-[32.5%] w-full dark:opacity-40"
			viewBox="0 15 480 26"
			preserveAspectRatio="none"
			fill="var(--port-clouds)"
		>
			<path
				d="M42 20H51V18H56V17H60V15H72V16H78V18H88V19H102V21H42Z M104 21h7v1h-7zM139 34h10v-2h6v-2h4v-1h11v1h6v2h9v1h8v2h-54zM269 25h10v-2h14v-2h7v-2h10v-1h10v2h4v1h9v2h10v1h9v2h-83zM374 38h9v-1h7v-2h9v-1h8v2h6v1h11v2h-50z"
			/>
		</svg>
		<svg
			class="gulls absolute top-[19%] left-[43%] h-[15%] w-[6.25%] fill-rust dark:hidden"
			viewBox="0 0 30 12"
			preserveAspectRatio="none"
		>
			<path
				d="M0 4h2v1H0zm2 1h2v1H2zm2-1h2v1H4zM10 9h2v1h-2zm2 1h2v1h-2zm2-1h2v1h-2zM20 0h2v1h-2zm2 1h2v1h-2zm2-1h2v1h-2z"
			/>
		</svg>
	</div>
	<svg class="scene" viewBox="0 4 480 80" preserveAspectRatio="none">
		<g id="harbor-skyline">
			<path
				fill="var(--port-distant)"
				d="M0 50h20v-3h14v-4h21v6h6v-4h12v-8h4v-3h1v3h3v7h6v7h10v-4h14v-6h10v-3h9v3h5v9h21v2h8v-4h10v3h4v6h21v-9h9v-3h4v-8h3v8h2v7h9v-2h18v-6h8v-6h8v3h4v8h26v-5h12v-9h3v-2h8v9h4v6h17v-6h13v-2h7v5h9v5h8v-6h16v6h23v-7h13v-1h20v9h27v-4h23V80H0Z"
			/>
			<path
				fill="var(--port-city)"
				d="M0 53h21v-8h13v11h19v-7h8v4h14v-4h13v-6h5v-2h5v12h14v-6h12v9h16v-4h13v2h7v4h17v3h18v-6h9v-3h11v3h10v1h20v-5h11v4h12v-4h28v-4h5v-2h10v6h6V40h2v11h12v-4h6v-2h8v9h14v-6h16v5h13v-9h15v3h7v8h23v-8h9v-2h8v5h28v-3h12V80H0Z"
			/>
			<path
				fill="var(--port-windows)"
				d="M92 46h4v1h-4zM115 50h2v1h-2zm4 0h2v1h-2zM142 54h8v1h-8zM301 48h6v1h-6zM330 48h5v1h-5zM381 47h4v1h-4zM388 47h2v1h-2z"
			/>
			<path
				fill="var(--port-shore)"
				d="M0 59h35v-4h29v4h29v-3h7v2h27v-1h22v4h39v-1h22v-3h9v4h87v-4h38v-2h13v3h34v-2h24v3h22v-6h35v4h8V80H0Z"
			/>
			<g class="hidden dark:block" fill="var(--port-windows)">
				<path
					d="M23 47h2v1h-2zm4 0h2v1h-2zm1 3h2v1h-2zM66 51h2v1h-2zm6 0h2v1h-2zM96 50h1v2h-1zm5 3h2v1h-2zM117 47h3v1h-3zm5 0h2v1h-2zM134 56h2v1h-2zM161 57h3v1h-3zM196 58h4v1h-4zM215 53h1v2h-1zM263 53h3v1h-3zM308 38h2v2h-2zm4 0h2v2h-2zm-4 4h2v2h-2zM314 52h3v1h-3zM335 49h2v1h-2zm4 0h2v1h-2zm0 3h2v1h-2zM355 52h3v1h-3zM393 52h2v1h-2zm4 0h2v1h-2zM418 57h3v1h-3zM457 51h5v1h-5z"
				/>
			</g>
		</g>
	</svg>
	<div class="scene">
		<HarborWater />
	</div>
	<div class="absolute inset-x-0 bottom-(--water) h-[62%]">
		{@render dockCrane('-left-[3%] h-[78%] sm:left-[3%] sm:h-full', onCrane)}
		{@render dockCrane('left-[18%] hidden h-[64%] opacity-70 lg:block')}
		{@render dockCrane('right-0 h-[88%] -scale-x-100 sm:right-[6%] sm:h-[96%]')}
	</div>
	<div class="ship absolute">
		<svg class="absolute bottom-0 w-full overflow-visible" viewBox="196 69 104 10">
			<path
				fill="var(--port-quay)"
				opacity=".8"
				d="M215 70h71v1h-71zM213 71h77v1h-77zM218 72h66v1h-66zM212 73h12v1h-12zm14 0h63v1h-63zM220 75h25v1h-25zm27 0h36v1h-36zM226 77h17v1h-17zm25 0h20v1h-20z"
			/>
			<g opacity=".66">
				<g class="shimmer" fill="var(--port-windows)">
					<path
						d="M217 72h9v1h-9zm23 0h14v1h-14zm33 0h10v1h-10zM219 74h6v1h-6zm15 0h17v1h-17zm33 0h10v1h-10zM242 76h13v1h-13zm19 1h7v1h-7zM249 78h5v1h-5z"
					/>
					<path
						fill="var(--port-reflected-cargo)"
						d="M232 73h10v1h-10zm26 0h16v1h-16zM255 76h9v1h-9zM230 77h7v1h-7z"
					/>
				</g>
			</g>
			<g fill="var(--port-foam)">
				<path d="M207 70h10v1h-10zm76 1h10v1h-10zm7-2h6v1h-6zM200 72h13v1h-13z" />
			</g>
		</svg>
		<svg
			class="wake absolute bottom-0 w-full overflow-visible"
			viewBox="196 69 104 10"
			fill="var(--port-foam)"
		>
			<path
				d="M188 73h8v1h-8zm10 0h6v1h-6zM202 71h8v1h-8zM210 69h6v1h-6zM189 76h11v1h-11zm15-2h15v1h-15zM287 73h6v1h-6zm9-3h3v1h-3z"
			/>
		</svg>
		<img src={ship} alt="" class="relative w-full [image-rendering:pixelated]" />
	</div>
	<div class="quay absolute bottom-0 left-0 h-[7%] w-[15%]"></div>
	<div class="quay absolute right-0 bottom-0 h-[7%] w-[16%]"></div>
</div>

<style>
	.harbor {
		/* The water occupies the last 21 of the scene’s 80 rows. */
		--water: 26.25%;
	}
	.sky {
		background: linear-gradient(
			transparent,
			var(--port-sky) 37%,
			var(--port-dusk) 62%,
			var(--port-horizon) 88%
		);
	}
	.night-sky {
		background: linear-gradient(
			transparent,
			var(--port-midnight) 35%,
			var(--port-sky) calc(100% - var(--port)),
			var(--port-dusk) calc(100% - 0.6 * var(--port)),
			var(--port-horizon) calc(100% - 0.18 * var(--port))
		);
	}
	.starlight {
		height: calc(100% - var(--port));
		/* Keep the sky clear behind the copy, even when the editor stacks. */
		mask-image:
			linear-gradient(to bottom, black, transparent 12%, transparent 78%, black),
			linear-gradient(to right, black, transparent 10%, transparent 90%, black);
	}
	@media (width >= 48rem) {
		.starlight {
			mask-image:
				linear-gradient(to bottom, black, transparent 22%, transparent 72%, black),
				linear-gradient(
					to right,
					black,
					transparent max(6%, 50% - 36rem),
					transparent 43%,
					black 50%
				);
		}
	}
	.scene {
		position: absolute;
		bottom: 0;
		left: 50%;
		translate: -50%;
		height: 100%;
		width: max(100%, calc(var(--port) * 5.6));
	}
	svg {
		shape-rendering: crispEdges;
	}
	.pier .ship {
		left: 70%;
		--pixel: 2px;
	}
	.pier .gulls {
		left: 26%;
	}
	@media (width < 48rem) {
		.pier .ship {
			display: none;
		}
	}
	.quay {
		background: var(--port-quay);
		border-top: 3px solid var(--port-pier);
	}
	.quay::before {
		content: '';
		position: absolute;
		bottom: 100%;
		left: 82%;
		width: 8%;
		height: 100%;
		background: var(--port-pier);
	}
	.ship {
		/* Match the 104 × 34 sprite to the 80-row harbor in whole pixels. */
		--pixel: 2px;
		left: 50%;
		@supports (width: round(1px, 1px)) {
			--pixel: max(2px, round(var(--port) / 80, 1px));
			left: round(50%, var(--pixel));
		}
		bottom: var(--pixel);
		width: calc(104 * var(--pixel));
		margin-left: calc(-52 * var(--pixel));
	}
	@media (prefers-reduced-motion: no-preference) {
		.ship {
			animation: drift 11s ease-in-out infinite alternate;
		}
		.ship img {
			animation: bob 2.4s ease-in-out infinite alternate;
		}
		.clouds {
			animation: breeze 29s ease-in-out -10s infinite alternate;
		}
		.gulls {
			animation: glide 22s ease-in-out infinite;
		}
		.shimmer {
			animation: glimmer 2.2s ease-in-out infinite alternate;
		}
		.wake {
			animation: wake 1.8s ease-in-out infinite;
		}
		.meteor {
			animation: shoot 18s linear 4s infinite;
		}
		.twinkle {
			animation: twinkle var(--period) ease-in-out var(--offset) infinite;
		}
	}
	@keyframes twinkle {
		0%,
		100% {
			opacity: 0.42;
		}
		34% {
			opacity: 1;
		}
		62% {
			opacity: 0.45;
		}
		77% {
			opacity: 0.6;
		}
	}
	@keyframes drift {
		from {
			transform: translateX(-10%);
		}
		to {
			transform: translateX(14%);
		}
	}
	@keyframes bob {
		from {
			transform: translateY(calc(-1 * var(--pixel)));
		}
		to {
			transform: translateY(var(--pixel));
		}
	}
	@keyframes breeze {
		from {
			transform: translateX(-5%);
		}
		to {
			transform: translateX(5%);
		}
	}
	@keyframes glide {
		0%,
		100% {
			transform: translate(-45%, 0);
		}
		27% {
			transform: translate(60%, -38%);
		}
		52% {
			transform: translate(150%, 12%);
		}
		78% {
			transform: translate(40%, 48%);
		}
	}
	@keyframes wake {
		0% {
			opacity: 0;
		}
		32% {
			opacity: 0.9;
		}
		100% {
			transform: translateX(-5%);
			opacity: 0;
		}
	}
	@keyframes shoot {
		0% {
			transform: translate(0, 0);
			opacity: 0;
		}
		3% {
			opacity: 1;
		}
		10%,
		100% {
			transform: translate(-300%, 300%);
			opacity: 0;
		}
	}
	@keyframes glimmer {
		from {
			opacity: 0.45;
		}
		to {
			opacity: 1;
		}
	}
</style>
