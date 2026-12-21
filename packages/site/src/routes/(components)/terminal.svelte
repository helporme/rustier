<script lang="ts" module>
	import { ArrowUpRight, Check, Copy, Play, X } from '@lucide/svelte';
	import grain from '#lib/assets/crt-grain.png';
	import poster from '#lib/assets/terminal-poster.webp';
	import { pose, phase, glassPath } from './projection';
	import ExampleTabs from './example-tabs.svelte';
	import type { Lesson, ExampleGroup } from './lessons.svelte';
	import { Button } from '#lib/ui/components/button';
	import { CodeEditor } from '#lib/ui/components/code-editor';

	import ExecutionOutput from '#lib/playground/execution-output.svelte';
	import DiskDrive from './disk-drive.svelte';
	import TerminalBase from './terminal-base.svelte';

	const control = {
		size: 'icon',
		variant: 'ghost',
		// Preserve the editor selection and focus while pressing a screen tool.
		onmousedown: (event: MouseEvent) => event.preventDefault(),
		class:
			'size-[5cqw] min-w-6 cursor-pointer rounded-sm border-0 p-0 text-key focus-visible:-outline-offset-2 focus-visible:outline-print [&>svg]:size-[2.6cqw] [&>svg]:min-w-3 [&>svg]:min-h-3'
	} as const;
</script>

<script lang="ts">
	let {
		lesson,
		progress,
		desktop,
		group
	}: { group?: ExampleGroup; lesson: Lesson; progress: number; desktop: boolean } = $props();
	const id = $props.id();
	const actions = $derived(lesson.actions);
	const compilation = $derived(actions.compilation);
	let model = $state.raw<Awaited<ReturnType<typeof import('./model').createModel>>>();
	let width = $state(0);
	let ready = $state(false);
	const rotation = $derived(phase(progress, 0, 0.39));
	const view = $derived(pose(ready && desktop ? rotation : 0));
	const screen = $derived(view.screen);
	const zoom = $derived(1 + 0.54 * phase(progress, 0.08, 0.8));
	const fade = $derived(phase(progress, 0.66, 0.97));
	const expand = $derived(phase(progress, 0.66, 1));
	const gutter = $derived(phase(expand, 0.15, 0.95));

	// Keep text on the glass through the turn. Then unfold both together.
	const offset = 'min(19.32vw,19.78rem)';
	const scale = $derived(1 - expand);
	const originX = $derived((0.5 + (screen.left - 0.5) * zoom) * 100 * scale);
	const originY = $derived((0.35 + (screen.top - 0.35) * zoom) * 100 * scale);
	const editorTransform = $derived(
		`matrix(${screen.a * scale * zoom + expand},${screen.b * scale * zoom},${screen.c * scale * zoom},${screen.d * scale * zoom + expand},0,0)`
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
	function renderFrame() {
		if (model && ready && width)
			model.draw(view, Math.min(1254, Math.ceil(width * window.devicePixelRatio)));
	}

	function runShortcut(element: HTMLElement) {
		function onKey(event: KeyboardEvent) {
			if (event.key === 'Enter' && (event.metaKey || event.ctrlKey) && !event.isComposing) {
				event.preventDefault();
				event.stopPropagation();
				actions.run();
			}
		}
		element.addEventListener('keydown', onKey, true);
		return () => element.removeEventListener('keydown', onKey, true);
	}
</script>

<svelte:head>
	<link rel="preload" as="image" href={poster} fetchpriority="high" />
</svelte:head>

<figure
	aria-label={`Playground snippet: ${lesson.filename}`}
	class="@container relative mx-auto aspect-square w-full max-w-[84svh] min-w-0 max-lg:max-w-[min(80vw,40svh)]"
	bind:clientWidth={width}
	style:--offset={offset}
>
	<div
		class="pointer-events-none absolute inset-0 origin-[50%_35%]"
		style:opacity={1 - fade}
		style:transform={`scale(${zoom})`}
		hidden={fade === 1}
	>
		<TerminalBase shadow={view.shadow} />
		<img
			src={poster}
			alt="Vintage desktop computer"
			class="absolute inset-0 w-full"
			hidden={ready}
			fetchpriority="high"
		/>
		<canvas
			class="absolute inset-0 w-full"
			hidden={!ready}
			aria-hidden="true"
			{@attach mount}
			{@attach renderFrame}
		></canvas>
		<div class="absolute inset-0 origin-top-left" style:transform={view.transform}>
			<DiskDrive status={compilation.status} />
		</div>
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
	<ExampleTabs group={expand > 0.98 ? group : undefined}>
		{#key lesson}
			<div
				style:--text-code--line-height={1.31 + expand * 0.24}
				style:view-transition-name="playground-source"
				style:--open={expand}
				style:--text-code={`calc(${(lesson.driver ? 2.24 : 2.52) * scale}cqw + ${expand} * clamp(1rem,min(1.58vw,3dvh),1.85rem))`}
				style:transform={editorTransform}
				style:left={`calc(${originX}% + ${expand} * (50% - ${offset} + 3vw) - ${gutter * 2.4}vw)`}
				style:top={`calc(${originY}% + ${expand} * (50% - 50dvh + 4.5rem))`}
				style:width={`calc(${43.7 * (1 - expand)}% + ${expand * 46 + gutter * 2.4}vw)`}
				style:height={`calc(${36 * (1 - expand)}% + ${expand} * (100dvh - 5.5rem))`}
				class="terminal-screen group absolute flex origin-top-left flex-col overflow-hidden pb-[calc(2.75rem*var(--open))] text-code text-key focus-within:pb-[max(5cqw,2.75rem*var(--open))]"
			>
				<div class="min-h-0 flex-1" style:--gutter={gutter} {@attach runShortcut}>
					<!-- The highlighted textarea keeps native hit testing on tilted lines. -->

					<CodeEditor
						bind:value={lesson.code}
						language={lesson.driver ? 'rust' : 'typescript'}
						label={`${lesson.filename} editor`}
						enhancement="none"
						onchange={actions.resetMessage}
						class="[&_[data-line-numbers]]:w-[1.5vw] [&_[data-line-numbers]]:translate-x-[calc((var(--gutter)-1)*100%)] [&_[data-line-numbers]]:pr-0 [&_[data-line-numbers]]:opacity-[calc(var(--gutter)*0.63)] [&_pre]:pr-0! [&_pre]:pl-[calc(var(--gutter)*2.4vw)]! [&_textarea]:pr-0! [&_textarea]:pl-[calc(var(--gutter)*2.4vw)]!"
					/>
				</div>
				{#if compilation.status !== 'idle'}
					<div
						id={id + lesson.filename}
						class="relative mt-[0.35cqw] flex max-h-[45%] shrink-0 border-t border-ink-outline pt-[0.6cqw] pr-6 [&_pre]:p-0 [&_pre]:wrap-anywhere [&>section]:w-full"
					>
						<ExecutionOutput {compilation} />
						<Button
							onmousedown={control.onmousedown}
							aria-label="Close output"
							title="Close output"
							variant="ghost"
							size="icon"
							class="absolute top-1/2 right-0 size-6 -translate-y-1/2"
							onclick={compilation.clear}
						>
							<X class="size-4" aria-hidden="true" />
						</Button>
					</div>
				{/if}
				<span role="status" class={actions.copied ? 'sr-only' : 'font-code'}>{actions.message}</span
				>
				<div
					style:--tools={phase(expand, 0.5, 0.94)}
					class="pointer-events-none absolute right-0 bottom-0 flex gap-2 opacity-(--tools) group-focus-within:pointer-events-auto group-focus-within:opacity-100 [&_button]:text-key [&_button]:hover:bg-key/10"
					style:pointer-events={expand <= 0.5 ? undefined : 'auto'}
				>
					<Button
						{...control}
						aria-label="Copy snippet code"
						title={actions.copied ? 'Copied' : 'Copy snippet code'}
						onclick={actions.copy}
					>
						{#if actions.copied}<Check aria-hidden="true" />{:else}<Copy aria-hidden="true" />{/if}
					</Button>
					<Button
						{...control}
						aria-label="Open in playground"
						title="Open in playground"
						disabled={actions.opening}
						onclick={actions.openPlayground}
					>
						<ArrowUpRight aria-hidden="true" />
					</Button>
					<Button
						{...control}
						aria-label="Run snippet"
						aria-keyshortcuts="Control+Enter Meta+Enter"
						title="Run snippet (⌘/Ctrl + Enter)"
						aria-controls={compilation.status === 'idle' ? undefined : id + lesson.filename}
						loading={compilation.pending}
						onclick={actions.run}
					>
						{#if !compilation.pending}<Play aria-hidden="true" class="fill-current" />{/if}
					</Button>
				</div>
			</div>
		{/key}</ExampleTabs
	>
</figure>
