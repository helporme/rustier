<script lang="ts">
	let { shadow }: { shadow: string } = $props();
	import grain from '#lib/assets/crt-grain.png';
	const id = $props.id();
</script>

<svg aria-hidden="true" viewBox="0 0 1254 1254" class="absolute inset-0 w-full overflow-visible">
	<defs>
		<path id="{id}-footprint" d={shadow} />
		<radialGradient id="{id}-ambient">
			<stop stop-color="var(--color-key)" stop-opacity=".45" />
			<stop offset=".68" stop-color="var(--color-key)" stop-opacity=".19" />
			<stop offset="1" stop-color="var(--color-key)" stop-opacity="0" />
		</radialGradient>
		<pattern id="{id}-stipple" patternUnits="userSpaceOnUse" width="96" height="96">
			<image href={grain} width="96" height="96" />
		</pattern>
		<path
			id="{id}-cord"
			d="M930 977C1120 973 1111 1058 1217 1064S1351 976 1490 995C1625 1013 1650 1036 1920 1044L5300 1138"
		/>
	</defs>
	<g>
		<ellipse cx="663" cy="1175" rx="560" ry="104" fill="url(#{id}-ambient)" />
		<use href="#{id}-footprint" class="fill-key" x="3" y="4" opacity=".3" />
		<!-- A round jacket with a narrow highlight along the upper edge. -->
		<g fill="none" stroke-linecap="round">
			<use href="#{id}-cord" class="stroke-key/15" y="9" stroke-width="20" />
			<use href="#{id}-cord" class="stroke-key" stroke-width="19" />
			<use href="#{id}-cord" class="stroke-print" y="-1" stroke-width="16" />
			<use href="#{id}-cord" class="stroke-ivory/45" y="-3" stroke-width="12" />
			<use href="#{id}-cord" class="stroke-ivory/50" y="-5" stroke-width="4" />
			<use href="#{id}-cord" stroke="url(#{id}-stipple)" stroke-width="19" opacity=".16" />
		</g>
	</g>
</svg>
