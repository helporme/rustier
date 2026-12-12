<script lang="ts">
	import { Tabs as TabsPrimitive } from 'bits-ui';
	import { cn } from '#lib/ui/utils';

	let {
		ref = $bindable(null),
		class: className,
		children,
		...restProps
	}: Omit<TabsPrimitive.TriggerProps, 'child'> = $props();
</script>

<TabsPrimitive.Trigger
	bind:ref
	data-slot="tabs-trigger"
	class={cn(
		'inline-flex h-full shrink-0 items-center justify-center gap-1.5 border-r border-b border-ink-outline px-3 font-code text-ui whitespace-nowrap text-on-ink-surface-variant outline-none hover:bg-ink-surface-bright focus-visible:outline-2 focus-visible:-outline-offset-2 focus-visible:outline-rust disabled:pointer-events-none disabled:opacity-50 data-[state=active]:border-b-transparent data-[state=active]:bg-ink-surface-bright data-[state=active]:font-bold data-[state=active]:text-on-ink-surface',
		className
	)}
	{...restProps}
>
	{#snippet child({ props })}
		<button {...props}>
			{@render children?.()}
		</button>
	{/snippet}
</TabsPrimitive.Trigger>
