<script lang="ts" module>
	import { ArrowDownRight, ArrowUpRight } from '@lucide/svelte';
	import { goto, preloadData } from '$app/navigation';
	import { resolve } from '$app/paths';
	import { prefersReducedMotion } from 'svelte/motion';
	import { Button } from '#lib/ui/components/button';
	import { Logo } from '#lib/ui/components/icons';
	import grain from '#lib/assets/crt-grain.png';
	import { linkClass, linkRow } from './cover-links';
	import InspirationCredit from './inspiration-credit.svelte';

	const chapters = ['Tutorials', 'Reference'];
	const duration = 720;
	const zoomStart = 0.55;
</script>

<script lang="ts">
	let opening = $state(false);

	async function openBook(event: MouseEvent) {
		if (
			event.button !== 0 ||
			event.metaKey ||
			event.ctrlKey ||
			event.shiftKey ||
			event.altKey ||
			prefersReducedMotion.current
		)
			return;
		const volume = document.querySelector('#documentation .volume');
		const cover = volume?.querySelector('.cover');
		const title = volume?.querySelector('.page-title');
		if (!volume?.animate || !cover || !title) return;
		event.preventDefault();
		if (opening) return;
		opening = true;
		void preloadData(resolve('/docs'));
		const book = volume.parentElement!.getBoundingClientRect();
		const x = (window.innerWidth - book.width) / 2 - book.left;
		const y = (window.innerHeight - book.height) / 2 - book.top;
		// Center the open spread on its hinge, then move into the right-hand page.
		const spread = Math.min(1.12, (window.innerWidth * 0.45) / book.width);
		const hinge = x + (book.width * spread) / 2;
		const scale = 1.08 * Math.max(window.innerWidth / book.width, window.innerHeight / book.height);
		const easing = 'cubic-bezier(.4,0,.18,1)';
		const timing = { easing, fill: 'forwards' } as const;
		const animations = [
			cover.animate(
				[{ transform: getComputedStyle(cover).transform }, { transform: 'rotateY(-178deg)' }],
				{ ...timing, duration: 340 }
			),
			...Array.from(volume.querySelectorAll('.sheet'), (page, i) =>
				page.animate(
					[
						{ transform: `translateZ(${-0.15 * (i + 1)}cqw) rotateY(0deg)` },
						{ transform: 'translateZ(0px) rotateY(-90deg) skewY(-5deg)', offset: 0.5 },
						{ transform: `translateZ(${0.15 * (i + 1)}cqw) rotateY(-178deg)` }
					],
					{ ...timing, delay: 70 + i * 65, duration: 330 }
				)
			),
			volume.animate(
				[
					{ transform: getComputedStyle(volume).transform, easing },
					{
						transform: `translate(${hinge}px, ${y}px) rotateX(10deg) rotateZ(-3deg) scale(${spread})`,
						offset: 0.4,
						easing
					},
					{
						transform: `translate(${hinge}px, ${y}px) rotateX(0deg) rotateZ(0deg) scale(${spread})`,
						offset: zoomStart,
						easing
					},
					{ transform: `translate(${x}px, ${y}px) scale(${scale})` }
				],
				{ duration, fill: 'forwards' }
			),
			title.animate(
				[
					{ transform: 'scale(1)' },
					{ transform: `scale(${Math.min(1, 620 / (book.width * scale))})` }
				],
				{ ...timing, delay: duration * zoomStart, duration: duration * (1 - zoomStart) }
			)
		];
		try {
			await Promise.all(animations.map((animation) => animation.finished));
			if (cover.isConnected) await goto(resolve('/docs'));
		} finally {
			for (const animation of animations) animation.cancel();
			opening = false;
		}
	}
</script>

<section
	id="documentation"
	aria-labelledby="documentation-title"
	class="relative flex min-h-dvh items-center bg-paper pt-6 pb-20 lg:snap-start lg:py-12"
>
	<div
		class="mx-auto grid w-full max-w-[37rem] items-center gap-12 px-6 lg:w-[84%] lg:max-w-[86rem] lg:grid-cols-[43%_54%] lg:gap-[3%] lg:px-0"
	>
		<div class="intro min-w-0 lg:max-w-[34rem]">
			<h2 id="documentation-title" class="cover-title">Docs &<br />Tutorials</h2>
			<div class="cover-copy">
				<p>
					Write your first Rust expression in the playground. Then pass objects from JavaScript and
					keep Rust values between calls.
				</p>
				<p>Learn how to add a crate and ship your app or library to browsers and Node.js.</p>
			</div>
			<div class={[linkRow, 'mt-6 lg:mt-9']}>
				<Button
					href={resolve('/docs')}
					onclick={openBook}
					variant="ghost"
					class={[linkClass, 'bg-key text-paper hover:bg-key/85']}
				>
					Read the docs <ArrowDownRight class="size-[1.25em]" aria-hidden="true" />
				</Button>
				<Button
					href={resolve('/docs/tutorials/first-expression')}
					variant="ghost"
					class={[linkClass, 'bg-signal text-key hover:bg-signal']}
				>
					Start tutorial <ArrowUpRight class="size-[1.25em]" aria-hidden="true" />
				</Button>
			</div>
		</div>

		<a
			href={resolve('/docs')}
			aria-label="Open Rustier documentation"
			data-sveltekit-preload-data="hover"
			onclick={openBook}
			class={[
				'book relative mx-auto block aspect-[4/5] w-[76%] max-w-[min(36rem,63svh)] rounded-lg outline-offset-8 focus-visible:outline-print',
				{ opening }
			]}
			style:--grain={`url(${grain})`}
		>
			<span class="volume absolute inset-0" aria-hidden="true">
				<span class="back absolute inset-0 rounded-r-lg bg-signal"></span>
				<span class="spine absolute inset-y-0 left-0 bg-signal"></span>
				<span class="fore-edge absolute inset-y-0 left-full"></span>
				<span class="edges absolute right-0 bottom-0 left-0"></span>
				<span class="leaf absolute inset-0 bg-ivory text-key">
					<span class="absolute inset-0 grid place-items-center">
						<span
							class="page-title block w-full text-center font-display text-[10cqw] leading-none font-semibold tracking-tight"
							>Rust in JavaScript</span
						>
					</span>
				</span>
				{#each chapters as chapter, i (chapter)}
					<span
						class="sheet absolute inset-0 origin-left rounded-r-md bg-ivory px-[9%] py-[12%] text-print"
						style:transform={`translateZ(${-0.15 * (i + 1)}cqw)`}
					>
						<span class="print-face block h-full">
							<span
								class="flex items-center justify-between border-b border-print/30 pb-[5%] font-code text-[3cqw]"
							>
								<Logo class="w-[9%] text-signal" /> 0{i + 1}
							</span>
							<span class="mt-[9%] block font-display text-[10cqw] leading-none font-semibold"
								>{chapter}</span
							>
							<span class="lines mt-[8%] block h-[23%]"></span>
							<span class="mt-[6%] block bg-editor-paper p-[5%] font-code text-[3.8cqw]"
								>import {'{ rs }'} from 'rustier'</span
							>
							<span class="lines mt-[6%] block h-[17%]"></span>
						</span>
						<span class="reverse absolute inset-0 grid place-items-center">
							<Logo class="w-1/3 text-signal" />
						</span>
					</span>
				{/each}
				<span class="cover absolute inset-0 origin-left">
					<span
						class="jacket absolute inset-0 flex flex-col overflow-hidden rounded-r-lg bg-signal text-key"
					>
						<span
							class="flex items-center justify-between border-b border-key pb-[4%] font-terminal text-[3cqw] tracking-wider uppercase"
						>
							<Logo class="w-[10%]" /> Developer’s manual
						</span>
						<span
							class="mt-[4%] font-display text-[21cqw] leading-none font-semibold tracking-[-.055em]"
							>Rustier</span
						>
						<span class="font-grotesk text-[5cqw] tracking-tight">Rust in JavaScript</span>
						<svg
							viewBox="0 0 300 180"
							class="my-auto w-full"
							fill="none"
							stroke="currentColor"
							stroke-width="1.5"
						>
							{#each Array(28).keys() as i (i)}
								<ellipse
									cx="150"
									cy="90"
									rx="135"
									ry="38"
									transform="rotate({-32 + i * 2.4} 150 90)"
								/>
							{/each}
						</svg>
						<span
							class="flex justify-between border-t border-key pt-[4%] font-terminal text-[3cqw] tracking-wider uppercase"
						>
							Reference & Tutorials <ArrowUpRight class="size-[4cqw]" />
						</span>
					</span>
					<span class="inside absolute inset-0 rounded-l-lg bg-editor-paper"></span>
				</span>
			</span>
		</a>
	</div>
	<footer class="absolute inset-x-0 bottom-5 text-center text-sm text-print/75">
		<InspirationCredit />
	</footer>
</section>

<style>
	.book {
		container-type: inline-size;
		perspective: 85rem;
		--depth: 9cqw;
	}
	.volume,
	.cover {
		transform-style: preserve-3d;
	}
	.volume {
		transform: rotateZ(7deg) rotateX(14deg) rotateY(-19deg);
	}
	.back {
		transform: translateZ(calc(-1 * var(--depth)));
		box-shadow: -2cqw 6cqw 7cqw color-mix(in srgb, var(--color-key) 28%, transparent);
	}
	.spine {
		width: var(--depth);
		transform-origin: left;
		transform: rotateY(90deg);
		background-image: linear-gradient(90deg, #0002, #0005 65%, #0008);
	}
	.fore-edge {
		width: var(--depth);
		transform-origin: left;
		transform: rotateY(90deg);
		background: repeating-linear-gradient(
			to right,
			var(--color-ivory) 0 2px,
			var(--color-editor-paper) 2px 3px
		);
		border-inline: 0.8cqw solid var(--color-signal);
	}
	.edges {
		height: var(--depth);
		transform-origin: bottom;
		transform: rotateX(90deg);
		background: repeating-linear-gradient(
			var(--color-editor-paper) 0 1px,
			var(--color-ivory) 1px 3px
		);
		border-block: 0.8cqw solid var(--color-signal);
	}
	.leaf {
		transform: translateZ(-0.9cqw);
		box-shadow: inset 6cqw 0 8cqw -6cqw var(--color-print);
	}
	.sheet {
		transform-style: preserve-3d;
		box-shadow:
			inset 6cqw 0 7cqw -6cqw var(--color-print),
			0 0 1cqw #0003;
	}
	.print-face,
	.reverse {
		backface-visibility: hidden;
	}
	.reverse {
		transform: rotateY(180deg);
	}
	.sheet::after {
		content: '';
		position: absolute;
		inset: 0;
		background: linear-gradient(90deg, #0002, transparent 20%, #fff4 65%, #0001);
	}
	.lines {
		background: repeating-linear-gradient(var(--color-print) 0 0.4cqw, transparent 0.4cqw 4cqw);
		opacity: 0.28;
		clip-path: polygon(0 0, 100% 0, 100% 75%, 65% 75%, 65% 100%, 0 100%);
	}
	.jacket,
	.inside {
		backface-visibility: hidden;
	}
	.jacket {
		padding: 8% 8% 7% 12%;
		background-image: linear-gradient(
			90deg,
			#0004,
			#fff2 2%,
			transparent 5%,
			#0003 6%,
			#fff2 7%,
			transparent 8%,
			#0001
		);
		box-shadow: inset 0 0 0.8cqw #0004;
	}
	.jacket::after {
		content: '';
		position: absolute;
		inset: 0;
		background: var(--grain);
		opacity: 0.12;
		mix-blend-mode: multiply;
	}
	.inside {
		transform: rotateY(180deg);
		box-shadow: inset -6cqw 0 8cqw -6cqw var(--color-print);
	}
	@media (prefers-reduced-motion: no-preference) {
		section:has(.opening) :is(.intro, footer) {
			opacity: 0;
			transform: translateX(-3vw);
			transition:
				opacity 150ms,
				transform 250ms;
		}
		.volume,
		.cover {
			transition: transform 450ms cubic-bezier(0.2, 0.7, 0.25, 1);
		}
		.book:is(:hover, :focus-visible) .volume {
			transform: translateY(-2%) rotateZ(3deg) rotateX(8deg) rotateY(-11deg);
		}
		.book:is(:hover, :focus-visible) .cover {
			transform: rotateY(-12deg);
		}
	}
	.book.opening {
		z-index: 20;
		outline: none;
	}
</style>
