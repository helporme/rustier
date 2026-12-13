<script lang="ts" module>
	import { resolve } from '$app/paths';
	import { ArrowLeft } from '@lucide/svelte';
	import { Button } from '#lib/ui/components/button';
	import beachBall from '#lib/assets/beach-ball.svg';
	import dock from '#lib/assets/breakwater.svg';
	import Walker from './walker.svelte';
	import CraneFinale from './crane-finale.svelte';
	import plank from '#lib/assets/crab-paddle.svg';
	import Harbor from '../harbor.svelte';
	import SiteHeader from '../site-header.svelte';
	import Cargo from './cargo.svelte';
	import { CargoBreak, paddleToss } from './game.svelte';

	const fragments = [
		[-53, 26],
		[-32, -25],
		[-19, 40],
		[16, -24],
		[35, 18],
		[54, -8]
	];
</script>

<script lang="ts">
	const game = new CargoBreak();
	const ready = $derived(game.phase === 'ready');
	const show = $derived(game.celebrating && !game.reducedMotion);
	const restored = $derived(ready || game.phase === 'returning' || game.phase === 'gone');
</script>

<svelte:window
	onkeydown={game.key}
	onkeyup={game.key}
	onblur={game.releaseKeys}
	onpointerdown={game.move}
	onpointermove={game.move}
/>

<div
	{@attach game.attach}
	class="frame relative flex min-h-dvh flex-col overflow-clip bg-rust-surface text-on-ink-surface"
	class:active={game.active}
	class:dark={show}
	style:color-scheme={show ? 'dark' : undefined}
>
	<SiteHeader />
	<main class="relative isolate flex grow flex-col text-center">
		<h1 class="sr-only">404 – Page not found</h1>
		<div
			class="landscape pointer-events-none absolute inset-0 -z-10 select-none"
			aria-hidden="true"
		>
			<Harbor pier>
				{#snippet onCrane()}
					{#if game.phase === 'crane'}
						<CraneFinale time={game.elapsed} reduced={game.reducedMotion} />
					{/if}
				{/snippet}
			</Harbor>
			{#if show}
				<canvas {@attach game.sky} class="absolute inset-0 size-full [image-rendering:pixelated]"
				></canvas>
			{/if}
		</div>
		<div class="station relative mx-auto flex w-[min(94%,64rem,130svh)] grow flex-col">
			<div class="clearance shrink-0"></div>
			<div class="court relative flex grow flex-col" role="region" aria-label="Cargo Break">
				<div class="stack pointer-events-none select-none" aria-hidden="true">
					<Cargo {game} />
				</div>
				<div class="menu relative mx-auto w-full px-1">
					<h2
						class:invisible={!restored}
						class="font-brand text-[clamp(2.5rem,min(13.5vw,7.6svh),5rem)] leading-[0.95]"
					>
						Page not found
					</h2>
					<div class="actions mt-6">
						<Button data-home href={resolve('/')} size="lg" class="min-w-40">
							<ArrowLeft class="size-4" aria-hidden="true" />Back home
						</Button>
					</div>
				</div>
			</div>
		</div>
		<div class="deck shrink-0" style:background-image={`url("${dock}")`}></div>
		<span class="sr-only" role="status">
			{#if game.active}{game.lives} lives left
			{:else if game.phase === 'gone'}Game over
			{:else if game.celebrating}Cargo cleared!{/if}
		</span>
	</main>
	<div class="pointer-events-none absolute inset-0 bottom-(--deck) select-none">
		{#each game.impacts as hit (hit)}
			<div
				class="absolute motion-reduce:hidden"
				aria-hidden="true"
				style:left="{hit.x}px"
				style:top="{hit.y}px"
			>
				{#each fragments as [dx, dy] (dx)}
					<span
						class="fragment absolute size-2 bg-rust even:bg-(--cargo-gold)"
						style:--dx="{dx}px"
						style:--dy="{dy}px"
					></span>
				{/each}
			</div>
		{/each}
		{#if !game.lives}
			<img
				class="discard absolute"
				src={plank}
				alt=""
				style:left="{game.plankOrigin * 100}%"
				style:--delay="{paddleToss.delay}s"
				style:--duration="{paddleToss.duration}s"
				style:--direction={game.plankOrigin > 0.5 ? -1 : 1}
			/>
		{/if}
		{#if game.phase !== 'gone'}
			<div
				data-paddle
				class:invisible={game.inBackground}
				class="paddle absolute bottom-0 -translate-x-1/2"
				style:left={ready ? '50%' : `${game.paddle}px`}
			>
				{#key game.bounces}
					<div class="size-full" class:catching={game.active && game.bounces > 0}>
						{#if ready || game.active || game.phase === 'returning'}
							<img
								src={plank}
								class:unpack={game.phase === 'returning'}
								class="relative z-10 h-1/5 w-full"
								alt=""
							/>
						{/if}
						<div class="absolute inset-x-0 bottom-[-5%] mx-auto w-[81%]">
							<Walker walking={game.walking} />
						</div>
					</div>
				{/key}
				{#if ready}
					<Button
						onclick={game.play}
						variant="ghost"
						aria-label="Play Cargo Break with the crab"
						class="pointer-events-auto absolute inset-0 z-10 size-full cursor-pointer border-0 p-0 hover:bg-transparent active:bg-transparent"
					/>
				{/if}
			</div>
			<img
				data-ball
				class:invisible={game.inBackground}
				src={beachBall}
				alt=""
				class="ball absolute"
				class:served={ready}
				style:left={ready ? '50%' : `${game.x}px`}
				style:top={ready ? undefined : `${game.y}px`}
				style:rotate={ready ? undefined : `${game.spin}deg`}
			/>
		{/if}
	</div>
</div>

<style>
	.frame {
		--port: clamp(9rem, 26svh, 19rem);
		--paddle: clamp(5rem, min(15vw, 18svh), 9rem);
		--deck: clamp(2.5rem, 6.5svh, 4.5rem);
	}
	.landscape {
		bottom: var(--deck);
	}
	.discard {
		width: var(--paddle);
		bottom: 0;
		translate: -50% 0;
		transform: translateX(calc(var(--direction) * min(128%, 25vw))) rotate(180deg);
	}
	.clearance {
		height: clamp(2.75rem, 6.75svh, 5rem);
	}
	.stack {
		margin-top: clamp(2rem, 4.5svh, 5rem);
	}
	.menu {
		margin-top: clamp(1.25rem, 4svh, 3rem);
		padding-bottom: calc(var(--paddle) * 0.9 + 2rem);
	}
	.paddle {
		width: var(--paddle);
		height: calc(var(--paddle) * 0.625);
	}
	.ball {
		width: calc(var(--paddle) * 0.25);
		translate: -50% -50%;
	}
	.served {
		bottom: calc(var(--paddle) * 0.625);
		translate: -50% 0;
	}
	.deck {
		height: var(--deck);
		background-size: auto 100%;
		background-position: center;
	}
	.active .landscape {
		opacity: 0.6;
	}
	.frame.active {
		height: 100dvh;
		touch-action: none;
	}
	.fragment {
		animation: scatter 400ms ease-out forwards;
	}
	@keyframes scatter {
		to {
			transform: translate(var(--dx), var(--dy)) rotate(120deg);
			opacity: 0;
		}
	}
	@media (prefers-reduced-motion: no-preference) {
		.frame {
			transition:
				color 350ms,
				background-color 450ms;
		}
		.landscape {
			transition: opacity 240ms;
		}
		.served {
			animation: toss 1.65s ease-in-out infinite;
		}
		.discard {
			animation: discard var(--duration) linear var(--delay) both;
		}
		.unpack {
			animation: unpack 310ms ease-out 1.3s backwards;
		}
		.catching {
			animation: catch 170ms ease-out;
		}
	}
	@keyframes toss {
		0%,
		100% {
			transform: none;
			animation-timing-function: ease-out;
		}
		43% {
			transform: translateY(-45%) rotate(20deg);
			animation-timing-function: ease-in;
		}
		86% {
			transform: none;
		}
	}
	@keyframes discard {
		from {
			transform: translate(0, -400%);
			animation-timing-function: ease-out;
		}
		27% {
			transform: translate(calc(var(--direction) * min(52%, 10vw)), -715%)
				rotate(calc(var(--direction) * 58deg));
			animation-timing-function: ease-in;
		}
		73% {
			transform: translate(calc(var(--direction) * min(118%, 23vw)), 0)
				rotate(calc(var(--direction) * 180deg));
			animation-timing-function: ease-out;
		}
		85% {
			transform: translate(calc(var(--direction) * min(124%, 24vw)), -110%)
				rotate(calc(var(--direction) * 187deg));
			animation-timing-function: ease-in;
		}
		to {
			transform: translate(calc(var(--direction) * min(128%, 25vw)), 0)
				rotate(calc(var(--direction) * 180deg));
		}
	}
	@keyframes unpack {
		from {
			transform: scaleX(0);
		}
		80% {
			transform: scaleX(1.08);
		}
	}
	@keyframes catch {
		40% {
			transform: translateY(4px);
		}
	}
	@media (width < 40rem) {
		.stack {
			margin-top: 7svh;
		}
		.menu {
			margin-top: 5svh;
		}
		.frame {
			--port: clamp(8rem, 22svh, 14rem);
		}
	}
	@media (height < 43rem) {
		.frame {
			--port: 21svh;
		}
		.actions {
			margin-top: 0.875rem;
		}
		.clearance {
			height: 2.5rem;
		}
		.stack {
			margin-top: 1.5rem;
		}
		.menu {
			margin-top: 1rem;
		}
	}
	@media (height < 38rem) {
		.menu {
			padding-bottom: calc(var(--paddle) * 0.9 + 1.5rem);
		}
		.clearance {
			height: 1.5rem;
		}
	}
	@media (height < 35rem) {
		.frame {
			--port: 7rem;
			--deck: 2rem;
		}
		.stack {
			margin-top: 0.75rem;
		}
		.actions {
			margin-top: 0.75rem;
		}
	}
	@media (height < 32rem) and (width >= 35rem) {
		.station {
			width: min(94%, 64rem);
		}
		.frame {
			--paddle: clamp(4rem, 20svh, 5rem);
		}
		.court {
			display: grid;
			grid-template-columns: 45% 55%;
		}
		.clearance {
			height: clamp(0.25rem, 100svh - 20rem, 1.5rem);
		}
		.stack {
			margin-top: 2.5rem;
		}
		.menu {
			margin-top: 0;
			padding-bottom: calc(var(--paddle) + 0.5rem);
		}
		.actions :global(:is(button, a)) {
			min-width: 0;
			height: 2.5rem;
			font-size: 0.875rem;
		}
	}
	@media (scripting: none) {
		.paddle :global(button) {
			display: none;
		}
	}
</style>
