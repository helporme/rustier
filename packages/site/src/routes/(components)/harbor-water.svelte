<script lang="ts" module>
	// The skyline ends on row 63. Compress its reflection into broken horizontal slices.
	const reflections = [
		[0, 0, 0.8],
		[1, 1, 0.62],
		[2, -2, 0.54],
		[3, 0, 0.39],
		[5, 3, 0.32],
		[6, -2, 0.24],
		[8, -4, 0.18],
		[11, 5, 0.14]
	];

	// Vary the span and spacing with distance. Each layer moves as a single path.
	function ripples(phase: number) {
		let troughs = '';
		let crests = '';
		for (let i = 0; i < 53; i++) {
			const y = 1 + ((i * 7 + phase * 11) % 20);
			const x = (i * 137 + phase * 83 + i * i * (phase + 5)) % 480;
			const span = 2 + Math.floor(((i * 5 + phase * 3) % 11) * (0.25 + y / 16));
			if (Math.abs(x + span / 2 - 185) < 14) continue;
			troughs += `M${x} ${y}h${span}v1H${x}z`;
			if (i % 3 !== 0) {
				const tip = x + Math.floor(span / 3);
				crests += `M${tip} ${y - 1}h${Math.ceil(span * 0.55)}v1H${tip}z`;
			}
		}
		return { troughs, crests };
	}
	const currents = [0, 1, 2].map(ripples);
</script>

<svg
	class="absolute bottom-0 h-(--water) w-full"
	viewBox="0 0 480 21"
	preserveAspectRatio="none"
	shape-rendering="crispEdges"
>
	<defs>
		<linearGradient id="harbor-depth" x2="0" y2="1">
			<stop stop-color="var(--port-water)" />
			<stop offset=".46" stop-color="var(--port-waves)" />
			<stop offset="1" stop-color="var(--port-deep)" />
		</linearGradient>
		<radialGradient id="harbor-light" cx="50%" cy="0" r="95%">
			<stop stop-color="var(--port-glints)" />
			<stop offset=".27" stop-color="var(--port-ripples)" stop-opacity=".82" />
			<stop offset=".56" stop-color="var(--port-ripples)" stop-opacity="0" />
		</radialGradient>
	</defs>
	<path fill="url(#harbor-depth)" d="M0 0h480v21H0z" />
	<path fill="url(#harbor-light)" d="M82 0h206v31H82z" />
	{#each reflections as [row, shift, opacity] (row)}
		<svg y={row} width="480" height="1" overflow="hidden" {opacity}>
			<use href="#harbor-skyline" transform={`translate(${shift} ${31.5 - row}) scale(1 -.5)`} />
		</svg>
	{/each}
	<g class="hidden dark:block" fill="var(--port-windows)" opacity=".75">
		<path
			class="shine"
			style="--period: 2.4s; --delay: -2s"
			d="M68 2h3v1h-3zm2 2h2v1h-2zm-4 3h4v1h-4zM115 3h6v1h-6zm3 2h2v1h-2zm-2 2h3v1h-3zM214 1h2v1h-2zm1 3h4v1h-4zM307 1h4v1h-4zm1 2h6v1h-6zm-2 2h4v1h-4zm3 3h2v1h-2zm-5 2h5v1h-5zM381 2h3v1h-3zm-2 3h4v1h-4zM457 4h3v1h-3zm3 3h2v1h-2z"
		/>
		<path
			class="shine"
			style="--period: 3.2s; --delay: -5.8s"
			d="M25 2h3v1h-3zM94 3h4v1h-4zm-2 3h4v1h-4zM161 1h3v1h-3zm-2 3h4v1h-4zM300 4h4v1h-4zm-2 2h2v1h-2zM335 2h3v1h-3zm-2 2h2v1h-2zm2 3h4v1h-4zM391 1h6v1h-6zm3 2h2v1h-2zm-3 3h4v1h-4zm4 2h4v1h-4z"
		/>
		<path
			class="shine"
			style="--period: 1.9s; --delay: -0.5s"
			d="M27 5h3v1h-3zm-2 3h2v1h-2zM73 1h2v1h-2zM130 3h2v1h-2zM119 10h4v1h-4zM317 2h2v1h-2zm-3 2h4v1h-4zM355 1h3v1h-3zm2 2h2v1h-2zm-3 3h4v1h-4zm-2 3h3v1h-3zM388 4h2v1h-2zm-2 4h4v1h-4zM418 2h3v1h-3zm-1 2h4v1h-4zm2 4h3v1h-3z"
		/>
	</g>
	<g class="origin-[185px_0] dark:scale-x-75">
		<path
			fill="var(--port-glints)"
			opacity=".8"
			d="M171 0h26v1h-26zM167 2h9v1h-9zm12 0h24v1h-24zM173 4h15v1h-15zm18 0h8v1h-8zM164 6h5v1h-5zm9 0h24v1h-24zM160 9h11v1h-11zm15 0h16v1h-16zm20 0h13v1h-13zM169 11h30v1h-30zM154 13h8v1h-8zm15 0h14v1h-14zm23 0h16v1h-16zM161 16h12v1h-12zm19 0h21v1h-21zM175 19h11v1h-11zm14 0h16v1h-16z"
		/>
		<g fill="var(--port-reflection)">
			<path
				d="M175 0h19v1h-19zM179 1h10v1h-10zM175 3h16v1h-16zM183 4h11v1h-11zM179 6h9v1h-9zM183 8h13v1h-13zM172 11h9v1h-9zm12 0h7v1h-7zM180 14h12v1h-12zM175 17h15v1h-15z"
			/>
			<path
				class="shine"
				style="--period: 2.3s; --delay: -1s"
				d="M169 1h8v1h-8zM179 2h15v1h-15zM171 5h16v1h-16zM189 7h10v1h-10zM177 9h12v1h-12zM165 12h7v1h-7zm11 0h10v1h-10zM187 15h15v1h-15zM166 18h13v1h-13zm17 1h11v1h-11z"
			/>
			<path
				class="shine"
				style="--period: 1.8s; --delay: -3s"
				d="M192 1h7v1h-7zM175 4h7v1h-7zM187 5h6v1h-6zM172 7h13v1h-13zm18 3h7v1h-7zM181 13h18v1h-18zM170 15h11v1h-11zM195 17h7v1h-7zM177 20h15v1h-15z"
			/>
		</g>
	</g>
</svg>
{#each currents as { troughs, crests }, i (i)}
	<svg
		class="current absolute bottom-0 h-(--water) w-full"
		viewBox="0 0 480 21"
		preserveAspectRatio="none"
		shape-rendering="crispEdges"
		style:--period="{3.1 + i * 0.9}s"
		style:--delay="{-i * 2.4}s"
	>
		<path d={troughs} fill="var(--port-pier)" opacity=".35" />
		<path d={crests} fill="var(--port-ripples)" opacity=".64" />
	</svg>
{/each}

<style>
	@media (prefers-reduced-motion: no-preference) {
		.current {
			animation: current var(--period) ease-in-out var(--delay) infinite alternate;
		}
		.shine {
			animation: shine var(--period) ease-in-out var(--delay) infinite alternate;
		}
	}
	@keyframes current {
		from {
			transform: translateX(-3px);
			opacity: 0.68;
		}
		to {
			transform: translateX(3px);
		}
	}
	@keyframes shine {
		from {
			opacity: 0.18;
		}
		to {
			opacity: 0.88;
		}
	}
</style>
