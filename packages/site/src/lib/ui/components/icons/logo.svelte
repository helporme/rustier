<script lang="ts">
	import type { SVGAttributes } from 'svelte/elements';

	let props: SVGAttributes<SVGSVGElement> = $props();
</script>

<svg
	xmlns="http://www.w3.org/2000/svg"
	role="img"
	aria-label="Rustier"
	width="160"
	height="160"
	viewBox="-4 -4 72 72"
	{...props}
>
	<rect
		x="6"
		y="6"
		width="52"
		height="52"
		rx="8"
		fill="var(--color-java, #f5d75d)"
		stroke="var(--color-ink, #292720)"
		stroke-width="2.7"
	/>
	<path
		d="M23 7h26q8 0 8 8v15q-10-3-16-9Z"
		fill="var(--color-rust, #d08765)"
		stroke="var(--color-ink, #292720)"
		stroke-width="2.7"
		stroke-linejoin="round"
	/>
	<g fill="none" stroke="var(--color-ink, #292720)" stroke-linecap="round" stroke-linejoin="round">
		<path d="m32 11-4 7m13-1-4 8m12-2-4 8" stroke-width="2.3" />
		<path
			d="M12 0v12c0 5-2 8-7 8-2 0-4-1-5-3M32 2c-2-2-4-2-6-2-4 0-6 2-6 5 0 7 13 3 13 10 0 3-3 5-7 5-3 0-5-1-7-3"
			transform="translate(15 32)"
			stroke-width="4.4"
		/>
	</g>
</svg>
