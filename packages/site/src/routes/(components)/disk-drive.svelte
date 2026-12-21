<script lang="ts">
	import type { Compilation } from '#lib/playground/compilation';
	let { status }: { status: Compilation['status'] } = $props();
</script>

<!-- Draw the disk in the cabinet's coordinate system. The back edge stays inside the slot. -->
<svg viewBox="0 0 1254 1254" aria-hidden="true" class="pointer-events-none absolute inset-0 w-full">
	{#if status === 'compiling' || status === 'running'}
		<circle cx="772" cy="985" r="15" class="fill-signal/30 motion-safe:animate-pulse" />
		<circle cx="772" cy="985" r="7" class="fill-signal" />
	{:else if status === 'done'}
		<g transform="translate(483 960) matrix(.832 .065 0 .86 0 0) translate(-732 -1055)">
			<g class="origin-[886px_1055px] motion-safe:animate-eject">
				<path d="M732 1058H1045L1012 1192H698Z" class="fill-key/20" />
				<path d="M732 1055H1045L1009 1166V1176H695V1166Z" class="fill-key" />
				<path d="M732 1055H1045L1009 1166H695Z" class="fill-print stroke-key" stroke-width="3" />
				<path d="M768 1056H1003L967 1164H732Z" class="fill-paper" />
				<path d="M739 1143H974L967 1164H732Z" class="fill-signal" />
				<path
					d="M774 1081H975M766 1104H967M758 1127H959"
					class="stroke-print/50"
					stroke-width="3"
				/>
				<path d="M712 1152H728M984 1152H1000" class="stroke-key" stroke-width="9" />
				<path d="M732 1059H1044" class="stroke-key/50" stroke-width="9" />
			</g>
		</g>
	{/if}
</svg>
