<script lang="ts">
	import type { SVGAttributes } from 'svelte/elements';

	let props: SVGAttributes<SVGSVGElement> = $props();
</script>

<svg
	xmlns="http://www.w3.org/2000/svg"
	width="100"
	height="100"
	viewBox="6 6 88 88"
	role="img"
	aria-label="Rustier"
	{...props}
	><g stroke-linecap="round" stroke-linejoin="round" fill-rule="evenodd"
		><rect x="6" y="6" width="88" height="88" rx="0" fill="#f7e04b" /><path
			d="M6 6H78V17H56V28H45V39H34V50H17V61H6Z"
			fill="#f46535"
		/><path d="M6 6H50V17H28V28H17V39H6Z" fill="#a94426" /><path
			d="M56 34h6v6h-6zM23 56h6v6h-6zM39 17h6v6h-6zM78 17h9v9h-9z"
			fill="#a94426"
		/><rect x="17" y="17" width="6" height="6" rx="0" fill="#f7e04b" /><g
			transform="translate(35 52) scale(6.35)"
			><path
				d="M2 0H3V4H2V5H0V3H1V4H2ZM5 0H8V1H5V2H7V3H5V2H4V1H5ZM7 3H8V4H7V5H4V4H7Z"
				fill="#292720"
			/></g
		></g
	></svg
>
