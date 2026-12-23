<script lang="ts" module>
	import { Play } from '@lucide/svelte';
	import { Button } from '#lib/ui/components/button';
	import { CodeEditor } from '#lib/ui/components/code-editor';
	import { Compilation } from '#lib/playground/compilation';
	import ExecutionOutput from '#lib/playground/execution-output.svelte';
	import CopyButton from './copy-button.svelte';

	export const addressSource = `import { rs } from 'rustier'

function normalize(address: string): string {
  return rs\`
    let ip: String = \${address};
    ip.parse::<std::net::IpAddr>()?.to_string()
  \`
}

const ip = '2001:0db8:0:0:0:0:0:1'
console.log(normalize(ip))`;
</script>

<script lang="ts">
	let { address = $bindable() }: { address: string } = $props();
	const compilation = new Compilation();
</script>

<div class="min-h-0 max-lg:h-[24rem] max-lg:py-4 lg:flex-1 lg:pt-[calc(1.5rem*var(--gutter))]">
	<CodeEditor
		bind:value={address}
		language="typescript"
		label="address.ts editor"
		onchange={compilation.clear}
		enhancement="none"
		class="max-lg:[&_:is(pre,textarea)]:px-4! max-lg:[&_:is(pre,textarea)]:wrap-anywhere! max-lg:[&_:is(pre,textarea)]:whitespace-pre-wrap! lg:[&_:is(pre,textarea)]:pr-0! lg:[&_:is(pre,textarea)]:pl-[calc(2.4vw*var(--gutter))]! max-lg:[&_[data-line-numbers]]:hidden lg:[&_[data-line-numbers]]:w-[1.65vw] lg:[&_[data-line-numbers]]:pr-0 lg:[&_[data-line-numbers]]:opacity-[calc(.65*var(--reveal))]"
	/>
</div>
{#if compilation.status !== 'idle'}
	<div
		class="max-h-44 overflow-auto max-lg:mx-4 lg:ml-[2.4vw] lg:max-h-[calc(30%*var(--reveal))] lg:opacity-(--reveal)"
	>
		<ExecutionOutput {compilation} embedded />
	</div>
{/if}
<div
	class="flex shrink-0 items-center justify-end gap-1 overflow-hidden py-2 pr-2 font-grotesk text-sm max-lg:border-t max-lg:border-print/15 lg:h-[calc(3.5rem*var(--gutter))] lg:py-0 lg:text-key lg:opacity-(--reveal)"
>
	{#key address}<CopyButton value={address} label="address.ts" />{/key}
	<Button
		variant="ghost"
		class="cursor-pointer rounded-full bg-key px-4 font-grotesk font-medium text-paper hover:bg-key/85 focus-visible:outline-print"
		loading={compilation.pending}
		onclick={() => compilation.run({ typescript: address })}
	>
		{#if !compilation.pending}<Play class="size-3 fill-current" aria-hidden="true" />{/if}Run
	</Button>
</div>
