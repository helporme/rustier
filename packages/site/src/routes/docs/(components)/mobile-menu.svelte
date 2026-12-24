<script lang="ts">
	import { afterNavigate } from '$app/navigation';
	import { Menu } from '@lucide/svelte';
	import { Button } from '#lib/ui/components/button';
	import type { Article } from '../catalog';
	import Sidebar from './sidebar.svelte';

	let { current }: { current: Article } = $props();
	const id = $props.id();
	afterNavigate(() => document.getElementById(id)?.hidePopover());
</script>

<Button
	variant="ghost"
	size="icon"
	class="size-10 border-0 [view-transition-name:rustier-header-menu] lg:hidden"
	aria-label="Browse documentation"
	popovertarget={id}
>
	<Menu class="size-5" aria-hidden="true" />
</Button>
<div
	{id}
	popover="auto"
	class="fixed inset-x-0 top-toolbar bottom-auto m-0 max-h-[75dvh] w-full max-w-none overflow-y-auto overscroll-contain border-b border-print/20 bg-paper px-5 py-4 text-print shadow-lg lg:hidden"
>
	<Sidebar {current} />
</div>
