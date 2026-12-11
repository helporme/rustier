<script lang="ts">
	import { Tabs as TabsPrimitive } from 'bits-ui';
	import { cn } from '#lib/ui/utils';

	let { ref = $bindable(null), class: className, ...restProps }: TabsPrimitive.ListProps = $props();
</script>

<TabsPrimitive.List
	bind:ref
	data-slot="tabs-list"
	class={cn(
		'flex h-editor-tab-mobile min-w-0 shrink-0 [scrollbar-width:none] items-stretch overflow-x-auto overflow-y-hidden bg-ink-surface after:flex-1 after:border-b after:border-ink-outline md:h-editor-tab [&::-webkit-scrollbar]:hidden',
		className
	)}
	{...restProps}
/>
