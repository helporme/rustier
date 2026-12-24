<script lang="ts" module>
	import grain from '#lib/assets/crt-grain.png';
	import poster from '#lib/assets/terminal-poster.webp';
	import { pose, phase, glassPath, panelPose } from './projection';
	import ParticleSource from './particles/source.svelte';
	import AddressSource from './address-source.svelte';
	import type { ParticleExample } from './particles/example.svelte';
	import TerminalBase from './terminal-base.svelte';
	import { innerWidth, innerHeight } from 'svelte/reactivity/window';
	import { prefersReducedMotion } from 'svelte/motion';
	import type { Snippet } from 'svelte';
</script>

<script lang="ts">
	let {
		progress,
		center,
		burst,
		hardwareVisible,
		config,
		desktop,
		address = $bindable(),
		particles,
		example
	}: {
		progress: number;
		center: number;
		burst: number;
		hardwareVisible: boolean;
		config?: Snippet;
		desktop: boolean;
		address: string;
		particles: boolean;
		example: ParticleExample;
	} = $props();
	const id = $props.id();
	let model = $state.raw<Awaited<ReturnType<typeof import('./model').createModel>>>();
	let width = $state(0);
	let ready = $state(false);
	const rotation = $derived(phase(progress, 0, 0.46));
	const live = $derived(ready && desktop);
	const view = $derived(pose(live && !config ? rotation : 0));
	const tracking = $derived(live && hardwareVisible && burst > 0 && !prefersReducedMotion.current);
	let pointer = $state.raw({ x: 0, y: 0 });
	const panel = $derived(panelPose(burst, pointer));
	const screen = $derived(view.screen);
	const zoom = $derived(config ? 1 : 1 + 0.54 * phase(progress, 0.06, 0.83));
	const fade = $derived(phase(progress, 0.43, 0.93));
	// Resize while the editor covers the canvas, not on the frame that
	// builds the internal parts. Keep the same buffer across all editors.
	const wide = $derived(fade === 1 || burst > 0);
	const expand = $derived(phase(progress, 0.38, 1));
	const reveal = $derived(phase(expand, 0.55, 1));

	// Keep text on the glass through the turn. Then unfold both together.
	const offset = 'min(19.32vw,19.78rem)';
	const scale = $derived(1 - expand);
	const originX = $derived((0.5 + (screen.left - 0.5) * zoom) * 100 * scale);
	const originY = $derived((0.35 + (screen.top - 0.35) * zoom) * 100 * scale);
	const stretchX = $derived(screen.a * scale * zoom + expand);
	const stretchY = $derived(screen.d * scale * zoom + expand);
	const editorTransform = $derived(
		`matrix(${stretchX},${screen.b * scale * zoom},${screen.c * scale * zoom},${stretchY},0,0)`
	);
	function mount(canvas: HTMLCanvasElement) {
		if (!desktop || !canvas.getContext('webgl2', { alpha: true, antialias: true })) return;
		let disposed = false;
		const lost = () => {
			ready = false;
		};
		const restored = () => {
			ready = true;
		};
		canvas.addEventListener('webglcontextlost', lost);
		canvas.addEventListener('webglcontextrestored', restored);
		void import('./model')
			.then(({ createModel }) => createModel(canvas))
			.then((instance) => {
				if (disposed) {
					instance.dispose();
					return;
				}
				model = instance;
				ready = true;
			})
			.catch(() => {
				ready = false;
			});
		return () => {
			disposed = true;
			canvas.removeEventListener('webglcontextlost', lost);
			canvas.removeEventListener('webglcontextrestored', restored);
			model?.dispose();
			model = undefined;
			ready = false;
		};
	}
	function trackPointer() {
		if (!tracking) return;
		let frame = 0;
		let last = 0;
		let target = { x: 0, y: 0 };
		function aim(x: number, y: number) {
			target = { x, y };
			if (frame) return;
			last = performance.now();
			frame = requestAnimationFrame(update);
		}
		function move(event: PointerEvent) {
			if (event.pointerType === 'touch') return;
			aim(
				(event.clientX * 2) / window.innerWidth - 1,
				(event.clientY * 2) / window.innerHeight - 1
			);
		}
		function update(now: number) {
			const dx = target.x - pointer.x;
			const dy = target.y - pointer.y;
			if (Math.hypot(dx, dy) < 0.002) {
				pointer = target;
				frame = 0;
				return;
			}
			// Cap the step so a suspended tab resumes without jumping.
			const elapsed = Math.max(0, Math.min(now - last, 32));
			last = now;
			const blend = 1 - Math.exp(-elapsed / 95);
			pointer = { x: pointer.x + dx * blend, y: pointer.y + dy * blend };
			frame = requestAnimationFrame(update);
		}
		function reset() {
			aim(0, 0);
		}
		document.documentElement.addEventListener('pointerenter', move);
		window.addEventListener('pointermove', move, { passive: true });
		document.documentElement.addEventListener('pointerleave', reset);
		window.addEventListener('blur', reset);
		return () => {
			document.documentElement.removeEventListener('pointerenter', move);
			window.removeEventListener('pointermove', move);
			document.documentElement.removeEventListener('pointerleave', reset);
			window.removeEventListener('blur', reset);
			cancelAnimationFrame(frame);
			pointer = { x: 0, y: 0 };
		};
	}
	function renderFrame() {
		if (!model || !ready || !width) return;
		const hardware = !!config || burst > 0;
		model.draw(
			view,
			width,
			burst,
			innerWidth.current ?? width,
			innerHeight.current ?? width,
			wide,
			hardware,
			pointer
		);
	}
</script>

<svelte:head>
	<link rel="preload" as="image" href={poster} media="(min-width: 64rem)" fetchpriority="high" />
</svelte:head>

<figure
	aria-label={config
		? 'Bundler configuration'
		: particles
			? 'Particle simulation source'
			: 'IPv6 example'}
	class="@container relative mx-auto aspect-square w-full max-w-[84svh] min-w-0"
	data-waiting={burst > 0 && (!live || !width)}
	style:transform={`translateX(calc(-1 * ${center} * min(19.32vw,19.78rem)))`}
	bind:clientWidth={width}
>
	<div
		class="pointer-events-none absolute inset-0 origin-[50%_35%]"
		hidden={fade === 1}
		style:opacity={(1 - fade) * (1 - phase(burst, 0, 0.1))}
		style:transform={`scale(${zoom})`}
	>
		<TerminalBase shadow={view.shadow} />
	</div>
	<canvas
		class="pointer-events-none absolute top-1/2 left-1/2 origin-[50%_35%] -translate-1/2"
		style:width={wide ? '100vw' : '100%'}
		style:height={wide ? '100dvh' : '100%'}
		style:opacity={1 - fade}
		style:transform={`scale(${zoom})`}
		hidden={!live}
		aria-hidden="true"
		{@attach mount}
		{@attach trackPointer}
		{@attach renderFrame}
	></canvas>
	<div
		class="absolute inset-0"
		style:transform={burst
			? `translate(${panel.x * 100}vw,${panel.y * 100}dvh) rotate(${panel.angle}rad) scale(${panel.scale})`
			: undefined}
	>
		<div
			class="pointer-events-none absolute inset-0 origin-[50%_35%]"
			style:opacity={1 - fade}
			style:transform={`scale(${zoom})`}
			hidden={fade === 1}
		>
			<img
				src={poster}
				alt="Vintage desktop computer"
				class="absolute inset-0 w-full"
				hidden={live}
				loading="lazy"
				fetchpriority="high"
			/>
		</div>
		<svg
			aria-hidden="true"
			viewBox="0 0 1254 1254"
			preserveAspectRatio="none"
			class="pointer-events-none absolute overflow-visible"
			style:left={`calc(${expand} * (50% - ${offset}))`}
			style:top={`calc(${expand} * (50% - 50dvh))`}
			style:width={`calc(${100 * scale}% + ${expand * 50}vw)`}
			style:height={`calc(${100 * scale}% + ${expand * 100}dvh)`}
		>
			<defs>
				<path id="{id}-glass" d={glassPath(view, zoom, expand)} />
				<pattern id="{id}-grain" patternUnits="userSpaceOnUse" width="96" height="96">
					<image href={grain} width="96" height="96" />
				</pattern>
			</defs>
			<use href="#{id}-glass" class="fill-editor-paper stroke-key" stroke-width={4 * (1 - fade)} />
			{#if fade < 1}
				<use href="#{id}-glass" fill="url(#{id}-grain)" opacity={0.045 * (1 - fade)} />
			{/if}
		</svg>
		<div
			inert={expand < 0.98}
			style:--reveal={reveal}
			style:--gutter={expand}
			style:--text-code--line-height={1.25 + expand * 0.3}
			style:--text-code={`calc(${1.6 * scale}cqw + ${expand} * var(${config ? '--config-code' : '--expanded-code'}))`}
			style:transform={editorTransform}
			style:left={`calc(${originX}% + ${expand} * (50% - ${offset} + .6vw))`}
			style:top={`calc(${originY}% + ${expand} * (50% - 50dvh + 0.5rem))`}
			style:width={`calc((${43.7 * screen.a * zoom * scale}% + ${expand * 48.4}vw) / ${stretchX})`}
			style:height={`calc((${36 * screen.d * zoom * scale}% + ${expand} * (100dvh - 1rem)) / ${stretchY})`}
			class="terminal-screen absolute flex origin-top-left flex-col overflow-hidden text-code text-key"
		>
			{#if config}
				{@render config()}
			{:else if particles}
				<ParticleSource {example} />
			{:else}
				<AddressSource bind:address />
			{/if}
		</div>
	</div>
</figure>

<style>
	/* The closed poster cannot stand in for the exploded view. Reveal the
	   mesh and the live glass together when the first frame is available. */
	figure[data-waiting='true'] {
		opacity: 0;
		visibility: hidden;
	}
	@media (prefers-reduced-motion: no-preference) {
		figure[data-waiting='false'] {
			transition: opacity 240ms ease-out;
		}
	}
</style>
