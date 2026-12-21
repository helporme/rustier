<script lang="ts" module>
	const flowers = {
		full: {
			viewBox: '50 51 434 839',
			path: 'M154 71C204 72 234 112 253 170Q291 58 330 51Q367 69 357 183Q433 108 484 129C450 267 389 336 289 323Q228 414 244 507Q305 412 398 428Q387 524 250 537C282 654 350 741 274 871C262 892 232 899 243 873C280 787 268 730 244 658Q90 648 50 533Q137 496 218 580Q172 449 255 316Q112 278 154 71Z'
		},
		short: {
			viewBox: '57 51 427 563',
			path: 'M154 71C204 72 234 112 253 170Q291 58 330 51Q367 69 357 183Q433 108 484 129C450 267 389 336 289 323Q252 373 253 425Q310 348 400 361Q390 449 257 459C270 508 306 567 271 604C258 617 244 613 249 596Q261 559 239 524Q96 518 57 411Q143 380 216 456Q209 389 247 313Q112 278 154 71Z'
		},
		bloom: {
			viewBox: '143 51 342 275',
			path: 'M154 71C204 72 234 112 253 170Q291 58 330 51Q367 69 357 183Q433 108 484 129C450 267 389 336 289 323Q112 295 154 71Z'
		}
	};
</script>

<script lang="ts">
	import type { SVGAttributes } from 'svelte/elements';

	let {
		variant = 'bloom',
		...props
	}: SVGAttributes<SVGSVGElement> & { variant?: keyof typeof flowers } = $props();
</script>

<svg
	viewBox={flowers[variant].viewBox}
	fill="currentColor"
	role="img"
	aria-label="Rustier"
	{...props}
>
	<path d={flowers[variant].path} />
</svg>
